//! Native PowerShell plugin launches. The plugin is a trusted installed program;
//! never construct a shell command string or override the user's execution policy.
use std::path::Path;
use std::process::{Command, Stdio};

pub fn is_script(path: &str) -> bool {
	Path::new(path).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("ps1"))
}

fn host_command(interpreter: &str, flatpak: bool) -> Command {
	if flatpak {
		let mut command = Command::new("flatpak-spawn");
		command.args(["--host", interpreter]);
		command
	} else {
		Command::new(interpreter)
	}
}

pub fn find_interpreter(flatpak: bool) -> Option<&'static str> {
	let candidates: &[&str] = if cfg!(windows) { &["pwsh.exe", "powershell.exe"] } else { &["pwsh"] };
	candidates.iter().copied().find(|interpreter| {
		let mut command = host_command(interpreter, flatpak);
		command
			.args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", "$PSVersionTable.PSVersion.ToString()"])
			.stdout(Stdio::null())
			.stderr(Stdio::null())
			.status()
			.is_ok_and(|status| status.success())
	})
}

pub fn command(interpreter: &str, flatpak: bool, script: &Path) -> Command {
	let mut command = host_command(interpreter, flatpak);
	command.args(["-NoLogo", "-NoProfile", "-NonInteractive", "-File"]).arg(script);
	command
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn recognises_only_powershell_scripts() {
		assert!(is_script("plugins/My Plugin.PS1"));
		assert!(!is_script("plugin.ps1.exe"));
		assert!(!is_script("plugin.psm1"));
	}

	#[test]
	fn preserves_script_path_and_sdk_arguments() {
		let script = Path::new("a directory/entry.ps1");
		let mut command = command("pwsh", false, script);
		let info = r#"{"application":{"platform":"linux"}}"#;
		command.args(["-port", "57116", "-pluginUUID", "example.sdPlugin", "-registerEvent", "registerPlugin", "-info", info]);
		let args = command.get_args().map(|arg| arg.to_string_lossy()).collect::<Vec<_>>();
		assert_eq!(&args[..5], &["-NoLogo", "-NoProfile", "-NonInteractive", "-File", "a directory/entry.ps1"]);
		assert_eq!(args.last().unwrap(), info);
	}

	#[test]
	fn flatpak_uses_host_interpreter() {
		let command = command("pwsh", true, Path::new("plugin.ps1"));
		assert_eq!(command.get_program(), "flatpak-spawn");
		let args = command.get_args().map(|arg| arg.to_string_lossy()).collect::<Vec<_>>();
		assert_eq!(&args[..2], &["--host", "pwsh"]);
	}

	// Run this in CI with MANDODECK_TEST_POWERSHELL=1. It checks an actual
	// interpreter's parameter binding, not merely the command construction.
	#[test]
	fn real_interpreter_receives_sdk_parameters() {
		if std::env::var_os("MANDODECK_TEST_POWERSHELL").is_none() {
			return;
		}
		let interpreter = find_interpreter(false).expect("PowerShell is required for the integration test");
		let dir = std::env::temp_dir().join(format!("mandodeck ps test {}", std::process::id()));
		std::fs::create_dir_all(&dir).unwrap();
		let script = dir.join("entry script.ps1");
		std::fs::write(&script, r#"
param([string]$port,[string]$pluginUUID,[string]$registerEvent,[string]$info)
$ErrorActionPreference = 'Stop'
if ($port -ne '57116' -or $pluginUUID -ne 'example.sdPlugin' -or $registerEvent -ne 'registerPlugin') { exit 1 }
if (($info | ConvertFrom-Json).application.platform -ne 'linux') { exit 2 }
Write-Output 'sdk-parameters-ok'
"#).unwrap();
		let output = command(interpreter, false, &script)
			.args(["-port", "57116", "-pluginUUID", "example.sdPlugin", "-registerEvent", "registerPlugin", "-info", r#"{"application":{"platform":"linux"}}"#])
			.output().unwrap();
		let _ = std::fs::remove_dir_all(&dir);
		assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
		assert!(String::from_utf8_lossy(&output.stdout).contains("sdk-parameters-ok"));
	}
}

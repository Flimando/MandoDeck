//! Page identities and reversible filesystem operations. No Tauri dependency.
use std::{
	fs, io,
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
	time::{SystemTime, UNIX_EPOCH},
};

const MARKER: &str = "~md-page-";

fn page_suffix(id: &str) -> Option<(&str, &str, u64)> {
	let (root, suffix) = id.rsplit_once(MARKER)?;
	let (number, token) = suffix.split_once('~').map_or((suffix, None), |(number, token)| (number, Some(token)));
	let page = number.parse::<u64>().ok()?;
	if page < 2 || number != page.to_string() {
		return None;
	}
	if let Some(token) = token {
		if token.len() != 36
			|| !token.bytes().enumerate().all(|(i, b)| {
				if matches!(i, 8 | 13 | 18 | 23) {
					b == b'-'
				} else {
					b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
				}
			}) {
			return None;
		}
	}
	Some((root, suffix, page))
}

pub fn root_id(id: &str) -> &str {
	page_suffix(id).map_or(id, |(root, _, _)| root)
}

pub fn page_token(id: &str) -> &str {
	page_suffix(id).map_or("1", |(_, suffix, _)| suffix)
}

pub fn page_number(id: &str) -> u64 {
	page_suffix(id).map_or(1, |(_, _, page)| page)
}

pub fn rebase(id: &str, new_root: &str) -> String {
	format!("{}{}", new_root, &id[root_id(id).len()..])
}

pub fn pages_for(ids: &[String], active: &str) -> Vec<String> {
	let root = root_id(active);
	let mut pages: Vec<_> = ids.iter().filter(|id| root_id(id) == root).cloned().collect();
	pages.sort_by(|a, b| page_number(a).cmp(&page_number(b)).then_with(|| a.cmp(b)));
	pages.dedup();
	pages
}

pub fn is_navigation(action: &str) -> bool {
	matches!(action, "opendeck.page.previous" | "opendeck.page.next" | "opendeck.page.jump")
}

pub fn destination(ids: &[String], active: &str, action: &str, token: &str) -> Option<String> {
	let pages = pages_for(ids, active);
	let position = pages.iter().position(|id| id == active)?;
	match action {
		"opendeck.page.previous" => Some(pages[(position + pages.len() - 1) % pages.len()].clone()),
		"opendeck.page.next" => Some(pages[(position + 1) % pages.len()].clone()),
		"opendeck.page.jump" => pages.into_iter().find(|id| page_token(id) == token),
		_ => None,
	}
}

// A profile name may contain a single folder separator; never allow filesystem
// traversal, Windows device/path syntax, or empty/dot components.
pub fn valid_id(id: &str) -> bool {
	let parts: Vec<_> = id.split('/').collect();
	!parts.is_empty()
		&& parts.len() <= 2
		&& parts
			.iter()
			.all(|part| !part.is_empty() && *part != "." && *part != ".." && !part.chars().any(|c| c.is_control() || matches!(c, '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*')))
}

pub fn valid_new_root(id: &str) -> bool {
	valid_id(id) && root_id(id) == id && id.split('/').all(|part| !part.ends_with([' ', '.']) && !part.contains(['.', '~']))
}

enum Undo {
	Move { from: PathBuf, to: PathBuf },
	Remove(PathBuf),
}

fn exists(path: &Path) -> io::Result<bool> {
	match fs::symlink_metadata(path) {
		Ok(_) => Ok(true),
		Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
		Err(error) => Err(error),
	}
}

fn remove(path: &Path) -> io::Result<()> {
	match fs::symlink_metadata(path) {
		Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(path),
		Ok(_) => fs::remove_file(path),
		Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
		Err(error) => Err(error),
	}
}

fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
	let metadata = fs::symlink_metadata(from)?;
	if metadata.is_dir() {
		fs::create_dir(to)?;
		for entry in fs::read_dir(from)? {
			let entry = entry?;
			copy_tree(&entry.path(), &to.join(entry.file_name()))?;
		}
	} else if metadata.is_file() {
		fs::copy(from, to)?;
	} else {
		return Err(io::Error::other(format!("Refusing to copy non-regular file {}", from.display())));
	}
	Ok(())
}

/// Records each individual successful rename and each copy destination before
/// copying. On ordinary I/O failures, restores the old files in reverse order.
/// Staged deletions remain in the config directory if rollback itself fails.
pub struct FileTransaction {
	stage: PathBuf,
	undo: Vec<Undo>,
}

impl FileTransaction {
	pub fn new(config: &Path) -> io::Result<Self> {
		static SERIAL: AtomicU64 = AtomicU64::new(0);
		let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
		let stage = config.join(format!(".profile-transaction-{}-{stamp}-{}", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
		fs::create_dir(&stage)?;
		Ok(Self { stage, undo: Vec::new() })
	}

	pub fn transfer(&mut self, from: &Path, to: &Path, retain: bool) -> io::Result<()> {
		if !exists(from)? {
			return Err(io::Error::new(io::ErrorKind::NotFound, format!("Missing {}", from.display())));
		}
		if exists(to)? {
			return Err(io::Error::new(io::ErrorKind::AlreadyExists, format!("Destination exists: {}", to.display())));
		}
		if let Some(parent) = to.parent() {
			fs::create_dir_all(parent)?;
		}
		if retain {
			// A recursive copy can fail after partially creating the directory.
			self.undo.push(Undo::Remove(to.to_owned()));
			copy_tree(from, to)?;
		} else {
			fs::rename(from, to)?;
			self.undo.push(Undo::Move {
				from: to.to_owned(),
				to: from.to_owned(),
			});
		}
		Ok(())
	}

	pub fn remove(&mut self, path: &Path) -> io::Result<()> {
		if exists(path)? {
			let staged = self.stage.join(self.undo.len().to_string());
			self.transfer(path, &staged, false)?;
		}
		Ok(())
	}

	pub fn finish<T>(mut self, result: anyhow::Result<T>) -> anyhow::Result<T> {
		match result {
			Ok(value) => {
				if let Err(error) = fs::remove_dir_all(&self.stage) {
					log::warn!("Profile transaction committed, cleanup of {} failed: {error}", self.stage.display());
				}
				Ok(value)
			}
			Err(error) => {
				let mut failures = Vec::new();
				for undo in self.undo.drain(..).rev() {
					let result = match undo {
						Undo::Move { from, to } => {
							if to.exists() {
								Err(io::Error::other(format!("Rollback destination exists: {}", to.display())))
							} else {
								fs::rename(from, to)
							}
						}
						Undo::Remove(path) => remove(&path),
					};
					if let Err(error) = result {
						failures.push(error.to_string());
					}
				}
				if failures.is_empty() {
					let _ = fs::remove_dir_all(&self.stage);
					Err(error)
				} else {
					Err(anyhow::anyhow!("{error}; rollback incomplete, recovery files at {}: {}", self.stage.display(), failures.join("; ")))
				}
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn page_identity_and_navigation() {
		let first = "Studio/Live".to_string();
		let legacy = format!("{first}~md-page-2");
		let third = format!("{first}~md-page-3~00000000-0000-4000-8000-000000000001");
		let replacement = format!("{first}~md-page-3~00000000-0000-4000-8000-000000000002");
		let ids = vec![legacy.clone(), third.clone(), first.clone(), legacy.clone()];
		assert_eq!(pages_for(&ids, &third), vec![first.clone(), legacy.clone(), third.clone()]);
		assert_eq!(destination(&ids, &third, "opendeck.page.next", ""), Some(first.clone()));
		assert_eq!(destination(&ids, &first, "opendeck.page.previous", ""), Some(third.clone()));
		assert_eq!(destination(&ids, &first, "opendeck.page.jump", "2"), Some(legacy.clone()));
		assert_eq!(destination(&ids, &first, "opendeck.page.jump", page_token(&third)), Some(third.clone()));
		assert_eq!(destination(&[first.clone(), legacy, replacement], &first, "opendeck.page.jump", page_token(&third)), None);
		assert_eq!(page_token(&rebase(&third, "Copy")), page_token(&third));
		assert!(!valid_id("../outside"));
		assert!(!valid_new_root("Studio/Live~md-page-2"));
	}

	#[test]
	fn rollback_restores_earlier_renames_and_deletions() -> anyhow::Result<()> {
		let base = std::env::temp_dir().join(format!("mando-profile-test-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()));
		fs::create_dir(&base)?;
		let old = base.join("old.json");
		let old_page = base.join("old-page.json");
		let renamed = base.join("renamed.json");
		let collision = base.join("occupied");
		fs::write(&old, "root")?;
		fs::write(&old_page, "page")?;
		fs::write(&collision, "do not overwrite")?;
		let mut tx = FileTransaction::new(&base)?;
		let result = (|| -> anyhow::Result<()> {
			tx.transfer(&old, &renamed, false)?;
			tx.remove(&old_page)?;
			tx.transfer(&renamed, &collision, false)?;
			Ok(())
		})();
		assert!(tx.finish(result).is_err());
		assert_eq!(fs::read_to_string(&old)?, "root");
		assert_eq!(fs::read_to_string(&old_page)?, "page");
		assert_eq!(fs::read_to_string(&collision)?, "do not overwrite");
		assert!(!renamed.exists());
		fs::remove_dir_all(base)?;
		Ok(())
	}
	#[cfg(unix)]
	#[test]
	fn failed_directory_copy_removes_partial_destination() -> anyhow::Result<()> {
		let base = std::env::temp_dir().join(format!("mando-copy-test-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()));
		fs::create_dir(&base)?;
		let source = base.join("source");
		let target = base.join("target");
		fs::create_dir(&source)?;
		fs::write(source.join("image"), "original")?;
		std::os::unix::fs::symlink(source.join("image"), source.join("link"))?;
		let mut tx = FileTransaction::new(&base)?;
		let result = tx.transfer(&source, &target, true).map_err(anyhow::Error::from);
		assert!(tx.finish(result).is_err());
		assert_eq!(fs::read_to_string(source.join("image"))?, "original");
		assert!(source.join("link").is_symlink());
		assert!(!target.exists());
		fs::remove_dir_all(base)?;
		Ok(())
	}
}

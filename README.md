# MandoDeck

Configure your Elgato Stream Deck on Linux, Windows or macOS with MandoDeck, a desktop app based on [OpenDeck](https://github.com/nekename/OpenDeck).

[Download MandoDeck](https://github.com/Flimando/MandoDeck/releases) · [Installation](#installation) · [Screenshots](#showcase) · [Troubleshooting](#troubleshooting)

**More shortcuts on the same deck.** With [Pages](#pages), keep stream controls on page 1, audio on page 2 and lighting on page 3, all in one profile.

![Three pages in the Studio profile on a Stream Deck MK.2 with shortcuts for OBS, chat, recording and audio beside the action library](.github/readme/mainmenu.png)

## Pages

Click **+** below the deck to add a page, then select its number to edit the layout. To switch pages directly from your deck, expand **Pages** in the action library and drag **Previous page**, **Next page** or **Go to page** onto a key. For **Go to page**, choose a destination.

Put a shortcut to page 1 in the same corner on every other page so you can always get back in one press.

## Actions and plugins

Drag an action from the library on the right onto a key. The Starter Pack lets you run commands, open URLs, simulate input, switch profiles and adjust brightness. Use **Multi Action** to run several steps with one press or **Toggle Action** to alternate between actions.

MandoDeck supports plugins built with the Stream Deck SDK or the [OpenAction API](https://openaction.amankhanna.me/). Only Elgato hardware is officially supported. Plugins can add other devices, including a phone running [Tacto](https://tacto.live/).

## Installation

> [!IMPORTANT]
> Back up your profiles before switching from OpenDeck. Both apps use the same configuration paths and plugin IDs.

Choose a package from [MandoDeck releases](https://github.com/Flimando/MandoDeck/releases).

- **Windows** — Run the installer.
- **macOS** — Open the DMG and drag MandoDeck into Applications.
- **Linux** — Install the DEB or RPM with your package manager, or run `bash install_mandodeck.sh` from the repository root.
- **Arch Linux / CachyOS (x86_64)** — If the release includes a `.pkg.tar.zst` package, run `sudo pacman -U ./mandodeck-*-x86_64.pkg.tar.zst` in your download directory. The package includes the built-in plugin and udev rules.

On Linux, reconnect your controller after installing the udev rules. Update shortcuts and autostart entries to use `mandodeck`. Plugins that run PowerShell scripts require PowerShell 7 (`pwsh`). See the [release notes for packaging limitations](docs/ci-release.md).

## Showcase

These examples use a sample Studio profile in the MandoDeck frontend.

### Key Logic

Drag **Key Logic** onto a free key and select it. Add actions from the library. The first three get **Single tap**, **Double tap** and **Hold**. Use the menu beside an action to choose a different pattern. You can tap up to five times or hold the last press. Each pattern runs one action.

**Max. gap** sets the time from release to the next press (300 ms by default). A tap waits only when another press could complete a longer pattern. **Hold time** sets when a held action starts (500 ms by default). Releasing the key ends the hold.

To run several steps on a double tap, add **Multi Action** to Key Logic, choose **Double tap** and open the Multi Action to configure its steps and delays. Press Escape to return. Key Logic can only be placed directly on a key.

### Multi Action

Select a Multi Action key to edit its sequence. Here, the Start key runs a command, opens a URL and adjusts the deck brightness. Set the delay between steps in milliseconds.

![Multi Action editor with three steps and two 100 ms delays](.github/readme/multiaction.png)

### Profiles

Choose a device in the upper left, then open the profile menu below it. Use pages to add more keys to the same profile. In Settings, you can assign profiles to applications so the layout changes when you switch windows.

![Profile menu with Studio selected alongside Audio and Work](.github/readme/profiles.png)

### Plugins

Open the multicoloured plugin icon beside Settings. Choose **Installed plugins** to check versions or **Install from file** to add a local plugin.

![Manage plugins filtered to installed plugins, showing the MandoDeck Starter Pack](.github/readme/plugins.png)

### Settings

Click the gear beside the plugin icon. In **General**, choose your language and decide whether MandoDeck starts at login or keeps running in the background. Open **Files and backup** to back up your configuration.

![MandoDeck General settings with startup, background and update options](.github/readme/settings.png)

## MandoDeck support

Report bugs and request features in [MandoDeck Issues](https://github.com/Flimando/MandoDeck/issues). For bugs, include your operating system, MandoDeck version, device model and steps to reproduce the problem.

### Editing keys

To edit an action's settings, left-click on it to display its _property inspector_. To remove an action, right-click on it and choose "Delete" from the context menu.

To edit an action's appearance, right-click on it and select "Edit" from the context menu. You can then customise the image and text for each of its states. Left-click on the image to choose an image from your filesystem or right-click on the image to reset it to the plugin-provided default.

### Troubleshooting

- Ensure you are running the latest version of MandoDeck, as well as recent versions of related software (e.g. Spotify or OBS).
- The [OpenDeck FAQ](https://github.com/nekename/OpenDeck/wiki/0.-FAQ) covers the upstream project. Some instructions may differ for MandoDeck.
- Check the MandoDeck log file for any important messages. This file should be included with any support request.
  - You can also run MandoDeck from the terminal to see the logs directly if it's easier than finding the log file or if the log file is empty or missing details.
  - For issues with plugins, you can also check the plugin's logs (in the same folder, sometimes as well as a file named `plugin.log` or similar in the plugin's own folder).
  - The log directory can be opened from the settings page of MandoDeck, or alternatively located manually at the paths below:
    - Linux: `~/.local/share/opendeck/logs/`
    - Flatpak: `~/.var/app/me.amankhanna.opendeck/data/opendeck/logs/`
    - Windows: `%appdata%\opendeck\logs\`
    - macOS: `~/Library/Logs/opendeck/`
- When trying to run compiled plugins built for Windows on Linux or macOS, please ensure you have the latest version of Wine (and Wine Mono) installed on your system.
- If your device isn't showing up, ensure you have the correct permissions to access it (e.g. on Linux, installing udev subsystem rules and restarting your system), and that you have restarted MandoDeck since connecting it.

### Building from source / contributing

> [!TIP]
> The development guide for agents present in [AGENTS.md](AGENTS.md) also serves as a useful introduction to the codebase for humans.

You'll need to ensure that all of the [prerequisites for building a Tauri application](https://tauri.app/start/prerequisites) are satisfied to build MandoDeck, as well as making sure that [Deno](https://deno.com/) is installed. On Linux, you'll also need `libudev` and `libdbus` installed for your distribution. After running `deno install`, you can use `deno task tauri dev` and `deno task tauri build` to work with MandoDeck.

Before each commit, please ensure that all of the following are completed:

1. Rust code has been linted using `cargo clippy` and it discovers no violations
2. Rust code has been formatted using `cargo fmt`
3. TypeScript code has been checked using `deno check` and linted using `deno lint` and they discover no violations
4. Svelte code has been linted using `deno task check` and it discovers no violations
5. Frontend code has been formatted using `deno task format`

When submitting contributions, please adhere to the [Conventional Commits specification](https://conventionalcommits.org/) for commit messages. You will also need to [sign your commits](https://docs.github.com/en/authentication/managing-commit-signature-verification/signing-commits).

MandoDeck is licensed under the GNU General Public License version 3.0 or later. For more details, see the LICENSE.md file.


## Acknowledgements

MandoDeck is based on [OpenDeck](https://github.com/nekename/OpenDeck) by [Aman Khanna](https://github.com/nekename).

Special thanks go to the developers of [Tauri](https://github.com/tauri-apps/tauri), the [elgato-streamdeck](https://github.com/OpenActionAPI/rust-elgato-streamdeck) Rust library, and [Phosphor Icons](https://phosphoricons.com/).

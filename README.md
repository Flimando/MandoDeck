# MandoDeck

Desktop software for your Elgato Stream Deck, based on [OpenDeck](https://github.com/nekename/OpenDeck).

Download [MandoDeck releases](https://github.com/Flimando/MandoDeck/releases). Back up your profiles before replacing OpenDeck. The apps share configuration paths and plugin IDs.

**Arch Linux / CachyOS (x86_64):** download the MandoDeck `.pkg.tar.zst` from the fork's releases once available and install it with `sudo pacman -U ./mandodeck-*-x86_64.pkg.tar.zst`. The built-in plugin and udev rules are included. For PowerShell script plugins, install PowerShell 7 (`pwsh`) separately. See [CI and release documentation](docs/ci-release.md) for limitations.

![Main menu](.github/readme/mainmenu.png)
[More screenshots](#showcase)

MandoDeck is a desktop application for using stream controller devices like the Elgato Stream Deck on Linux, Windows, and macOS. MandoDeck supports plugins made for the original Stream Deck SDK, allowing many plugins made for the Elgato software ecosystem to be used, or the [OpenAction](https://openaction.amankhanna.me/) API.

Only Elgato hardware is officially supported, but plugins are available for support for other hardware vendors.

> [!TIP]
> No Stream Deck in front of you? Use MandoDeck with [Tacto](https://tacto.live/) to turn any smartphone into one!

If you would like to support upstream development, consider sponsoring Aman Khanna on [GitHub Sponsors](https://github.com/sponsors/nekename), [Ko-fi](https://ko-fi.com/nekename) or [Liberapay](https://liberapay.com/nekename)! Considering that the power of your Stream Deck comes from the software you use with it, just $5 (only 2.5% of the cost of a Stream Deck+) goes a long way.

Special thanks go to the developers of [Tauri](https://github.com/tauri-apps/tauri), the [elgato-streamdeck](https://github.com/OpenActionAPI/rust-elgato-streamdeck) Rust library, and [Phosphor Icons](https://phosphoricons.com/).

### Why use MandoDeck?

- **Stream Deck plugins**: MandoDeck supports the majority of the Stream Deck plugins that users of the Elgato ecosystem are already familiar with, unlike other third-party softwares which are much more limited (e.g. streamdeck-ui, StreamController, Boatswain etc).
- **Cross-platform**: MandoDeck supports Linux alongside Windows and macOS. macOS users also benefit from switching from the first-party Elgato software as MandoDeck can run plugins only built for Windows on Linux and macOS thanks to Wine. Additionally, profile files are easily moveable between platforms with no changes to them necessary.
- **Feature-packed**: From Multi Actions and Toggle Actions to switching profiles when you switch apps and brightness control, MandoDeck has all the features you'd expect from stream controller software.
- **Open source**: MandoDeck source code is licensed under the GNU General Public License, allowing anyone to view it and improve it for feature, stability, privacy or security reasons. [Most plugins are open-source, too.](https://marketplace.rivul.us/)
- **Written in Rust**: The Rust programming language, which MandoDeck is built with alongside TypeScript, is known for its performance, safety and resulting code quality.

## Installation

Download the matching package from [MandoDeck releases](https://github.com/Flimando/MandoDeck/releases). Run the Windows installer, move the macOS app from the DMG into Applications, or use your Linux package manager for the DEB, RPM or Arch package. The optional Linux helper is `bash install_mandodeck.sh`. On Linux, reconnect your controller after installing the udev rules. The executable is `mandodeck`. Update custom shortcuts and autostart entries after upgrading.

## Support

### How do I...?

To edit an action's settings, left-click on it to display its _property inspector_. To remove an action, right-click on it and choose "Delete" from the context menu.

To edit an action's appearance, right-click on it and select "Edit" from the context menu. You can then customise the image and text for each of its states. Left-click on the image to choose an image from your filesystem or right-click on the image to reset it to the plugin-provided default.

To select another device, or to switch profiles, use the dropdowns in the top right corner. You can organise profiles into folders by prefixing the profile name with the folder name and a forward slash. You can also configure automatically switching to a profile when a specific application's window is active.

To change other options, open Settings. From here, you can also view information about your version of MandoDeck or open the configuration and log directories. To add or remove plugins, visit the Plugins tab.

### Troubleshooting

- Ensure you are running the latest version of MandoDeck, as well as recent versions of related software (e.g. Spotify or OBS).
- Check the [FAQ](https://github.com/nekename/OpenDeck/wiki/0.-FAQ) and [GitHub Issues](https://github.com/Flimando/MandoDeck/issues) to see if there's a fix for your problem already.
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

### Support forums

- [Discord](https://discord.gg/26Nf8rHvaj)
- [Matrix](https://matrix.to/#/#opendeck:matrix.org)
- [GitHub Issues](https://github.com/Flimando/MandoDeck/issues)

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

When submitting contributions, please adhere to the [Conventional Commits specification](https://conventionalcommits.org/) for commit messages. You will also need to [sign your commits](https://docs.github.com/en/authentication/managing-commit-signature-verification/signing-commits). Feel free to reach out on the support channels above for guidance when contributing!

MandoDeck is licensed under the GNU General Public License version 3.0 or later. For more details, see the LICENSE.md file.

## Showcase

![Main menu](.github/readme/mainmenu.png)
![Multi action](.github/readme/multiaction.png)
![Plugins](.github/readme/plugins.png)
![Profiles](.github/readme/profiles.png)

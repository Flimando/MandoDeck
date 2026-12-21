# MandoDeck desktop UI

See [Profiles and pages](profile-pages.md) for the current editor, screenshots, storage conventions and verification. The design review and backend comparison below document the first revision at `1807b0b`.

## Baseline and design brief

Stable [v2.14.3](https://github.com/nekename/OpenDeck/releases/tag/v2.14.3), commit `010bee1affb28e02ba5bdb961a1785fd680391f8`, also the fork's release branch at start. Use release as the comparison base. The default branch contains additional development work.

Design process used [Anthropic Frontend Design](https://github.com/anthropics/skills/tree/c82f95bc9d46711013adb11f692bcd915f559ce0/skills/frontend-design) (Apache-2.0) and [Unslop by Damir Sokolovsky, @heydamir](https://github.com/heydamir/unslop/tree/7b01aa91a3f0074dadc00d6d4b3d098ab12dcbfd/skills/unslop) ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)). Both installed manually outside this repo. The following adapts the audit method to desktop controls. No skill files or reference artwork bundled.

## Inventory and initial Unslop audit

Single client-rendered SvelteKit route, Tailwind 4 utilities plus app.css and fonts.css. Svelte stores coordinate selection, nested actions, context menu, clipboard, component references, language and settings. Changes to the settings store persist immediately. Local JSON dictionaries fall back to English, plugin translations arrive separately. Tauri invoke/listen drives the following surfaces.

| Surface and responsibilities | Observed issue in source or baseline renders |
| --- | --- |
| DeviceSelector, DeviceView and Key. Hotplug, profile events, grid navigation, drag/create/move, virtual press, copy/paste, delete, edit, physical state, OK/error overlay, encoders and Neo touch/infobar | Fixed 132px pitch, negative margins, weak silhouette, no drop indication, clipping masks on large devices |
| ActionList. Search, disclosure, drag and keyboard copy | Large icons and dividers overpower names. Search ignores translated names |
| PropertyInspectorView. Active and nested instances, iframe popouts, reload, URLs and messages | Blank space without a selection. No visible relationship to key position |
| InstanceEditor. Per-state preview, upload/drop/reset, scale, solid/background colours, type and stroke | Compressed controls, crowded text styles and competing canvas behind dialog |
| ParentActionView. Multi/toggle children, delays, delete, paste and drop | Tall rows and oversized cube compete with sequence |
| ProfileManager. Folders, create/switch/duplicate/rename/delete, default and per-app mappings | Management hidden in dropdown, full-window sparse forms, application view header only names device |
| SettingsView. Language, background, startup, updates, statistics, brightness, rotation, sleep, lock, discovery, Wine, debug, backup/restore, folders, build and support links | Twelve settings form one ragged column. Sliders lack values. Important explanations require hover |
| PluginManager, ListedPlugin, PluginDetails. Installed status/version/update, reload, settings, logs, remove, local install, catalogue, archive, Tacto, deep links, README, assets | Oversized tiles, blank built-in action, search limited to store, indefinite loading on failure |
| Popup, Tooltip, NoDevicesDetected. Escape, focus, help, restart and Linux udev guidance | Edge-to-edge overlays, hover-only help, low contrast. File pickers, confirmations, errors and notifications owned by native runtime keep platform styling |
| Bundled Starter Pack HTML. Command, URL, input simulation, profile and brightness | Tiny square fields. Style only its local stylesheet. Third-party documents retain their own CSS and scripts |

Keep rendererHelper canvas resolution and hardware dispatch separate from visual sizing. Preserve dynamic port discovery, iframe lifetime, postMessage payloads, SDK, macOS colour input handling, Linux Flatpak hints, Windows Wine visibility and Darwin sizing allowance.

## Direction before implementation

- Product. Operators assign and test hardware controls while working in a studio.
- Character. Tactile, quiet, precise.
- Material. Graphite control surface under cool desk lighting.
- Focus. Actual profile imagery inside recessed key wells, with machined rotary controls.
- Signature. Repeat the key position from the hardware grid in the inspector header.

Frontend Design layout study, left-aligned controls around a centred device

```
A  [device] [profile] [tools] | [actions/search]
   [       chassis          ] | [groups        ]
   [position  action        ] | [actions       ]
   [inspector               ] | [              ]

B  [device] [chassis] [inspector] [actions]
```

Choose A. Four simultaneous columns in B starve wide decks and embedded plugin forms at 800px. Keep dialogs bounded, with independent scrolling and a left settings index. Reserve material depth for hardware. No decorative illustration.

Tokens planned from the Unslop spacing, tokens, signs, CJK and visual references. Stage #15171b, panel #1e2127, raised #292d35, text #eef1f5, secondary #b6bdc9, selection #72d6ce. Bundled Fira Sans 12/14/16/20, regular through semibold, tabular figures. 4px spacing scale, 32px controls, 40px list rhythm, Phosphor 18px, 120ms feedback with reduced motion override.

## Implementation and visual review

MandoDeck uses the mandodeck executable and retains the legacy configuration identifier. The CSS tokens and UI-only font aliases live in src/tokens.css and src/app.css. Per-view rules live alongside the Svelte components. The one change under plugins is the private Starter Pack sdpi.css for its five built-in HTML documents. No third-party assets or HTML were patched. The window can shrink to 800 × 600 for larger devices, while the existing model-based opening size remains. When keys would fall below a 56px pitch the stage scrolls.

Reviewed production builds in headless Chromium with the same simulated Tauri responses, original icons and local Starter Pack HTML. The screenshots illustrate fixtures. Catalogues, README responses, device IDs, profiles and plugin statuses are test inputs. No live installation, hardware or third-party plugin is depicted. The harness runs outside the shipped project.

| Unslop pass | Finding and revision |
| --- | --- |
| Spacing | Replaced uneven action and multi-action rows with a compact rhythm. Increased margins around delay controls and aligned inputs independently of label length. |
| Colour | Neutral panels separate stage, controls and fields. Selection uses teal and shape, disconnected plugins get text beside the warning icon. |
| Icons | Phosphor controls replace text crosses. A small grip marks draggable actions. Kept real action graphics and hardware OK/error overlays. |
| Copy | Moved warnings from hover to inline text, added search and network feedback and short category names in all six locale files. Retained external support destinations. |
| Type | First render exposed multiple Fira Sans files declared at normal weight, resolving to Thin. Explicit UI aliases for Regular, Medium and SemiBold preserve the existing device font map. |
| Layout | First iteration shrank the deck between pointer down and click when revealing an inspector. Reserved stable panel height, verified selection and context editing again. Shortcuts occupy the inactive area. |
| Details | Native modal stacking keeps focus inside the active dialog. Nested Escape initially closed the underlying plugin view too. Rechecked the three-dialog release asset flow after handling cancellation. Added profile management shortcut, range readouts and visible keyboard outlines. |
| Visual identity | The grid follows hardware dimensions. Dial rings, touch points, wide Neo display, inset key faces and the selected position in the lower strip distinguish this workspace from a generic dashboard. The rich imagery comes from actual profiles. |
| Motion | Short surface, outline and switch feedback only. No animation of grid geometry. Reduced-motion CSS disables transitions. No new timers. |

## Build and installation

Use the upstream [Tauri prerequisites](https://tauri.app/start/prerequisites/), stable Rust with Cargo and Deno 2. On Arch/CachyOS install the native toolchain, WebKitGTK 4.1, AppIndicator, librsvg, patchelf, xdg-utils and development files for udev and D-Bus. The workflow lists Debian package equivalents. From the fork checkout run

```sh
git switch feat/modern-ui
deno install --frozen
deno task check
deno lint
deno task build
deno task tauri dev
# After exiting the development window
deno task tauri build
```

Use the matching installer in src-tauri/target/release/bundle or make the bundled Linux AppImage executable and launch it. Keep the upstream udev rules for device access. The upstream download script targets upstream releases. Back up existing settings first and close any running OpenDeck instance before testing this fork. Both builds use the same storage and app identity.

## Syncing stable releases

Keep origin pointing at Flimando/MandoDeck. Add upstream once in a fresh clone. Pick the next non-prerelease tag from the upstream releases page and replace TAG below. Start from the branch carrying the merged UI.

```sh
git remote add upstream https://github.com/nekename/OpenDeck
git fetch upstream --tags
git rev-parse TAG^{commit}
git switch -c sync/TAG
git merge --no-commit --no-ff TAG
git diff --exit-code TAG -- src-tauri ':(glob)**/*.rs' ':(glob)**/manifest*.json'
git diff TAG -- src/lib plugins
```

Resolve UI conflicts against the new release, keeping the upstream renderer, interfaces, plugin scripts and settings format. Inspect any newly introduced controls and locale keys. Run the checks above, repeat the comparison on real devices with an existing profile and external plugins, then commit and open a PR within the fork. Never push to upstream.

## Verification on the release comparison

- Deno 2.9.9, frozen release dependencies. Svelte check including TypeScript reported zero errors and warnings. Deno lint passed on 19 files. Vite production build passed. Both builds warn that the pinned SvelteKit imports untrack, fork and settled from Svelte 4. No dependency upgrades made.
- Standalone Playwright regression run in Chromium. Verified A2 selection, arrow to A3, five inspector frame selections, image editor title and text change dispatch, category search after collapse, drag/create and drag/move dispatch, both parent views, twelve settings fields, checkbox changes, numeric and range dispatch, German locale, installed filter by version, no results, release asset dialog nesting, Escape return, offline retry, profile switch and rename dispatch, application mappings view, simulated device events and inspector popout/close. Used 800 × 600, 1076 × 780 and 1600 × 1000. No automated test target in this upstream release.
- Rust, plugin source and manifests, src/lib, build configuration, lockfile and CI unchanged. Git tree for the full src-tauri directory is `ceef18848caf8c04f702930aac83a382948afe80`. Verify with `git diff --exit-code v2.14.3 HEAD -- src-tauri src/lib ':(glob)**/*.rs' ':(glob)**/manifest*.json'`.
- Tauri build stopped at cargo metadata. Cargo and WebKitGTK development files are absent and system package installation was denied by dpkg permissions. Untested on real hardware, native WebKitGTK, Wayland/X11, Plasma/GNOME, HiDPI, macOS and Windows. Native dialogs, real settings persistence, configuration upgrades, backups/restores, application auto-switching, plugin installation/removal, SDK/WebSockets, Wine, live catalogues and third-party inspectors still require integration testing.

### Resource comparison

Local headless Chromium on loopback with intercepted data, alternating builds and one warm-up per build. Medians over five measured page loads with seven actions. Timing ends at first grid cell insertion. Heap is JS used after forced collection. Search times measure input dispatch through microtask flush, excluding paint. The 700-action stress case repeats the same seven entries and averages two measured runs per build. These estimates cannot establish native startup, CPU or process RAM.

| Measurement | v2.14.3 | UI branch |
| --- | ---: | ---: |
| Page JS gzip | 128.89 kB | 118.44 kB |
| Grid insertion | 154.9 ms | 155.7 ms |
| JS heap | 5.34 MB | 5.32 MB |
| Search, seven entries | 0.175 ms | 0.205 ms |
| Search, 700 entries | 7.58 ms | 7.97 ms |

The first implementation mounted an extra icon component per action and eagerly loaded the Markdown libraries. The final version uses a CSS grip and imports Markdown dependencies on the first README request. Localized search has a small measured cost.

## Visual comparisons

Open either image for its original resolution. Pairs share the same fixture and viewport.

| Surface | Release | UI branch |
| --- | --- | --- |
| Editor | ![Original Editor](screens/before-deck.png) | ![Updated Editor](screens/after-deck.png) |
| General settings | ![Original General settings](screens/before-settings.png) | ![Updated General settings](screens/after-settings.png) |
| Plugins | ![Original Plugins](screens/before-plugins.png) | ![Updated Plugins](screens/after-plugins.png) |
| Profiles | ![Original Profiles](screens/before-profiles.png) | ![Updated Profiles](screens/after-profiles.png) |
| Application mappings | ![Original Application mappings](screens/before-apps.png) | ![Updated Application mappings](screens/after-apps.png) |
| State editor | ![Original State editor](screens/before-edit.png) | ![Updated State editor](screens/after-edit.png) |
| Context menu | ![Original Context menu](screens/before-menu.png) | ![Updated Context menu](screens/after-menu.png) |
| Multi Action | ![Original Multi Action](screens/before-multi.png) | ![Updated Multi Action](screens/after-multi.png) |
| Plugin details | ![Original Plugin details](screens/before-details.png) | ![Updated Plugin details](screens/after-details.png) |
| Encoders | ![Original Encoders](screens/before-plus.png) | ![Updated Encoders](screens/after-plus.png) |
| Neo | ![Original Neo](screens/before-neo.png) | ![Updated Neo](screens/after-neo.png) |
| XL | ![Original XL](screens/before-sd-xl.png) | ![Updated XL](screens/after-sd-xl.png) |
| No devices | ![Original No devices](screens/before-empty.png) | ![Updated No devices](screens/after-empty.png) |

### Additional checks

- [assets](screens/after-assets.png)
- [de-deck](screens/after-de-deck.png)
- [de](screens/after-de.png)
- [error](screens/after-error.png)
- [pi0](screens/after-pi0.png)
- [pi1](screens/after-pi1.png)
- [pi2](screens/after-pi2.png)
- [pi3](screens/after-pi3.png)
- [pi4](screens/after-pi4.png)
- [settings1](screens/after-settings1.png)
- [settings2](screens/after-settings2.png)
- [settings3](screens/after-settings3.png)
- [settings4](screens/after-settings4.png)
- [small](screens/after-small.png)
- [toggle](screens/after-toggle.png)
- [xl-large](screens/after-xl-large.png)
- [xl-small](screens/after-xl-small.png)

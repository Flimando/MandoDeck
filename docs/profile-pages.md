# Profiles and pages

Choose a device and profile at the top left. The stack icon opens the profile manager. Only profiles appear there and in application mappings. Each profile shows its page count.

![Editor with a key set to go to page 3](screens/pages-jump.png)

## Using pages

- Click **+** below the deck to add a blank page. Click a number to switch pages. Page 1 holds the original profile.
- Drag **Previous page**, **Next page** or **Go to page** from **Pages** onto a free key. Alternatively, select the key, then click the action or focus it and press Enter. For **Go to page**, choose a destination in the inspector.
- Use the physical key or double-click the key in the editor. Previous and next wrap at either end and skip deleted pages. A fixed destination stays in the same profile.
- Right-click an additional page number or focus it and press Delete to remove it after confirmation. Other pages keep their numbers. If you delete a destination, choose another in the inspector. A jump to a missing page does nothing.
- Duplicate or rename a profile to copy or rename all its pages. Deleting a profile deletes its pages after confirmation.

[Profile manager](screens/pages-profile.png) · [Stream Deck +](screens/pages-plus.png) · [Neo](screens/pages-neo.png) · [XL at 800 × 600](screens/pages-small.png) · [Multi Action](screens/pages-multi.png) · [Settings](screens/pages-settings.png)

## Storage and compatibility

Existing profiles need no migration. An extra page is a sibling profile file. For example, page 2 of `Studio/Live` uses `Studio/Live~md-page-2.json`. The suffix is reserved. Keep these files together when transferring a profile. Older builds may show them as ordinary profiles and cannot operate the new page keys.

The editor handles `key_moved` for the originating device and invokes the existing profile switch. Navigation keys are standalone keypad actions. The jump destination uses the first state's name, so an edited key title does not change it. The Plus strip displays action names and visible titles. It does not emulate plugin-specific touch layouts.

The only Rust change skips offline queueing for the built-in `opendeck` ID. It has no plugin process to consume queued events. There are no new Tauri commands, storage fields or dependencies.

## Verification

Run `deno install --frozen`, `deno test`, `deno lint`, `deno task check` and `deno task build`. The screenshots show the production frontend in Chromium with simulated Tauri responses, example profile artwork and plugin groups. These examples do not ship as defaults.

Before release, test real key presses, device reconnects, native confirmation dialogs and persistence across restarts in Tauri. Back up the configuration before switching builds.

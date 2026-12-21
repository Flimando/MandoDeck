# MandoDeck CI and Release

Pull requests run Deno lint, unit tests, Svelte/TypeScript checks, a production frontend build, Linux Rust tests and a build-only Tauri matrix for Linux x64/ARM64, macOS x64/ARM64 and Windows x64. Inspect the Actions tab. Test installers are retained as workflow artifacts for seven days. The native tests do not require a physical deck; hardware and native plugin behavior still need manual smoke testing.

The Publish MandoDeck workflow runs verification before the same native package matrix. On a push to `release` it prepares a draft with a fork-specific tag (`mando-v<upstream-version>-<run-number>`), rather than moving an upstream tag. Review and publish the draft manually.

To test without publishing, run **Publish MandoDeck → Run workflow** and leave the `publish` box unchecked, or use PR CI. Manual publication is restricted to the `release` branch. The workflow must exist on the default branch for manual dispatch. The fork's Actions setting must be enabled. No personal token or signing secrets are introduced; the release job uses its repository-scoped `GITHUB_TOKEN` with contents write permission.

Packages retain OpenDeck's existing application identity and upstream version for profile/plugin compatibility. They are not a separately signed application. Back up profiles before replacing an installed build. Actual signing/notarization and hardware/device smoke testing remain release-manual checks.

# Releasing

Windows and Linux installers are built by GitHub Actions, not on the development Mac ([decision 0008](decisions/0008-windows-and-linux-releases-on-github.md)). The macOS app is built locally with `desktop/build-mac.sh`.

## Steps

1. Set the new version in `desktop/tauri.conf.json` (`"version"`) and `desktop/Cargo.toml`. Use the same number in both.
2. Run the checks: `cargo test -p geom` and `sh build.sh`.
3. Commit, then tag and push:

   ```sh
   git tag v1.2.3
   git push origin main v1.2.3
   ```

4. The **Release** workflow runs on Windows and Ubuntu. It runs the engine tests, builds the site, builds the installers and attaches them to a **draft** release named after the version.
5. Download the installers from the draft and try them on a Windows and a Linux machine.
6. Optionally attach the macOS `.dmg` from `desktop/out/` to the draft.
7. Publish the draft on GitHub. Until then, nobody else can see it.

The workflow can also be started by hand from the Actions tab ("Run workflow"); it then uses the version from `desktop/tauri.conf.json`.

## What the release contains

| System | Files | Notes |
| --- | --- | --- |
| Windows 10 and 11 | `.msi`, `-setup.exe` | Uses Microsoft Edge WebView2; the installer fetches it if it is missing. Not code-signed, so SmartScreen asks once ("More info", "Run anyway"). |
| Linux | `.deb`, `.rpm`, `.AppImage` | Built on Ubuntu 22.04 against WebKitGTK 4.1, so it runs on Ubuntu 22.04+, Debian 12+, Fedora 36+ and similar. |
| macOS | `.dmg` (optional, built locally) | Signed ad hoc only; see [Building](building.md#macos-app-desktopbuild-macsh). |

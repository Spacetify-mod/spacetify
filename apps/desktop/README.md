# Desktop app

The spacetify window, its tray icon, the Windows installer and the macOS and
Linux packages. Built with
[Tauri 2](https://tauri.app) (Rust) and [Svelte 5](https://svelte.dev)
(interface). Like the CLI, it holds no mod logic of its own: every action
calls `spacetify-core`.

```text
apps/desktop/
  src/                 the interface (Svelte + TypeScript)
    App.svelte         header, tabs, pages
    pages/             Home, Themes, Extensions, Compatibility,
                       Automatic repair, Terminal, Settings
    lib/api.ts         calls to the Rust side and the shapes it returns
    lib/state.svelte.ts  language, messages, dialogs, apply/restore steps
    dev/mock.ts        sample data, to work on the look in a browser
  src-tauri/
    src/commands.rs    every command the window can call
    src/model.rs       what the window shows, built from the core's types
    src/terminal.rs    the Terminal tab (runs the bundled `spacetify`)
    src/tray.rs        the notification-area icon and its menu
    icons/             app, tray and notification icons (from assets/)
  setup/               the installer's window (Svelte), sharing the app's look
    Setup.svelte       every screen and the way from one to the next
    mock.ts            a fake Rust side, to see each screen in a browser
  assets/              logo sources (SVG)
  scripts/bundle.mjs   builds the Windows installer
  scripts/bundle-unix.mjs  builds the macOS and Linux packages
```

The installer's Rust side is in [`apps/setup`](../setup).

## Working on it

You need Rust, Node.js 20 or newer, and on Linux the WebKitGTK packages
listed in [the Tauri prerequisites](https://tauri.app/start/prerequisites/).

```sh
cd apps/desktop
npm ci
npm run build        # needed once: the Rust side embeds these files
npx tauri dev        # opens the app, reloads on change
```

`npm run dev` alone serves the interface at <http://localhost:1420> in a
normal browser, with sample data from `src/dev/mock.ts` instead of the real
Spotify. That is the easy way to work on the look.

`npm run check` type-checks the interface. The Rust side is part of the
workspace: `cargo clippy --workspace` and `cargo test --workspace` cover it,
once `npm run build` has produced `dist/`.

The app uses the same folders and `config.toml` as the CLI, and starts the
service it finds next to itself. In development that is `target/debug`, so
build the whole workspace first (`cargo build --workspace`).

## The installer

```sh
cd apps/desktop
npm ci
npm run bundle
```

`npm run bundle` (`scripts/bundle.mjs`) builds the three programs in release
mode, then `uninstall.exe` (the installer program with nothing inside),
gathers the files to install in `target/setup-payload`, and builds the
installer with them inside. It lands in
`target/release/bundle/setup/spacetify_<version>_x64-setup.exe`. Set
`CARGO_TARGET_DIR` to build somewhere else (useful while a service built from
`target/release` is running, since Windows locks its file).

The installer is spacetify's own (`apps/setup`, Rust, with its window in
`setup/`), so it has the app's look and explains every problem in plain
words: spacetify already open (it offers to close it), a file blocked by an
antivirus, a full disk, a newer version already installed, a step that
failed after the files were copied (it can be run again). It also repairs,
updates and uninstalls. To see every screen in a browser:

```sh
npm run dev:setup    # then open http://localhost:1421/?s=update (or ?s=auto)
```

with `?s=` one of `fresh`, `older`, `same`, `newer`, `uninstall`,
`running`, `diskfull`, `blocked`, `inuse`, `other`, `partial`,
`restorefail` (see `setup/mock.ts`).

The files are copied all or nothing: everything is unpacked next to the old
files first, then swapped in; if anything fails, the old files are put back.
Only the files listed in `apps/setup/src/files.rs` are ever replaced or
removed.

What it does, for the current user only and without admin rights:

- installs `spacetify-app.exe` (the window), `spacetify.exe` (the CLI),
  `spacetify-service.exe` and `uninstall.exe` in `%LOCALAPPDATA%\spacetify`,
  with shortcuts in the Start menu and on the desktop, an entry in
  *Settings > Apps*, and the example theme and extension;
- adds that folder to the user `Path`, so `spacetify` works in any new
  terminal;
- registers the name and icon of notifications
  (`HKCU\Software\Classes\AppUserModelId\io.github.spacetify-mod.spacetify`), so
  the service's notifications show as "spacetify";
- if automatic repair was on from another copy (for example a build in
  `target\release`), moves its startup entry to the installed copy and
  restarts the service from there.

Uninstalling stops the service, removes the startup entry, the `Path` entry
and the notification name, and offers to put Spotify back to its original
state first ("No" by default). Mods, settings and backups are never deleted:
they stay in `%APPDATA%\spacetify` and `%LOCALAPPDATA%\spacetify`.

These steps are in `crates/core/src/setup.rs`, so they are tested; the
installer runs them one by one and writes what it did to a log it can open.
`spacetify installer post-install` and `pre-uninstall` (hidden commands) run
the same steps.

Note: the install folder, `%LOCALAPPDATA%\spacetify`, is also where
spacetify keeps its backups. The uninstaller only deletes the files it
installed and never a folder that is not empty, so backups are safe.

## macOS and Linux packages

The same `npm run bundle` builds them, on a Mac or on Linux
(`scripts/bundle-unix.mjs`). They are each system's usual format, made by
Tauri, not the Windows installer above:

- macOS: `spacetify.app` in a `.dmg`, universal (Apple Silicon and Intel), in
  `target/universal-apple-darwin/release/bundle/dmg/`. It needs both Rust
  targets: `rustup target add aarch64-apple-darwin x86_64-apple-darwin`.
- Linux: a `.deb` and an `.rpm` in `target/release/bundle/`, with the
  WebKitGTK packages listed in the Tauri prerequisites.

`spacetify` and `spacetify-service` are built first and placed next to the
app (`Contents/MacOS` in the `.app`, `/usr/bin` on Linux), where the app and
the service look for each other; the example mods go in its resources. The
packaging settings are passed to `tauri build` with `--config`, so a normal
`cargo build` of the app does not need the two programs. The packages run
nothing at install or uninstall.

The `.app` is signed ad hoc (`signingIdentity: "-"`): without an Apple
Developer account (paid) it cannot be signed and notarized by Apple, so
macOS asks for *Open Anyway* the first time. With an account, the
`APPLE_CERTIFICATE`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`
and `APPLE_TEAM_ID` variables of `tauri build` would do both.

The CI builds them on every push (artifacts `spacetify-macos` and
`spacetify-linux`, each with `SHA256SUMS.txt`), opens the `.dmg` and starts
the app on macOS, and installs the Linux packages on clean Ubuntu 22.04,
Debian 12 and Fedora containers, where it starts the app too.

## Signing

The CI builds the installer on every push (artifact `spacetify-windows`, with
`SHA256SUMS.txt`). Signing goes through the
[SignPath Foundation](https://signpath.org), free for open-source projects
that already publish releases, and turns on by itself once these repository
secrets exist: `SIGNPATH_API_TOKEN` and `SIGNPATH_ORGANIZATION_ID`. It runs
only for `v*` tags and manual runs, in two rounds, each approved by hand on
SignPath:

1. the four programs (`spacetify-app.exe`, `spacetify.exe`,
   `spacetify-service.exe`, `uninstall.exe`) are signed, then put back where
   `npm run bundle -- installer` packs them;
2. the installer built around them is signed in turn.

SignPath side: project `spacetify`, signing policy `release-signing`, and
two artifact configurations, `programs` and `installer`, whose XML is in
[`.signpath/`](../../.signpath).

## New versions

Once a day the background service asks GitHub for the latest release
(`crates/core/src/update.rs`) and shows a notification when it is newer; the
window asks too when it opens, and shows a banner. The answer and the user's
choices (checks off, banner closed for a version) are in
`<data>/service/update.json`.

On Windows, when the app runs from the installed folder (its
`uninstall.exe` next to it), *Update* updates in one click
(`src-tauri/src/updates.rs`): it downloads
`spacetify_<version>_x64-setup.exe` and `SHA256SUMS-windows.txt` from the
release (the addresses are built from the version, never taken from
GitHub's answer), checks the installer's SHA-256 and runs it with
`--update`. The installer then goes on without asking: it closes the app,
updates, and opens the new version. The notification's button opens the app
with `--page update`, which starts the same. Elsewhere, and for a copy run
from another folder, the button opens the release page.

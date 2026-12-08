# spacetify

**Your theme will never disappear after a Spotify update again.**

[Website](https://spacetify-mod.github.io) ·
[Download](https://github.com/spacetify-mod/spacetify/releases/latest) ·
[Gallery](https://github.com/spacetify-mod/gallery) ·
[Français](https://spacetify-mod.github.io/fr/)

A mod manager for the Spotify desktop client, built to survive Spotify
updates: when Spotify updates itself and wipes the mods, spacetify puts them
back on its own, without a command to type. Coming from Spicetify? One click
moves you over, your themes included (see
[Leaving Spicetify](#leaving-spicetify)).

> **Status: first public releases.** spacetify is used every day on Windows.
> The macOS and Linux packages are built and checked by the CI on every
> change (they install and start on clean systems), but have been tried on
> few real computers so far: reports are very welcome in the
> [issues](https://github.com/spacetify-mod/spacetify/issues).

## Why

Existing tools patch Spotify's minified JavaScript with search-and-replace
rules. Every Spotify update renames things, the rules stop matching, and mods
break until someone fixes them by hand.

spacetify takes a different approach:

- **Minimal patch.** Only two tags are added to `index.html` inside
  `xpui.spa`. Spotify's own code is never rewritten.
- **Verified backups.** The original file is backed up and checked by SHA-256
  before anything is written. `restore` gives back the exact same bytes.
- **Update-aware.** The patched file records which original it came from, so
  spacetify can tell when an update has replaced it, and never "restores" an
  older interface over a newer one.
- **No file changes at all, if you prefer.** `launch --live` injects at
  runtime through Chromium's debugging protocol instead.
- **Mods built on stable hooks.** Themes and extensions rely on Spotify's
  colour variables and `data-testid` attributes, not on generated class
  names. `spacetify doctor` checks them against the installed Spotify and
  warns before something breaks.
- **One broken mod never breaks Spotify.** Each extension runs on its own,
  and mods are validated before anything is injected.
- **Repairs itself after updates.** An optional background service notices
  when a Spotify update removes the mods and puts them back.
- **Safe mode.** Every mod of the gallery goes through the ClamAV antivirus
  and a robot that looks for hidden, scrambled or risky code, then is read
  and accepted by the spacetify team. It shows as *Verified* in the gallery
  and in the app; a mod installed by hand, or changed since, shows as *Not
  verified*.

## Install

### Windows

In one line, from PowerShell:

```powershell
iwr -useb https://raw.githubusercontent.com/spacetify-mod/spacetify/main/install.ps1 | iex
```

It downloads the installer of the [latest release](https://github.com/spacetify-mod/spacetify/releases/latest),
checks it against the SHA-256 published with it, then opens it. Or download
`spacetify_<version>_x64-setup.exe` from that page yourself.

> **"Windows protected your PC"?** spacetify is not code-signed yet: free
> signing for open-source projects (the [SignPath Foundation](https://signpath.org))
> first needs a project with a few public releases, so it comes later. Until
> then, Windows SmartScreen warns about the installer when it comes from a
> browser, as for any new program. Click *More info*, then *Run anyway*. To
> check the file first, compare `Get-FileHash .\spacetify_*_x64-setup.exe`
> with the line in `SHA256SUMS-windows.txt` on the release page. On a new
> Windows 11 where *Smart App Control* is on, unsigned programs are blocked
> outright: that will be solved by the signature.

It installs for your user only, without admin rights: the app, the
`spacetify` command (added to your `Path`, so it works in any new terminal)
and the background service, which starts with Windows from then on (turn
that off on the app's *Auto repair* page; your choice is kept, even if you
reinstall). The app sits in the notification area; closing its window does
not stop the automatic repair. Uninstall it from *Settings >
Apps*: it offers to put Spotify back first, and keeps your mods and backups.

### macOS

In one line, from the Terminal:

```sh
curl -fsSL https://raw.githubusercontent.com/spacetify-mod/spacetify/main/install.sh | sh
```

Or download the `.dmg` from the [latest release](https://github.com/spacetify-mod/spacetify/releases/latest)
(its SHA-256 is in `SHA256SUMS-macos.txt`). One file for every Mac, Apple
Silicon or Intel.

1. Open the `.dmg` and drag *spacetify* into *Applications*. Start it from
   there: from anywhere else, the automatic repair may not find its service
   after a restart.
2. spacetify is not signed by Apple (that needs a paid Apple account), so the
   first time, macOS says it cannot verify it. Click *Done*, then open
   *System Settings > Privacy & Security*, scroll down and click *Open
   Anyway* next to spacetify. macOS remembers it.

The `spacetify` command is inside the app, in
`/Applications/spacetify.app/Contents/MacOS/spacetify`; the app's *Terminal*
tab uses it directly. To uninstall, first run `spacetify restore` and
`spacetify service disable` (in that tab), then move the app to the Trash.
Your mods and backups stay.

### Linux

In one line, from a terminal:

```sh
curl -fsSL https://raw.githubusercontent.com/spacetify-mod/spacetify/main/install.sh | sh
```

Or download the `.deb` (Ubuntu, Debian, Linux Mint, Pop!\_OS…) or the
`.rpm` (Fedora, openSUSE…) from the [latest release](https://github.com/spacetify-mod/spacetify/releases/latest)
(their SHA-256 are in `SHA256SUMS-linux.txt`). They are for 64-bit Intel and
AMD processors. Open the file with your software centre, or in a terminal:

```sh
sudo apt install ./spacetify_*_amd64.deb   # Ubuntu, Debian, Mint…
sudo dnf install ./spacetify-*.x86_64.rpm  # Fedora
```

Like every system package, it asks for your password once, to install the
app, the `spacetify` command and the background service in `/usr/bin`, the
example mods in `/usr/lib/spacetify` and the menu entry. spacetify itself
still runs as your user, without admin rights. To uninstall, first run
`spacetify restore` and `spacetify service disable`, then remove the
`spacetify` package. Your mods and backups stay.

### Updates

When a new version of spacetify is out, the app shows a banner and the
background service a notification. They ask GitHub once a day (see the
[privacy policy](#privacy-policy)) and can be turned off in the app's
*Settings*. Nothing is downloaded or installed until you click.

- **Windows:** click *Update*. The app downloads the new installer from the
  release, checks it against the SHA-256 published with it, and runs it: the
  installer puts the new version in place and opens it again, in a few
  seconds. Your mods, settings and backups stay.
- **macOS and Linux:** the button opens the release page. Install the new
  version as the first one (or run the one-line command again); your mods,
  settings and backups stay.

### From source

Build with Rust 1.95 or newer (get it with [rustup](https://rustup.rs)):

```sh
git clone https://github.com/spacetify-mod/spacetify
cd spacetify
cargo install --path crates/cli
cargo install --path crates/service   # for automatic repair
```

The two programs must sit in the same folder (`cargo install` puts both in
`~/.cargo/bin`). The desktop app is built with Node.js too, see
[apps/desktop/README.md](apps/desktop/README.md).

## Usage

The desktop app has a tab for each part: Home (state of Spotify, Apply and
Restore), Themes, Extensions (with their settings), Compatibility, Automatic
repair, Submit (to send your own mod to the gallery), a Terminal that runs
the commands below, and Settings. Everything is
also available from a terminal.

Run `spacetify` on its own to open the interactive menu (arrow keys, Enter,
`q` to quit). Every action is also available as a command:

| Command                   | What it does                                       |
| ------------------------- | -------------------------------------------------- |
| `spacetify status`        | Where Spotify is, its version, and who modified it |
| `spacetify backup`        | Back up the original interface, change nothing     |
| `spacetify apply`         | Back up, then inject (safe to run again)           |
| `spacetify restore`       | Put back the original file, verified by hash       |
| `spacetify launch`        | Start Spotify                                      |
| `spacetify launch --live` | Start Spotify and inject without touching any file |
| `spacetify list`          | Installed themes and extensions                    |
| `spacetify install DIR`   | Install a theme or an extension, and turn it on    |
| `spacetify uninstall ID`  | Delete an installed theme or extension             |
| `spacetify enable ID`     | Turn an extension on, or make a theme active       |
| `spacetify disable ID`    | Turn an extension or the active theme off          |
| `spacetify theme ID`      | Choose the active theme (`none` for Spotify's own) |
| `spacetify doctor`        | Check the active mods against the installed Spotify |
| `spacetify leave-spicetify` | Move from Spicetify to spacetify, see below      |
| `spacetify new KIND ID`   | Create a theme or an extension, ready to edit      |
| `spacetify dev DIR`       | Run a mod in Spotify, reloaded at each save        |
| `spacetify service …`     | Automatic repair after updates, see below          |

Useful options: `--yes` closes Spotify without asking, `--lang en|fr` picks the
language, `--spotify-path DIR` points to a custom install, `-v` shows logs.

The interface is available in English and French. By default it follows the
system language.

### Themes and extensions

```sh
spacetify install examples/themes/midnight
spacetify install examples/extensions/hello-badge
spacetify doctor
spacetify apply
```

One theme is active at a time; any number of extensions can be on. Changes
show in Spotify after the next `apply` (or `launch --live`). Once mods have
been applied, the background service also does it for you: it applies any
change the next time Spotify is closed (see below). `restore` takes
everything out again.

### The gallery, inside Spotify

Once mods are applied, Spotify shows the spacetify logo next to its back and
forward arrows. It opens a page over the whole window where you browse the
themes and extensions of the official list, install them and turn them on or
off, without leaving Spotify. *Back to Spotify*, the logo again, Spotify's
back arrow or Escape close it.
A theme shows at once. Extensions need Spotify to restart: the *Restart
Spotify* button closes it, applies them and opens it again in a few seconds
(or it is done the next time you close Spotify).

The page needs the background service (see below), which does the work:

- The list is one file in the gallery's own repository, [`spacetify-mod/gallery`](https://github.com/spacetify-mod/gallery):
  [`gallery/index.json`](https://github.com/spacetify-mod/gallery/blob/main/gallery/index.json).
  It is downloaded when you open the gallery, kept for 10 minutes, and kept
  on disk to show something when GitHub cannot be reached.
- A mod is downloaded only when you click *Install*. Every file must have the
  SHA-256 written in the list, then the mod is checked like any other mod
  before it is installed. If anything differs, nothing is installed.
- Files are read from `raw.githubusercontent.com`, not from GitHub's API,
  which allows few requests without an account. If GitHub refuses or cannot
  be reached, the same files come from the jsDelivr mirror
  (`cdn.jsdelivr.net`); the hashes make a mirror as safe as GitHub.

Set `SPACETIFY_GALLERY` to a folder (a copy of this repository) or to a base
URL to try another list, for example before publishing a change to it.

### Submitting a mod to the gallery

Anyone can send a theme or an extension. In the app, open **Submit** (the
gallery's *Submit a mod* button leads there too), pick your mod and click
*Prepare the request*:

1. the app runs the gallery's checks on your computer, puts the mod in a
   `.zip` in your Downloads folder and opens GitHub's request form in your
   browser, already filled in (you need a free GitHub account; spacetify
   itself sends nothing over the internet);
2. you drop the `.zip` into the form and send it;
3. a robot (GitHub Actions) checks the mod again, with the ClamAV antivirus,
   and answers on the request with a security report;
4. a maintainer accepts or refuses it. You get GitHub's notification either
   way, with the reason if it is refused. An accepted mod shows in everyone's
   gallery within a few minutes.

Without the app: `spacetify gallery pack <folder>` makes the `.zip` and
prints the form's link; `spacetify gallery review <folder>` shows the
security report.

**What the robot checks.** It only reads the files, it never runs them:
that the mod is valid; that each file is what its name says and only allowed
files are there (no program, archive, hidden file or link); known viruses
(ClamAV); invisible characters and characters that reverse text; scrambled
code and code that builds code; every web address the mod contacts; access to
the Spotify account, cookies, storage, clipboard or keyboard; scripts hidden
in pictures; and for an update, what changed since the accepted version.
Anything *blocking* stops the request until it is fixed; anything *to look
at* is decided by a maintainer, who gets a link to each line. No automatic
check can prove code is safe: the report shows what a person must read.

Making your own: see [docs/themes.md](docs/themes.md) and
[docs/extensions.md](docs/extensions.md). Spicetify themes and extensions do
not work as they are, because they rely on changes Spicetify makes to
Spotify's code; the guides explain what can be carried over.

### Leaving Spicetify

The app's Home page offers it when Spicetify is found (or run
`spacetify leave-spicetify`). It shows what will happen first, then in one
click:

- **Spotify.** If Spicetify modifies it, its original interface comes back
  from Spicetify's own backup, but only if that backup was made from the
  installed version of Spotify; otherwise nothing is touched and you are
  told to run `spicetify restore` or reinstall Spotify. The folders Spicetify
  unpacked inside Spotify (`Apps/xpui`, `Apps/login`) are removed once Spotify
  no longer uses them.
- **Themes.** Every colour scheme of the themes in Spicetify's folder
  becomes a spacetify theme (ids start with `spicetify-`), and the one
  Spicetify showed becomes the active theme. Only the colours come along:
  Spicetify's `user.css` relies on changes it makes to Spotify's code. A
  theme chosen in Spicetify's Marketplace lives in Spotify's page, not in a
  file: the gallery imports its colours the next time Spotify starts.
- **Extensions.** Those with an equivalent in the gallery (Full App Display,
  Trashbin, Bookmark…) are installed from it and turned on; the others are
  listed. Spicetify's Marketplace is replaced by the gallery.
- Then the mods are applied and Spotify opens again.

Spicetify itself stays installed, unused: none of its own files are deleted.

### Automatic repair after Spotify updates

A Spotify update replaces its interface file, which removes the mods. The
background service puts them back by itself:

| Command                                   | What it does                                          |
| ----------------------------------------- | ----------------------------------------------------- |
| `spacetify service enable`                | Start the service now and at every login              |
| `spacetify service disable`               | Stop it and remove it from startup (uninstall)        |
| `spacetify service start` / `stop`        | Same, for now only                                    |
| `spacetify service status`                | Whether it runs and what it is doing                  |
| `spacetify service events`                | What it did lately (`-n 50` for more)                 |
| `spacetify service simulate-update`       | Do what an update does, to test the repair            |

The same actions are in the menu, under *Automatic repair*.

How it works:

- It sleeps until the system reports a change in Spotify's `Apps` folder,
  with a safety check every 10 minutes. Idle, it uses about 2-3 MB of memory
  and no processor time.
- It never writes while Spotify or its updater runs, nor while the file is
  still changing. Spotify usually reopens by itself after an update, so a
  notification offers a *Restart Spotify* button: it closes Spotify, puts the
  mods back and opens it again in a few seconds. Without a click, nothing is
  cut: the mods come back the next time you close Spotify, even briefly.
- It first backs up the new interface and checks it by hash, so `restore`
  always gives back the version you have, never an older one.
- It runs `doctor` on the new version and turns off mods that no longer fit
  (`spacetify enable ID` turns one back on), and says so.
- It only uses the file method. It never starts Spotify with `--live`'s
  debugging port and never needs admin rights. It downloads nothing but what
  you install from the gallery (see above), and once a day asks GitHub
  whether a new version of spacetify is out (see *Updates*).
- It keeps Spotify in step with your mods. When a theme, an extension or a
  setting changed (in the app, the CLI or the gallery), or spacetify itself
  was updated, it applies them again the next time Spotify is closed, or
  right away with the gallery's *Restart Spotify*. It compares what Spotify
  carries with what it should carry, at startup and whenever the mods or
  `config.toml` change, and does nothing when they match.
- After `spacetify restore`, it leaves Spotify alone until the next `apply`.
- Notifications show as "spacetify" once the desktop app's installer has
  registered that name. Without it (built from source), they show under
  "Windows PowerShell", since a program needs a registered name to show
  its own.

Only one service runs at a time. It talks to the CLI and the desktop app
through files in its folder. The gallery page inside Spotify cannot write
files, so the service also listens on `127.0.0.1` (never on the network),
on a port chosen once. It only answers requests that come from Spotify's
interface and carry a secret that spacetify puts into Spotify with the mods.
Both are kept in `service/gallery.json`, which only your user can read.

To test it: apply your mods, run `spacetify service enable`, then
`spacetify service simulate-update`. It puts Spotify's original interface
back exactly as an update does (Spotify is restarted if it was open). Press
*Restart Spotify* in the notification, or close Spotify, and the mods are
back a few seconds later. `spacetify service events` shows each step.

### Safety rules

- Nothing is modified while Spotify is running. You are offered to close it.
- If Spicetify has modified Spotify, spacetify changes nothing and explains
  how to switch. Inactive Spicetify leftovers are reported and left alone,
  until you choose to leave Spicetify (see above).
- The Microsoft Store and Snap versions are read-only and are detected as such.

### Live mode

`launch --live` starts Spotify with a remote debugging port bound to
`127.0.0.1` and keeps the terminal attached. Nothing is written to disk, but
while Spotify runs, any program on your computer could use that port to
control it. Use it if you understand that trade-off.

## Where files go

| What    | Windows                    | macOS                                     | Linux                      |
| ------- | -------------------------- | ----------------------------------------- | -------------------------- |
| Config  | `%APPDATA%\spacetify`      | `~/Library/Application Support/spacetify` | `~/.config/spacetify`      |
| Mods    | `%APPDATA%\spacetify`      | `~/Library/Application Support/spacetify` | `~/.config/spacetify`      |
| Backups | `%LOCALAPPDATA%\spacetify` | `~/Library/Application Support/spacetify` | `~/.local/share/spacetify` |

Mods go in the `themes` and `extensions` folders, and `config.toml` remembers
which ones are on. The service keeps its status, events and log in
`service` next to the backups (with `update.json`, the last answer about new
versions), and the last gallery list in `gallery`.

Set `SPACETIFY_HOME` to keep everything in a single folder instead.

What `spacetify service enable` adds to the system, and nothing else:

| System  | Entry                                                                       |
| ------- | --------------------------------------------------------------------------- |
| Windows | value `spacetify` in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` |
| macOS   | `~/Library/LaunchAgents/io.github.spacetify-mod.spacetify.plist`            |
| Linux   | `~/.config/autostart/spacetify-service.desktop`                             |

On Windows it shows as *spacetify* in Task Manager > Startup apps, where it
can also be turned off. `spacetify service disable` removes the entry (and
the Task Manager's on/off flag for it).

The Windows installer also adds, for the current user only: its folder in
the user `Path` (`HKCU\Environment`), the name of its notifications
(`HKCU\Software\Classes\AppUserModelId\io.github.spacetify-mod.spacetify`), and
the usual Start menu and desktop shortcuts and uninstall information
(`HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\spacetify`).
Uninstalling removes them all.

The macOS and Linux packages add nothing beyond their own files (listed
under *Install*): no step runs at install or uninstall, which is why
`spacetify restore` and `spacetify service disable` come first. The app
turns on the service's start with the computer the first time it opens,
unless you turned it off before.

To remove spacetify completely: uninstall the app (or run `spacetify restore`,
then `spacetify service disable`), then delete the folders above.

## Project layout

```text
crates/
  core/      library with all the logic, shared by every front end
    src/spotify.rs    find the install, read its version, start/stop it
    src/detect.rs     tell original, patched and Spicetify files apart
    src/backup.rs     hashed backups and atomic writes
    src/patcher/      file-based patch (mod.rs), live injection (live.rs)
                      and the injected payload (payload.rs)
    src/mods/         themes and extensions: manifests, checks, install
    src/doctor.rs     compatibility checks against the installed Spotify
    src/service/      automatic repair: main loop, autostart, events, notifications
    src/gallery/      the gallery: official list, checked downloads, local server,
                      submissions (submission.rs) and their security review (review.rs)
    src/setup.rs      what the Windows installer sets up (Path, notification name)
    src/update.rs     tells when a new version of spacetify is out
    src/config.rs     config.toml and app folders
    assets/runtime.js the code injected into Spotify that runs extensions
    assets/gallery.js the gallery page drawn inside Spotify
  cli/       the `spacetify` binary: menu and commands
  service/   the `spacetify-service` binary, which runs in the background
build/       Windows version information shared by both programs
apps/
  desktop/   the desktop app (Tauri + Svelte), and the installer's window
  setup/     the Windows installer and uninstaller (Rust side)
docs/        guides for theme and extension authors, and the roadmap
examples/    an example theme and an example extension
.github/     CI
```

The gallery itself (its list, the accepted mods, the request form and the
robot that checks every request) lives in its own repository,
[spacetify-mod/gallery](https://github.com/spacetify-mod/gallery).

## Development

The desktop app's and the installer's Rust code embed their web files, so
build them once first (Node.js 20 or newer):

```sh
cd apps/desktop && npm ci && npm run build && npm run build:setup && cd ../..
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Tests build fake `xpui.spa` archives and fake mods in temporary folders.
They never touch a real Spotify install.

Contributions are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Roadmap

1. ~~Core, CLI, backup/restore, proof of injection~~
2. ~~Themes and extensions that rely on stable selectors and CSS variables~~
3. ~~Background service that re-applies mods after a Spotify update~~
4. ~~Desktop app (Tauri) with its own Windows installer~~
5. ~~A gallery inside Spotify: browse, install and turn on themes and
   extensions without leaving Spotify~~
6. ~~Anyone can submit a theme or an extension to the gallery; a robot checks
   it and the maintainers accept or refuse each request~~
7. Signed Windows releases (SignPath Foundation), then updates in one click
   from the app

The details are in [docs/roadmap.md](docs/roadmap.md).

## Releases and antivirus software

New, unsigned programs that start with Windows and change another app's
files are sometimes flagged by mistake by antivirus software. To keep that
rare, spacetify:

- has clear names (`spacetify.exe`, `spacetify-service.exe`) and Windows
  version information (product, publisher, description, version);
- is never packed or compressed (no UPX);
- starts with Windows only through the standard per-user `Run` entry, visible
  in the Task Manager, and never copies itself anywhere;
- never asks for admin rights, never downloads a program, and never touches
  any program other than Spotify;
- downloads only the themes and extensions you install from the gallery:
  text files (CSS, JavaScript, TOML, images) that run inside Spotify like a
  web page, from this repository's official list only, when you click
  *Install*, each one checked against the SHA-256 written in the list;
- looks for new versions of itself once a day with one small request to
  GitHub, and only tells you: it never downloads or installs an update on
  its own;
- never uploads anything: to submit a mod, the app makes a `.zip` and opens
  GitHub's form in your browser, where you send it yourself;
- installs for the current user only, with its own small installer
  (`apps/setup`) that writes nothing but what is listed under *Where files
  go*. Like most uninstallers, `uninstall.exe` runs a copy of itself from the
  temporary folder, so it can remove its own file.

Every release is built by GitHub Actions from this repository, never on
someone's computer, with the SHA-256 of every file published next to it
(`SHA256SUMS-windows.txt`, `SHA256SUMS-macos.txt`, `SHA256SUMS-linux.txt`).
A version tag makes a draft release, which a team member checks and
publishes by hand. On macOS, the app is only signed ad hoc for now: Apple's
own signature and notarization need a paid Apple account.

### Code signing policy

Windows releases are to be signed through the
[SignPath Foundation](https://signpath.org). It only takes projects that
have already published releases, so the first ones are not signed; the CI
is ready and signs every release once the project is accepted. Free code
signing provided by [SignPath.io](https://signpath.io), certificate by
[SignPath Foundation](https://signpath.org).

- **What is signed:** only the programs built from this repository's own
  source by its GitHub Actions: `spacetify.exe`, `spacetify-service.exe`,
  `spacetify-app.exe`, `uninstall.exe` and the installer. The programs are
  signed first, then the installer is built around the signed programs and
  signed in turn.
- **Committers and reviewers:** the members of the
  [Spacetify-mod](https://github.com/orgs/Spacetify-mod/people) organization.
  Every change goes through a pull request and the CI before it reaches
  `main`.
- **Approvers:** [Adrix-fr](https://github.com/Adrix-fr) and
  [RandomZeleff](https://github.com/RandomZeleff). Each signing request is
  approved by hand by one of them.
- Every team member must use two-factor authentication on GitHub and
  SignPath.

### Privacy policy

spacetify does not collect or send any data about you or your computer. It
connects to the internet only:

- to download the gallery's list and the themes and extensions you choose to
  install, from this project's gallery repository on GitHub (or its jsDelivr
  mirror when GitHub cannot be reached);
- once a day, to ask GitHub's API for the number of the latest version of
  spacetify (`api.github.com/repos/spacetify-mod/spacetify/releases/latest`).
  Like any website, GitHub sees your IP address; nothing else is sent. Turn
  it off in the app's *Settings*;
- when you click *Update* (Windows), to download the new installer and its
  list of SHA-256 from that release on GitHub.

There is no account, no statistics and no tracking. Nothing is
ever uploaded: to submit a mod, the app opens GitHub's form in your browser,
where you send it yourself. An extension you install may itself contact a
website (to fetch lyrics, for example); the gallery shows which ones before
you install it.

If Microsoft Defender flags spacetify, you can report a false positive at
<https://www.microsoft.com/wdsi/filesubmission>.

## License

[GPL-3.0-or-later](LICENSE).

spacetify is not affiliated with or endorsed by Spotify AB. Modifying the
Spotify client may go against its terms of use: use it at your own risk.

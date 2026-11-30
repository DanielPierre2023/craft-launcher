# ADD Launcher

One window that installs, updates and opens **ADD Craft** and the **ADD apps**, made by
ADD Individual Solutions Ltd. Native Rust (egui), one small program, no web view.

ADD Launcher is a modified version of [ArtCraft Launcher](https://github.com/storytold/craft-launcher)
by the ArtCraft Team, under the same MIT OR Apache-2.0 licence. It is **not made or endorsed by the
ArtCraft Team**. What changed is listed in [NOTICE](NOTICE); in short:

- **ADD's own app list.** The apps are ADD Craft and ADD's builds of the open-source Craft apps,
  each a fork under [DanielPierre2023](https://github.com/DanielPierre2023), listed in
  [`crates/core/catalog.toml`](crates/core/catalog.toml). The build reads that file and its icons
  and makes no network request.
- **Releases come only from each app's own GitHub repository** and every file is checked against
  the release's `SHA256SUMS.txt` before it is installed. An app with no release yet shows as not
  available.
- **No ArtCraft services.** The hosted catalog, release feed, announcements and developer
  (Nightly) builds are switched off: the launcher contacts GitHub only.
- **ADD branding**: the ADD mark as the app, tray and header icon; the ArtCraft name, logo and
  marks, the ArtCraft apps' icons and the screenshots are removed.

> [!NOTE]
> The installers are **not code-signed** yet. Windows SmartScreen warns on first launch: choose
> **More info**, then **Run anyway**. Every download the launcher makes is checked against the
> release's checksums.

## The apps

| App | Repository | What it is for |
|---|---|---|
| **ADD Craft** | [craft-anything](https://github.com/DanielPierre2023/craft-anything) | Find out how any software works, then craft your own |
| ADD Photo | [add-photo](https://github.com/DanielPierre2023/add-photo) | Image editing |
| ADD Vector | [add-vector](https://github.com/DanielPierre2023/add-vector) | Vector illustration |
| ADD Film | [add-film](https://github.com/DanielPierre2023/add-film) | Video editing, color and sound |
| ADD Light | [add-light](https://github.com/DanielPierre2023/add-light) | Photo library and raw development |
| ADD PDF | [add-pdf](https://github.com/DanielPierre2023/add-pdf) | Reading, organizing and protecting PDFs |
| ADD Effect | [add-effect](https://github.com/DanielPierre2023/add-effect) | Motion graphics and visual effects |
| ADD Design | [add-design](https://github.com/DanielPierre2023/add-design) | Page layout and publishing |
| ADD Writer | [add-writer](https://github.com/DanielPierre2023/add-writer) | Writing and document design |
| ADD Deck | [add-deck](https://github.com/DanielPierre2023/add-deck) | Presentations and slide shows |
| ADD Grid | [add-grid](https://github.com/DanielPierre2023/add-grid) | Spreadsheets and data |
| ADD CAD | [add-cad](https://github.com/DanielPierre2023/add-cad) | Computer-aided design and drafting |
| ADD Audio | [add-audio](https://github.com/DanielPierre2023/add-audio) | Recording, editing and mixing audio |
| ADD Fig | [add-fig](https://github.com/DanielPierre2023/add-fig) | Interface design and prototyping |
| ADD Texture | [add-texture](https://github.com/DanielPierre2023/add-texture) | 3D texture painting |
| ADD Material | [add-material](https://github.com/DanielPierre2023/add-material) | Procedural material design |
| ADD Ani | [add-ani](https://github.com/DanielPierre2023/add-ani) | 2D vector animation |

To add or change an app, edit `crates/core/catalog.toml` (its header explains every field). Its
release assets must be named `<id>-<version>-<os>-<arch>[-portable].<ext>`, for example
`add-photo-0.5.0-windows-x64.msi`, and the release must carry a `SHA256SUMS.txt`.

## Download

Get the build for your computer from the
[latest release](https://github.com/DanielPierre2023/craft-launcher/releases/latest):

| File | What it is |
|---|---|
| `add-launcher-<ver>-windows-x64.msi` | Installer for Windows 10 and 11 (64-bit). Installs for the current user, no admin rights needed |
| `add-launcher-<ver>-windows-x64-portable.zip` | No install: unzip and run `add-launcher.exe`. Keeps its settings in the folder |
| `SHA256SUMS.txt` | The SHA-256 checksums of both files |

Windows is the platform ADD builds and releases for now. The code still builds for Linux, macOS,
FreeBSD and the web (see below), but ADD publishes no packages for them yet.

The launcher writes a log (`%LOCALAPPDATA%\ADD Launcher` on Windows, `AddLauncherData` beside the
portable executable) and keeps the previous two runs as `add-launcher.1.log` and
`add-launcher.2.log`. `RUST_LOG` changes what it records (`debug`, `info,zbus=warn`, …).

## Build from source

You need Rust 1.95 or newer. On Linux, install the windowing headers first
(Debian/Ubuntu: `sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev`).

```sh
git clone https://github.com/DanielPierre2023/craft-launcher
cd craft-launcher
cargo run --release -p add-launcher   # the desktop app
cargo xtask ci                        # fmt, clippy, tests and the wasm check
```

The Windows installer: `pwsh packaging/windows/package.ps1 -Arch x64` (needs the Windows SDK and
WiX v5; see the script's header). The web version builds with
[trunk](https://trunk-rs.github.io/trunk/): `rustup target add wasm32-unknown-unknown`, then
`cd apps/add-launcher-web && trunk serve`.

CI is [`.github/workflows/build.yml`](.github/workflows/build.yml): the Windows installer, tests on
Windows and Linux, formatting, clippy and the wasm check. On `main`, when the version in
`Cargo.toml` has no tag yet, it publishes a GitHub Release with the MSI, the portable zip and
`SHA256SUMS.txt`.

New contributors and AI agents: start with [`AGENTS.md`](AGENTS.md). The ADD plan is
[`docs/ADD-LAUNCHER-PLAN.md`](docs/ADD-LAUNCHER-PLAN.md).

## Keeping up with upstream

Each week the fork takes ArtCraft Launcher's improvements: `tools/add-sync/rebrand.py` renames a
fresh upstream checkout the way this fork was renamed, so only files ADD changed by hand can
conflict. `tools/add-sync/UPSTREAM_COMMIT` records the upstream commit last taken.

## Licence

MIT OR Apache-2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
Copyright (c) 2026 ArtCraft Team and the ArtCraft Launcher contributors; modifications Copyright (c)
2026 ADD Individual Solutions Ltd. Required notices are in [NOTICE](NOTICE), bundled third-party
material in [ATTRIBUTION.md](ATTRIBUTION.md). The ADD name and mark are ADD Individual Solutions
Ltd's.

# Where the launcher downloads from

- App releases come only from each app's own repository, named in `crates/core/catalog.toml` (`CraftApp::repo`): `https://github.com/DanielPierre2023/<repo>/releases` and GitHub's asset CDN (ADD Craft: `DanielPierre2023/craft-anything`; the other ADD apps: `DanielPierre2023/add-<x>`). Nothing else can add an app or move one to another repository: the list is compiled in, and the hosted catalog and release feed that upstream used for that are switched off (`hosted_catalog::ENABLED`).
- A developer's own loopback mirror (`ADD_LAUNCHER_DOWNLOAD_BASE`, `cargo xtask local`) is read only by builds with the `local-mirror` cargo feature, which release builds do not enable, and only for loopback addresses.
- Each download is verified against the release's `SHA256SUMS.txt` before it is run or installed. A release without one is refused. On macOS the launcher would also require the Developer ID signature of the app's own team (`CraftApp::mac_team`); ADD's apps have none yet, so on macOS a copy that is there is opened but nothing is installed.
- The details drawer shows no pictures: ADD's pages list none, and upstream's came from an unlicensed repository.
- Nothing contacts getartcraft.com: the hosted catalog, release feed, announcements and Nightly builds are switched off and the HTTP client refuses those addresses (`Http::get_catalog_feed_bytes`).
- Requests send the User-Agent `ADD-Launcher/<version>` and no personal details.

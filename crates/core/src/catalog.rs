//! The ADD app suite: compiled from `crates/core/catalog.toml`, with an optional signed hosted snapshot.
//!
//! The list is data so a later version can fetch it from an API; [`SUITE`] is the built-in copy.
//!
//! Text here is English, the source the UI translates from: each `tagline` has a catalog row
//! keyed by the app id (`tr_ctx(app.id, app.tagline)` in `ui-egui`).

/// Who makes an app. Official apps live under [`GITHUB_OWNER`]; a community app is maintained
/// outside ADD and is labelled as such wherever it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppKind {
    Official,
    Community,
}

/// One app in the suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CraftApp {
    /// Machine name: repo, binary, package and asset stem (`add-photo`).
    pub id: &'static str,
    /// Display name (`ADD Photo`).
    pub name: &'static str,
    /// What it's for, in a few words (English; the UI translates it by app id).
    pub tagline: &'static str,
    /// Brand colour (sRGB), for surfaces: getartcraft.com's `--app`.
    pub color: [u8; 3],
    /// The brand colour for text on a light background (the site's light `--app-ink`).
    pub ink_light: [u8; 3],
    /// The brand colour for text on a dark background (the site's dark `--app-ink`).
    pub ink_dark: [u8; 3],
    /// GitHub `owner/repo`.
    pub repo: &'static str,
    /// The repo's `owner/repo` before its owner was renamed, asked whenever `repo` has no release, so
    /// the launcher works on either side of the rename (MailCraft: `UCS-Care-Group` became `UCSLabs`).
    // lean: one former name; drop it once the old name stops redirecting (storytold/craft-launcher#1593).
    pub former_repo: Option<&'static str>,
    /// Older names its release assets may carry (`ADD PDF` shipped as `PrintCraft` until 0.2.1).
    pub former_ids: &'static [&'static str],
    /// Older display names its installers registered (`ADD PDF`'s MSI said `PrintCraft` until 0.2.1).
    pub former_names: &'static [&'static str],
    /// The `.app` bundle stem on macOS when it differs from `name` (`ArtCraft` for `ArtCraft Studio`).
    pub mac_bundle_name: Option<&'static str>,
    pub kind: AppKind,
    /// Who publishes it, as the card's byline shows it (`ArtCraft`, `Tangency Labs`).
    pub publisher: &'static str,
    /// The publisher its Windows installer names, when it isn't ArtCraft's (`ADD Individual Solutions Ltd`).
    pub msi_publisher: Option<&'static str>,
    /// The bundle id when it isn't `com.addindividualsolutions.<id>` (a community app brings its own).
    pub bundle: Option<&'static str>,
    /// Older bundle ids its Flatpak shipped under (`SolidCraft` was `com.addindividualsolutions.solidcraft`).
    pub former_bundles: &'static [&'static str],
    /// Its website, when it isn't a page on getartcraft.com (a community app has its own).
    pub site: Option<&'static str>,
    /// The Apple Developer team whose Developer ID signature its macOS build must carry. `None`
    /// while those builds carry no signature the launcher can check: it then opens a copy that's
    /// there and links to the releases, but installs nothing.
    pub mac_team: Option<&'static str>,
}

/// Whether an app's ordinary version selection must leave Nightly copies to their own channel.
/// This is a product roster, independent of host adapter availability or signing configuration.
const SEPARATE_NIGHTLY_CHANNELS: &[(&str, &str)] = &[
    ("add-photo", "DanielPierre2023/add-photo"),
    ("add-ani", "DanielPierre2023/add-ani"),
    ("add-cad", "DanielPierre2023/add-cad"),
    ("add-deck", "DanielPierre2023/add-deck"),
    ("add-design", "DanielPierre2023/add-design"),
    ("add-effect", "DanielPierre2023/add-effect"),
    ("add-fig", "DanielPierre2023/add-fig"),
    ("add-film", "DanielPierre2023/add-film"),
    ("add-grid", "DanielPierre2023/add-grid"),
    ("add-light", "DanielPierre2023/add-light"),
    ("add-material", "DanielPierre2023/add-material"),
    ("add-audio", "DanielPierre2023/add-audio"),
    ("add-texture", "DanielPierre2023/add-texture"),
    ("add-vector", "DanielPierre2023/add-vector"),
    ("add-writer", "DanielPierre2023/add-writer"),
];

impl CraftApp {
    /// This app has a separate Nightly destination on every host, even where installation refuses.
    pub fn has_separate_nightly_channel(&self) -> bool {
        self.kind == AppKind::Official && SEPARATE_NIGHTLY_CHANNELS.iter().any(|(app, repository)| self.id == *app && self.repo == *repository)
    }

    /// `com.addindividualsolutions.<id>`: macOS bundle id, Flatpak id and Linux desktop-file id.
    pub fn bundle_id(&self) -> String {
        self.bundle.map_or_else(|| format!("com.addindividualsolutions.{}", self.id), str::to_string)
    }

    pub fn releases_url(&self) -> String {
        format!("https://github.com/{}/releases", self.repo)
    }

    pub fn repo_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    /// The app's website: its own site when it has one, else its GitHub repository.
    pub fn website(&self) -> String {
        self.site.map_or_else(|| self.repo_url(), str::to_string)
    }

    /// Whether the launcher installs this app from a `kind` package.
    pub fn installs(&self, kind: crate::PackageKind) -> bool {
        kind != crate::PackageKind::Dmg || self.mac_team.is_some()
    }

    /// Whether this app runs on the given operating system.
    pub fn runs_on(&self, os: crate::Os) -> bool {
        match os {
            crate::Os::FreeBsd => self.id != "artcraft",
            _ => true,
        }
    }

    /// Bundle ids this app may be installed under, current first.
    pub fn bundle_ids(&self) -> impl Iterator<Item = String> + '_ {
        std::iter::once(self.bundle_id()).chain(self.former_bundles.iter().map(ToString::to_string))
    }

    /// Asset stems this app's releases may use, current first.
    pub fn stems(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.id).chain(self.former_ids.iter().copied())
    }

    /// Display names this app's installers may have registered, current first.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.name).chain(self.former_names.iter().copied())
    }

    /// The primary `.app` bundle stem on macOS (`ArtCraft` or `ADD Photo`).
    pub fn mac_bundle_name(&self) -> &'static str {
        self.mac_bundle_name.unwrap_or(self.name)
    }

    /// Bundle stems a macOS `.app` may carry (`ArtCraft` and `ArtCraft Studio`), release name first.
    pub fn mac_bundle_names(&self) -> impl Iterator<Item = &'static str> + '_ {
        let primary = self.mac_bundle_name();
        std::iter::once(primary)
            .chain(std::iter::once(self.name).filter(move |&n| n != primary))
            .chain(self.former_names.iter().copied().filter(move |&n| n != primary && n != self.name))
    }

    pub fn by_id(id: &str) -> Option<&'static CraftApp> {
        crate::hosted_catalog::apps().iter().find(|a| a.id == id).or_else(|| test_app(id))
    }
}

const fn app(
    id: &'static str,
    name: &'static str,
    tagline: &'static str,
    [color, ink_light, ink_dark]: [[u8; 3]; 3],
    repo: &'static str,
) -> CraftApp {
    CraftApp {
        id,
        name,
        tagline,
        color,
        ink_light,
        ink_dark,
        repo,
        former_repo: None,
        former_ids: &[],
        former_names: &[],
        mac_bundle_name: None,
        kind: AppKind::Official,
        publisher: PUBLISHER,
        msi_publisher: None,
        bundle: None,
        former_bundles: &[],
        site: None,
        mac_team: TEAM_ID,
    }
}

// The bundled suite, generated from `crates/core/catalog.toml` in its order.
include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

/// Who publishes ADD Launcher and every official ADD app: the card byline and the default
/// Manufacturer their Windows installers register.
pub const PUBLISHER: &str = "ADD Individual Solutions Ltd";

/// The Apple Developer team that must sign official macOS builds. `None`: ADD apps don't ship
/// signed macOS builds yet, so the launcher opens a copy that's there and links to the releases,
/// but installs none ([`CraftApp::installs`]).
pub const TEAM_ID: Option<&str> = None;
/// Storytold's Apple team, which signed upstream's apps; kept for the tests of the signature check.
pub const ARTCRAFT_TEAM_ID: &str = "DJ6XS33FX8";

/// ADD Launcher's home page.
pub const WEBSITE_URL: &str = "https://github.com/DanielPierre2023/craft-launcher";
/// The GitHub account every official ADD app's repository lives under. The release feed can
/// only move an app within it; a community app installs from its own repo, pinned in [`SUITE`].
pub const GITHUB_OWNER: &str = "DanielPierre2023";
/// ADD on GitHub: every ADD app's source.
pub const GITHUB_URL: &str = "https://github.com/DanielPierre2023";
/// Social accounts: (service, URL), shown as small icons. ADD lists none yet.
pub const SOCIAL: [(&str, &str); 0] = [];

/// A community chat (Discord) for the apps. `None`: ADD has none, and the launcher shows no
/// Discord link.
pub const DISCORD: Option<(&str, &str)> = None;
/// The web invite of [`DISCORD`], or an empty string.
pub const DISCORD_URL: &str = match DISCORD {
    Some((web, _)) => web,
    None => "",
};
/// The Discord application deep link of [`DISCORD`], or an empty string.
pub const DISCORD_APP_URL: &str = match DISCORD {
    Some((_, app)) => app,
    None => "",
};

/// Tests only: made-up apps for what ADD's own catalog doesn't exercise, found by
/// [`CraftApp::by_id`] (never part of [`SUITE`]). Modelled on upstream's catalog entries, so the
/// tests that came with the code keep checking the same behaviour:
/// - `solidcraft`: a community app with its own bundle id, publisher, website and Apple team,
///   which shipped under two older bundle ids;
/// - `mailcraft`: a community app whose repository moved to a new owner, with no macOS installs;
/// - `pdfcraft`: an official app that shipped as `printcraft` / `PrintCraft` before;
/// - `signedcraft`: an official app with a signed macOS build;
/// - `artcraft`: an app whose macOS bundle name differs from its display name.
#[cfg(any(test, feature = "test-support"))]
pub const TEST_APPS: [CraftApp; 5] = [
    CraftApp {
        kind: AppKind::Community,
        publisher: "Tangency Labs",
        msi_publisher: Some("SolidCraft contributors"),
        bundle: Some("io.tangencylabs.solidcraft"),
        former_bundles: &["com.addindividualsolutions.solidcraft", "com.addindividualsolutions.solvecraft"],
        site: Some("https://solidcraft.io"),
        mac_team: Some("G5QA5U5X2S"),
        ..app(
            "solidcraft",
            "SolidCraft",
            "Parametric 3D modelling",
            [[0x3a, 0x7c, 0x6b], [0x2b, 0x5f, 0x52], [0x8f, 0xd3, 0xc0]],
            "tangency-labs/solidcraft",
        )
    },
    CraftApp {
        kind: AppKind::Community,
        publisher: "UCS Labs",
        former_repo: Some("UCS-Care-Group/mailcraft"),
        bundle: Some("io.github.billsecond.mailcraft"),
        site: Some("https://mailcraft.work"),
        mac_team: None,
        ..app("mailcraft", "MailCraft", "Email", [[0x55, 0x55, 0xaa], [0x44, 0x44, 0x88], [0xaa, 0xaa, 0xff]], "UCSLabs/mailcraft")
    },
    CraftApp {
        former_ids: &["printcraft"],
        former_names: &["PrintCraft"],
        mac_team: Some(ARTCRAFT_TEAM_ID),
        ..app(
            "pdfcraft",
            "PdfCraft",
            "Reading, organizing and protecting PDFs",
            [[0xc0, 0x30, 0x30], [0xa0, 0x20, 0x20], [0xff, 0x90, 0x90]],
            "DanielPierre2023/pdfcraft",
        )
    },
    CraftApp {
        mac_team: Some(ARTCRAFT_TEAM_ID),
        ..app(
            "signedcraft",
            "SignedCraft",
            "Signed for macOS",
            [[0x30, 0x60, 0xc0], [0x20, 0x40, 0xa0], [0x90, 0xb0, 0xff]],
            "DanielPierre2023/signedcraft",
        )
    },
    CraftApp {
        former_names: &["ArtCraft"],
        mac_bundle_name: Some("ArtCraft"),
        mac_team: Some(ARTCRAFT_TEAM_ID),
        ..app(
            "artcraft",
            "ArtCraft Studio",
            "AI image and video creation",
            [[47, 123, 245], [26, 91, 196], [127, 176, 255]],
            "DanielPierre2023/artcraft",
        )
    },
];

#[cfg(any(test, feature = "test-support"))]
fn test_app(id: &str) -> Option<&'static CraftApp> {
    TEST_APPS.iter().find(|a| a.id == id)
}

#[cfg(not(any(test, feature = "test-support")))]
fn test_app(_id: &str) -> Option<&'static CraftApp> {
    None
}

/// ADD Launcher itself, described like a Craft App so it can update itself with the same
/// machinery (asset names `add-launcher-<ver>-…`, bundle id `com.addindividualsolutions.add-launcher`,
/// `ADD Launcher.app`). Not part of [`SUITE`].
pub const LAUNCHER: CraftApp = app(
    "add-launcher",
    "ADD Launcher",
    "Installs and updates the ADD apps",
    [[0x05, 0x04, 0xaa], [0x05, 0x04, 0xaa], [0x9e, 0x9d, 0xff]],
    "DanielPierre2023/craft-launcher",
);

/// The launcher's own repo, checked so it can say when a newer launcher is out.
pub const LAUNCHER_REPO: &str = "DanielPierre2023/craft-launcher";
/// The launcher's own asset stem.
pub const LAUNCHER_ID: &str = "add-launcher";

include!(concat!(env!("OUT_DIR"), "/app_icons.rs"));

/// An app's 128 px icon (PNG), from the hosted catalog when one is active, else bundled from
/// `crates/core/assets/app-icons/` (checked against `catalog.toml` at build time):
/// the UI draws it, and the Linux install puts it in the desktop menu.
pub fn app_icon_png(id: &str) -> Option<&'static [u8]> {
    if let Some(icon) = crate::hosted_catalog::icon(id) {
        return Some(icon);
    }
    bundled_app_icon_png(id).or_else(|| test_app(id).and_then(|_| bundled_app_icon_png(SUITE[0].id)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_app_has_its_icon() {
        for app in &SUITE {
            let png = app_icon_png(app.id).unwrap_or_else(|| panic!("no icon for {}", app.id));
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "{} icon isn't a PNG", app.id);
        }
        assert!(app_icon_png("notacraft").is_none());
    }

    /// Every catalog entry must have a distinct lookup key, and every official app installs only
    /// from its own repository under the ADD account.
    #[test]
    fn suite_apps_have_unique_ids_and_their_own_repos() {
        let mut ids: Vec<_> = SUITE.iter().map(|a| a.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), SUITE.len());
        for a in &SUITE {
            // `ADD Craft` is `add-craft`.
            assert_eq!(a.name.to_lowercase().replace(' ', "-"), a.id);
            match a.kind {
                // ADD Craft keeps the fork's repository name, craft-anything.
                AppKind::Official if a.id == "add-craft" => assert_eq!(a.repo, format!("{GITHUB_OWNER}/craft-anything")),
                AppKind::Official => assert_eq!(a.repo, format!("{GITHUB_OWNER}/{}", a.id)),
                AppKind::Community => assert!(!a.repo.starts_with(&format!("{GITHUB_OWNER}/")), "{} is community", a.id),
            }
        }
    }

    /// The separate Nightly roster is exactly the apps the checked-in registry
    /// (`craft-nightly-registry/v1`, copied from craft-common-actions) gives Nightly targets to.
    /// A registry change that adds or drops an app then fails this test in review instead of
    /// silently changing which stable updater leaves Nightly copies alone.
    #[test]
    fn the_separate_nightly_roster_is_the_registrys_apps_with_targets() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../native/tests/fixtures/nightly-apps.json");
        let registry: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"))).unwrap();
        let apps = registry["apps"].as_object().unwrap_or_else(|| panic!("{path} has no apps table"));
        let mut expected: Vec<(&str, &str)> = apps
            .iter()
            .filter(|(_, entry)| entry["targets"].as_array().is_some_and(|targets| !targets.is_empty()))
            .map(|(id, entry)| (id.as_str(), entry["repository"].as_str().unwrap_or_else(|| panic!("{id} has no repository"))))
            .collect();
        expected.sort_unstable();
        let mut roster: Vec<(&str, &str)> = SEPARATE_NIGHTLY_CHANNELS.to_vec();
        roster.sort_unstable();
        assert_eq!(roster, expected, "the Nightly roster and the registry's targets disagree");
        for (id, repository) in roster {
            let app = CraftApp::by_id(id).unwrap_or_else(|| panic!("{id} is not in the catalog"));
            assert!(app.kind == AppKind::Official && app.repo == repository, "{id} is not the official {repository} app");
            assert!(app.has_separate_nightly_channel(), "{id} is in the roster but not the channel lookup");
        }
    }

    /// A community app brings its own bundle id, website and Apple team, and answers to the
    /// bundle ids, asset stems and installer names it shipped under before.
    #[test]
    fn a_community_app_keeps_its_own_identity_and_former_names() {
        let community = CraftApp {
            kind: AppKind::Community,
            publisher: "Example Labs",
            bundle: Some("io.example.solidcraft"),
            former_bundles: &["com.addindividualsolutions.solidcraft", "com.addindividualsolutions.solvecraft"],
            former_ids: &["solvecraft"],
            former_names: &["SolveCraft"],
            site: Some("https://solidcraft.example"),
            mac_team: Some("G5QA5U5X2S"),
            ..app("solidcraft", "SolidCraft", "Solid modelling", [[1, 2, 3]; 3], "example-labs/solidcraft")
        };
        assert_eq!(community.bundle_id(), "io.example.solidcraft");
        assert_eq!(
            community.bundle_ids().collect::<Vec<_>>(),
            ["io.example.solidcraft", "com.addindividualsolutions.solidcraft", "com.addindividualsolutions.solvecraft"]
        );
        assert_eq!(community.stems().collect::<Vec<_>>(), ["solidcraft", "solvecraft"]);
        assert_eq!(community.names().collect::<Vec<_>>(), ["SolidCraft", "SolveCraft"]);
        assert_eq!(community.website(), "https://solidcraft.example");
        assert!(community.installs(crate::PackageKind::Dmg) && community.installs(crate::PackageKind::Msi));
        // Without an Apple team to check against, no macOS build is installed.
        let unsigned = CraftApp { mac_team: None, ..community };
        assert!(!unsigned.installs(crate::PackageKind::Dmg));
        assert!(unsigned.installs(crate::PackageKind::Msi) && unsigned.installs(crate::PackageKind::Flatpak));
    }

    /// Official ADD apps share one identity scheme: the ADD bundle prefix, their repository as
    /// their website, and no macOS installs until they ship signed macOS builds.
    #[test]
    fn official_apps_use_the_add_identity() {
        for a in SUITE.iter().filter(|a| a.kind == AppKind::Official) {
            assert_eq!(a.bundle_id(), format!("com.addindividualsolutions.{}", a.id));
            assert_eq!(a.website(), format!("https://github.com/{}", a.repo));
            assert_eq!(a.publisher, PUBLISHER);
            assert_eq!(a.mac_team, TEAM_ID);
            assert!(!a.installs(crate::PackageKind::Dmg), "{}", a.id);
            assert!(a.installs(crate::PackageKind::Msi), "{}", a.id);
        }
        let craft = CraftApp::by_id("add-craft").unwrap();
        assert_eq!(craft.repo, "DanielPierre2023/craft-anything");
        assert_eq!(craft.releases_url(), "https://github.com/DanielPierre2023/craft-anything/releases");
    }

    /// Apps can specify custom macOS bundle names and platform support.
    #[test]
    fn mac_bundle_names_and_platform_support() {
        let photo = CraftApp::by_id("add-photo").unwrap();
        assert_eq!(photo.mac_bundle_name(), "ADD Photo");
        assert_eq!(photo.mac_bundle_names().collect::<Vec<_>>(), ["ADD Photo"]);
        assert!(photo.runs_on(crate::Os::FreeBsd));
        assert!(photo.runs_on(crate::Os::Linux));
        assert!(photo.runs_on(crate::Os::MacOs));
        assert!(photo.runs_on(crate::Os::Windows));

        let custom = CraftApp {
            former_names: &["ArtCraft"],
            mac_bundle_name: Some("ArtCraft"),
            ..app(
                "artcraft",
                "ArtCraft Studio",
                "AI image and video creation",
                [[47, 123, 245], [26, 91, 196], [127, 176, 255]],
                "DanielPierre2023/artcraft",
            )
        };
        assert_eq!(custom.mac_bundle_name(), "ArtCraft");
        assert_eq!(custom.mac_bundle_names().collect::<Vec<_>>(), ["ArtCraft", "ArtCraft Studio"]);
        assert!(!custom.runs_on(crate::Os::FreeBsd));
        assert!(custom.runs_on(crate::Os::Linux));
        assert!(custom.runs_on(crate::Os::MacOs));
        assert!(custom.runs_on(crate::Os::Windows));
    }
}

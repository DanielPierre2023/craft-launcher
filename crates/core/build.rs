#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

//! Generates the compiled app suite from the checked-in `catalog.toml`.
//!
//! ADD Launcher's app list is `crates/core/catalog.toml`, reviewed like code: the build reads it
//! and the 128 px icons it names (each checked against its SHA-256) and makes no network
//! request. Upstream's build downloaded storytold's signed website catalog here instead.
//!
//! Outputs in `OUT_DIR`: `catalog.rs` (`SUITE`), `details.rs` (`DETAILS`), `app_icons.rs`,
//! `app-icons/<id>.png`, `installer-apps.txt` (official ids, for the Windows installer artwork)
//! and `catalog.toml`, the same list in the hosted-catalog schema `hosted_catalog` parses, so the
//! switched-off hosted-catalog code keeps a real document to check against.

use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

use serde::Deserialize;
use sha2::{Digest as _, Sha256};

const CATALOG: &str = "catalog.toml";
const MAX_CATALOG_BYTES: usize = 1 << 20;
const MAX_ICON_BYTES: usize = 256 << 10;
/// Where upstream's hosted catalog keeps its icons. Only written into the generated hosted-schema
/// copy, whose policy check expects it; nothing fetches it (the hosted catalog is switched off).
const HOSTED_ICON_BASE: &str = "https://getartcraft.com/launcher-app-icons";
/// The test key's seed under the `test-support` feature: public, and the same bytes as
/// `hosted_catalog::TEST_CATALOG_SEED`. Nothing a shipped build trusts is signed with it.
const TEST_CATALOG_SEED: [u8; 32] = [42; 32];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    apps: Vec<App>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct App {
    id: String,
    name: String,
    tagline: String,
    color: [u8; 3],
    ink_light: [u8; 3],
    ink_dark: [u8; 3],
    repo: String,
    former_repo: Option<String>,
    #[serde(default)]
    former_ids: Vec<String>,
    #[serde(default)]
    former_names: Vec<String>,
    kind: String,
    publisher: String,
    msi_publisher: Option<String>,
    bundle: Option<String>,
    #[serde(default)]
    former_bundles: Vec<String>,
    site: Option<String>,
    mac_team: Option<String>,
    mac_bundle_name: Option<String>,
    icon: String,
    icon_sha256: String,
    desktop_categories: Vec<String>,
    startup_wm_class: String,
    details: Option<Details>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Details {
    headline: String,
    about: String,
    platforms: String,
    #[serde(default)]
    features: Vec<Feature>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Feature {
    title: String,
    text: String,
}

fn optional(s: &Option<String>) -> String {
    s.as_ref().map_or_else(|| "None".to_owned(), |v| format!("Some({v:?})"))
}

fn slice(items: &[String]) -> String {
    format!("&{items:?}")
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// A TOML basic string.
fn toml_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn toml_list(items: &[String]) -> String {
    format!("[{}]", items.iter().map(|s| toml_str(s)).collect::<Vec<_>>().join(", "))
}

/// Checks what the compiled suite relies on, so a bad edit fails the build with a reason.
fn check(apps: &[App]) -> Result<(), String> {
    if apps.is_empty() {
        return Err(format!("{CATALOG} lists no apps"));
    }
    let mut seen = std::collections::HashSet::new();
    for app in apps {
        let id = &app.id;
        if !seen.insert(id.as_str()) {
            return Err(format!("{CATALOG}: {id} is listed twice"));
        }
        if id.is_empty()
            || !id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            || !id.starts_with(|c: char| c.is_ascii_lowercase())
        {
            return Err(format!("{CATALOG}: id {id:?} must be lowercase letters, digits and hyphens"));
        }
        let mut parts = app.repo.split('/');
        if !matches!((parts.next(), parts.next(), parts.next()), (Some(o), Some(r), None) if !o.is_empty() && !r.is_empty()) {
            return Err(format!("{CATALOG}: {id}'s repo {:?} isn't owner/name", app.repo));
        }
        if !matches!(app.kind.as_str(), "official" | "community") {
            return Err(format!("{CATALOG}: {id}'s kind must be official or community"));
        }
        if app.icon_sha256.len() != 64 || !app.icon_sha256.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()) {
            return Err(format!("{CATALOG}: {id}'s icon_sha256 must be 64 lowercase hex digits"));
        }
        if app.icon.contains("..") || Path::new(&app.icon).is_absolute() {
            return Err(format!("{CATALOG}: {id}'s icon must be a path inside crates/core"));
        }
    }
    Ok(())
}

fn load_icon(dir: &Path, app: &App) -> Result<Vec<u8>, Box<dyn Error>> {
    let path = dir.join(&app.icon);
    println!("cargo:rerun-if-changed={}", path.display());
    let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() > MAX_ICON_BYTES || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(format!("{}: {}'s icon must be a PNG of at most {MAX_ICON_BYTES} bytes", path.display(), app.id).into());
    }
    if sha256_hex(&bytes) != app.icon_sha256 {
        return Err(format!("{}: SHA-256 doesn't match {}'s icon_sha256 in {CATALOG}", path.display(), app.id).into());
    }
    Ok(bytes)
}

/// The app in the hosted-catalog schema (`hosted_catalog::Record`).
fn hosted_record(out: &mut String, app: &App) -> std::fmt::Result {
    writeln!(out, "\n[[apps]]")?;
    for (key, value) in
        [("id", &app.id), ("name", &app.name), ("tagline", &app.tagline), ("repo", &app.repo), ("kind", &app.kind), ("publisher", &app.publisher)]
    {
        writeln!(out, "{key} = {}", toml_str(value))?;
    }
    for (key, value) in [("color", app.color), ("ink_light", app.ink_light), ("ink_dark", app.ink_dark)] {
        writeln!(out, "{key} = [{}, {}, {}]", value[0], value[1], value[2])?;
    }
    for (key, value) in [
        ("msi_publisher", &app.msi_publisher),
        ("bundle", &app.bundle),
        ("site", &app.site),
        ("mac_team", &app.mac_team),
        ("mac_bundle_name", &app.mac_bundle_name),
    ] {
        if let Some(v) = value {
            writeln!(out, "{key} = {}", toml_str(v))?;
        }
    }
    for (key, value) in [
        ("former_ids", &app.former_ids),
        ("former_names", &app.former_names),
        ("former_bundles", &app.former_bundles),
        ("desktop_categories", &app.desktop_categories),
    ] {
        writeln!(out, "{key} = {}", toml_list(value))?;
    }
    writeln!(out, "startup_wm_class = {}", toml_str(&app.startup_wm_class))?;
    writeln!(out, "icon_url = {}", toml_str(&format!("{HOSTED_ICON_BASE}/{}-{}.png", app.id, app.icon_sha256)))?;
    writeln!(out, "icon_sha256 = {}", toml_str(&app.icon_sha256))?;
    if let Some(d) = &app.details {
        writeln!(
            out,
            "[apps.details]\nheadline = {}\nabout = {}\nplatforms = {}",
            toml_str(&d.headline),
            toml_str(&d.about),
            toml_str(&d.platforms)
        )?;
        for f in &d.features {
            writeln!(out, "[[apps.details.features]]\ntitle = {}\ntext = {}", toml_str(&f.title), toml_str(&f.text))?;
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("CARGO_MANIFEST_DIR missing")?);
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR missing")?);
    let catalog_path = dir.join(CATALOG);
    println!("cargo:rerun-if-changed={}", catalog_path.display());

    let catalog_bytes = fs::read(&catalog_path).map_err(|e| format!("{}: {e}", catalog_path.display()))?;
    if catalog_bytes.len() > MAX_CATALOG_BYTES {
        return Err(format!("{CATALOG} exceeds {MAX_CATALOG_BYTES} bytes").into());
    }
    let manifest: Manifest = toml::from_str(std::str::from_utf8(&catalog_bytes)?).map_err(|e| format!("{CATALOG}: {e}"))?;
    check(&manifest.apps)?;

    let out_icons = out.join("app-icons");
    fs::create_dir_all(&out_icons)?;

    // Installer artwork uses the catalog order, with no hard-coded app list.
    let installer_apps = manifest.apps.iter().filter(|app| app.kind == "official").map(|app| app.id.as_str()).collect::<Vec<_>>().join("\n");
    fs::write(out.join("installer-apps.txt"), installer_apps)?;
    let mut apps = format!("pub const SUITE: [CraftApp; {}] = [\n", manifest.apps.len());
    let count = manifest.apps.iter().filter(|a| a.details.is_some()).count();
    let mut details = format!("pub const DETAILS: [AppDetails; {count}] = [\n");
    let mut icons = String::from("fn bundled_app_icon_png(id: &str) -> Option<&'static [u8]> {\n    Some(match id {\n");
    let mut hosted = String::from("# Generated by crates/core/build.rs from catalog.toml, in the hosted-catalog schema.\n");
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_TEST_SUPPORT");
    let test_support = env::var_os("CARGO_FEATURE_TEST_SUPPORT").is_some();

    for app in &manifest.apps {
        let kind = if app.kind == "official" { "Official" } else { "Community" };
        let icon_bytes = load_icon(&dir, app)?;
        let icon_file = format!("{}.png", app.id);
        fs::write(out_icons.join(&icon_file), &icon_bytes)?;
        writeln!(icons, "        {:?} => include_bytes!(concat!(env!(\"OUT_DIR\"), \"/app-icons/{icon_file}\")),", app.id)?;

        writeln!(
            apps,
            "CraftApp {{ id: {:?}, name: {:?}, tagline: {:?}, color: {:?}, ink_light: {:?}, ink_dark: {:?}, repo: {:?}, former_repo: {}, former_ids: {}, former_names: {}, kind: AppKind::{kind}, publisher: {:?}, msi_publisher: {}, bundle: {}, former_bundles: {}, site: {}, mac_team: {}, mac_bundle_name: {} }},",
            app.id,
            app.name,
            app.tagline,
            app.color,
            app.ink_light,
            app.ink_dark,
            app.repo,
            optional(&app.former_repo),
            slice(&app.former_ids),
            slice(&app.former_names),
            app.publisher,
            optional(&app.msi_publisher),
            optional(&app.bundle),
            slice(&app.former_bundles),
            optional(&app.site),
            optional(&app.mac_team),
            optional(&app.mac_bundle_name)
        )?;
        if let Some(d) = &app.details {
            write!(
                details,
                "AppDetails {{ id: {:?}, headline: {:?}, about: {:?}, platforms: {:?}, features: &[",
                app.id, d.headline, d.about, d.platforms
            )?;
            for f in &d.features {
                write!(details, "feature({:?}, {:?}),", f.title, f.text)?;
            }
            // No screenshots: upstream's came from an unlicensed repository. Under test-support the
            // first two apps' pages list three, so the picture gallery code is tested.
            write!(details, "], shots: &[")?;
            if test_support && manifest.apps.iter().take(2).any(|a| std::ptr::eq(a, app)) {
                for (key, caption) in [("one", "The first picture"), ("two", "The second picture"), ("three", "The third picture")] {
                    write!(details, "Shot {{ key: {key:?}, caption: {caption:?} }},")?;
                }
            }
            writeln!(details, "] }},")?;
        }
        hosted_record(&mut hosted, app)?;
        // Under test-support, the first app carries a representative stable release, so the
        // switched-off feed code is tested on a signed document that has one.
        if test_support && std::ptr::eq(app, &manifest.apps[0]) {
            let asset = format!("{}-1.0.0-windows-x64.msi", app.id);
            writeln!(
                hosted,
                "[apps.releases.stable]\ntag = \"v1.0.0\"\nprerelease = false\n[[apps.releases.stable.assets]]\nname = {}\nsize_bytes = 1\ndownload_url = {}\nsha256 = {}",
                toml_str(&asset),
                toml_str(&format!("https://github.com/{}/releases/download/v1.0.0/{asset}", app.repo)),
                toml_str(&"a".repeat(64))
            )?;
        }
    }
    apps.push_str("];\n");
    details.push_str("];\n");
    icons.push_str("        _ => return None,\n    })\n}\n");

    fs::write(out.join("catalog.rs"), apps)?;
    fs::write(out.join("details.rs"), details)?;
    fs::write(out.join("app_icons.rs"), icons)?;
    fs::write(out.join("catalog.toml"), &hosted)?;
    if test_support {
        use base64::Engine as _;
        use ed25519_dalek::Signer as _;
        let signature = ed25519_dalek::SigningKey::from_bytes(&TEST_CATALOG_SEED).sign(hosted.as_bytes());
        fs::write(out.join("catalog.toml.sig"), base64::engine::general_purpose::STANDARD.encode(signature.to_bytes()))?;
    }
    Ok(())
}

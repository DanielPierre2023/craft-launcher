#!/usr/bin/env python3
"""Rename storytold's ArtCraft Launcher tree to ADD Launcher, in place.

Usage: python3 -I tools/add-sync/rebrand.py <repo root>

The weekly upstream sync runs this over a fresh checkout of storytold/craft-launcher before
merging it, so upstream changes arrive already renamed and only the files ADD changed by hand
can conflict. Run it on an upstream checkout only, never on this repository: ADD's own code
names its repositories (DanielPierre2023/craft-anything) in ways the rules would rewrite.

What it renames, in file contents and in file and folder names:
  - the launcher: ArtCraft Launcher -> ADD Launcher, artcraft-launcher -> add-launcher (and the
    _ / UPPER / CamelCase / User-Agent spellings), ai.storyteller.artcraft-launcher ->
    com.addindividualsolutions.add-launcher, storytold/craft-launcher -> DanielPierre2023/...
  - the Craft apps: each upstream app id, display name, repo and bundle id becomes its ADD
    counterpart (photocraft -> add-photo, PhotoCraft -> ADD Photo, storytold/photocraft ->
    DanielPierre2023/add-photo, ai.storyteller.photocraft -> com.addindividualsolutions.add-photo).
    In Rust code outside string literals and comments a hyphen can't appear, so ids become
    add_photo and display names AddPhoto there.
  - storytold/<name> for made-up apps in tests (brandnewcraft, photocraft-app) ->
    DanielPierre2023/<name>, and the bundle-id prefix ai.storyteller. -> com.addindividualsolutions.

What it leaves alone:
  - references to upstream issues and pull requests (storytold/photocraft#3171, photocraft#1108,
    github.com/storytold/<repo>/issues/...), which point at storytold's trackers;
  - storytold's other repositories (egui, winit, craft-libs, craft-contrib, craft-common-actions,
    craft-i18n, craft-fonts, ...), which ADD uses as they are or changes by hand;
  - apps with no ADD counterpart (artcraft, mailcraft, solidcraft, ...);
  - signed test fixtures (their bytes must stay exactly as signed);
  - licence files, NOTICE and ATTRIBUTION.md (edited by hand), Cargo.lock (cargo rewrites it),
    docs/brand/ (removed), binary files and .git.
"""

import os
import re
import sys

# upstream id -> (ADD id, ADD display name, fork repo, upstream display spellings)
APPS = {
    "photocraft": ("add-photo", "ADD Photo", "add-photo", ["PhotoCraft", "Photocraft"]),
    "vectorcraft": ("add-vector", "ADD Vector", "add-vector", ["VectorCraft"]),
    "filmcraft": ("add-film", "ADD Film", "add-film", ["FilmCraft"]),
    "lightcraft": ("add-light", "ADD Light", "add-light", ["LightCraft"]),
    "pdfcraft": ("add-pdf", "ADD PDF", "add-pdf", ["PdfCraft", "PDFCraft"]),
    "designcraft": ("add-design", "ADD Design", "add-design", ["DesignCraft"]),
    "effectcraft": ("add-effect", "ADD Effect", "add-effect", ["EffectCraft"]),
    "figcraft": ("add-fig", "ADD Fig", "add-fig", ["FigCraft"]),
    "wordcraft": ("add-writer", "ADD Writer", "add-writer", ["WordCraft"]),
    "soundcraft": ("add-audio", "ADD Audio", "add-audio", ["SoundCraft"]),
    "deckcraft": ("add-deck", "ADD Deck", "add-deck", ["DeckCraft"]),
    "cadcraft": ("add-cad", "ADD CAD", "add-cad", ["CADCraft", "CadCraft", "Cadcraft"]),
    "gridcraft": ("add-grid", "ADD Grid", "add-grid", ["GridCraft"]),
    "texturecraft": ("add-texture", "ADD Texture", "add-texture", ["TextureCraft"]),
    "materialcraft": ("add-material", "ADD Material", "add-material", ["MaterialCraft"]),
    "anicraft": ("add-ani", "ADD Ani", "add-ani", ["AniCraft"]),
    "autocraft": ("add-auto", "ADD Auto", "add-auto", ["AutoCraft"]),
    "craft-anything": ("add-craft", "ADD Craft", "craft-anything", ["Craft Anything"]),
}
OWNER = "DanielPierre2023"
BUNDLE = "com.addindividualsolutions."

SKIP_FILES = {"LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "ATTRIBUTION.md", "CONTRIBUTORS.md", "Cargo.lock"}
SKIP_DIRS = {".git", "target", "docs/brand", "tools/add-sync"}
# ADD's own files, not in upstream: never renamed (they name the upstream apps on purpose).
SKIP_PATHS = {"crates/core/catalog.toml", "docs/ADD-LAUNCHER-PLAN.md",
              # Signed bytes: a real upstream release's checksums and their detached signature.
              "crates/native/tests/fixtures/linux-release-signed/SHA256SUMS.txt"}

LAUNCHER_TEXT = [
    ("ai.storyteller.artcraft-launcher", BUNDLE + "add-launcher"),
    ("ArtCraft Launcher", "ADD Launcher"),
    ("ArtCraft-Launcher", "ADD-Launcher"),
    ('"ArtCraftLauncher/', '"ADD-Launcher/'),  # the User-Agent
    ("ArtCraftLauncher", "AddLauncher"),
    ("ARTCRAFT_LAUNCHER", "ADD_LAUNCHER"),
    ("artcraft-launcher", "add-launcher"),
    ("artcraft_launcher", "add_launcher"),
]
# What may follow storytold/<repo> or <id> when it names upstream history rather than an app.
# Start of a word: not after a letter or digit, except the `n` of a `\n` (or `\t`, ...) escape.
START = r"(?:(?<![A-Za-z0-9])|(?<=\\[ntr0]))"
UPSTREAM_REF = re.compile(r"#\d|/(?:issues|pull|discussions|commit|commits|compare|blob|tree|raw|actions|wiki)\b")
REPO = re.compile(r"(?<![A-Za-z0-9_.-])([Ss])torytold/([A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+)*)")


def is_app_repo(name):
    """A repo name that stands for an app rather than shared code: a made-up app in a test
    (brandnewcraft, photocraft-app) or an invalid name the tests check is refused (-option).
    storytold's other repositories (egui, winit, craft-libs, ...) keep their owner."""
    return name.endswith("craft") or name.startswith("-") or any(name.startswith(a + "-") for a in APPS)


def repo_rules(text):
    """storytold/<repo> and bundle ids, in any context."""
    def repo(m):
        name = m.group(2)
        # `Storytold/...` checks that owners match case-insensitively: keep a case that differs.
        owner = OWNER if m.group(1) == "s" else OWNER.lower()
        if UPSTREAM_REF.match(text, m.end()):
            return m.group(0)
        if name == "craft-launcher" or name.startswith("add-launcher"):
            return f"{owner}/{name}"
        if name in APPS:
            return f"{owner}/{APPS[name][2]}"
        if is_app_repo(name):
            return f"{owner}/{name}"
        return m.group(0)
    text = REPO.sub(repo, text)
    # The owner alone, in code that builds or checks app repos (`"storytold/"`, `storytold/{id}`).
    text = re.sub(r'(?<![A-Za-z0-9_.-])storytold/(?=["{])', OWNER + "/", text)
    # Container image names are lowercase.
    text = text.replace(f"ghcr.io/{OWNER}/", f"ghcr.io/{OWNER.lower()}/")
    text = re.sub(START + r"ai\.storyteller\.([a-z0-9-]+)\b", lambda m: BUNDLE + (APPS[m.group(1)][0] if m.group(1) in APPS else m.group(1)), text)
    # The prefix itself (format!("ai.storyteller.{}"), docs, the AppStream developer id).
    return re.sub(START + r"ai\.storyteller\b", BUNDLE.rstrip("."), text)


def word_rules(text, code):
    """App ids and display names. `code`: Rust outside strings and comments (no hyphens)."""
    for old, (new, disp, _repo, spellings) in APPS.items():
        snake = new.replace("-", "_")
        camel = "".join(p.capitalize() for p in new.split("-"))
        # Not inside another word (mypdfcraft stays); a `\n` or `\t` escape counts as a boundary.
        pat = re.compile(r"(?:(?<![A-Za-z0-9])|(?<=\\[ntr0]))(?<!storytold/)(?<!DanielPierre2023/)" + re.escape(old) + r"(?![A-Za-z0-9])")

        def ident(m, text_ref=None, new=new, snake=snake):
            src = m.string
            before = src[m.start() - 1] if m.start() else ""
            after = src[m.end()] if m.end() < len(src) else ""
            if UPSTREAM_REF.match(src, m.end()):
                return m.group(0)
            # Inside a longer name (photocraft_release, release_photocraft) use the snake form.
            return snake if code or before == "_" or after == "_" else new
        text = pat.sub(ident, text)
        # A display spelling as a file name is the executable in another case (`PhotoCraft.exe`
        # matches `photocraft.exe`): keep it one, in capitals.
        for sp in spellings:
            text = re.sub(START + re.escape(sp) + r"(?=\.exe\b)", new.upper(), text)
        for sp in spellings:
            text = re.sub(START + re.escape(sp) + r"(?![a-z0-9])", camel if code else disp, text)
    return text


def launcher_rules(text):
    for a, b in LAUNCHER_TEXT:
        text = text.replace(a, b)
    return text


def fix_text(text):
    text = launcher_rules(text)
    text = repo_rules(text)
    return word_rules(text, code=False)


def rust_segments(src):
    """Split Rust source into (is_code, text) runs: code vs string literals and comments."""
    out, i, n, start = [], 0, len(src), 0

    def flush(end, code):
        if end > start:
            out.append((code, src[start:end]))
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            flush(i, True); start = i
            j = src.find("\n", i)
            i = n if j < 0 else j
            flush(i, False); start = i
            continue
        if src.startswith("/*", i):
            flush(i, True); start = i
            depth, i = 1, i + 2
            while i < n and depth:
                if src.startswith("/*", i):
                    depth, i = depth + 1, i + 2
                elif src.startswith("*/", i):
                    depth, i = depth - 1, i + 2
                else:
                    i += 1
            flush(i, False); start = i
            continue
        m = re.match(r'(?:b|c)?r(#*)"', src[i:]) if c in "brc" and (i == 0 or not re.match(r"[A-Za-z0-9_]", src[i - 1])) else None
        if m:
            flush(i, True); start = i
            end = src.find('"' + m.group(1), i + m.end())
            i = n if end < 0 else end + 1 + len(m.group(1))
            flush(i, False); start = i
            continue
        if c == '"' or (c in "bc" and src.startswith('"', i + 1) and (i == 0 or not re.match(r"[A-Za-z0-9_]", src[i - 1]))):
            flush(i, True); start = i
            i = i + (2 if c != '"' else 1)
            while i < n and src[i] != '"':
                i += 2 if src[i] == "\\" else 1
            i += 1
            flush(i, False); start = i
            continue
        if c == "'":
            m = re.match(r"'(?:\\(?:u\{[0-9a-fA-F]+\}|x[0-9a-fA-F]{2}|.)|[^\\'])'", src[i:], re.S)
            if m:
                i += m.end()
                continue
        i += 1
    flush(n, True)
    return out


def fix_rust(src):
    src = launcher_rules(src)
    parts = []
    for code, seg in rust_segments(src):
        seg = repo_rules(seg)
        parts.append(word_rules(seg, code))
    return "".join(parts)


def fix_name(name):
    name = launcher_rules(name)
    name = re.sub(r"ai\.storyteller\.([a-z0-9-]+)", lambda m: BUNDLE + (APPS[m.group(1)][0] if m.group(1) in APPS else m.group(1)), name)
    return word_rules(name, code=False)


def skipped(rel):
    rel = rel.replace(os.sep, "/")
    return rel in SKIP_PATHS or any(rel == d or rel.startswith(d + "/") for d in SKIP_DIRS)


def main(root):
    for dp, dns, fns in os.walk(root):
        dns[:] = [d for d in dns if not skipped(os.path.relpath(os.path.join(dp, d), root))]
        for fn in fns:
            p = os.path.join(dp, fn)
            if fn in SKIP_FILES or os.path.islink(p) or skipped(os.path.relpath(p, root)):
                continue
            try:
                with open(p, encoding="utf-8", newline="") as f:
                    s = f.read()
            except (UnicodeDecodeError, OSError):
                continue
            t = fix_rust(s) if fn.endswith(".rs") else fix_text(s)
            if t != s:
                with open(p, "w", encoding="utf-8", newline="") as f:
                    f.write(t)
    for dp, dns, fns in os.walk(root, topdown=False):
        if skipped(os.path.relpath(dp, root)):
            continue
        for n in fns + dns:
            if skipped(os.path.relpath(os.path.join(dp, n), root)):
                continue
            nn = fix_name(n)
            if nn != n:
                os.rename(os.path.join(dp, n), os.path.join(dp, nn))


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else ".")

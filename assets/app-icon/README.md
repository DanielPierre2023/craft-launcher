# ADD Launcher app icon

The ADD brand mark, made by ADD Individual Solutions Ltd: the letters "ADD" in white over a gold
bar, on a rounded navy tile, in the ADD brand colours (navy `#0504AA`, gold `#E8A731` fading to
`#C48A18`). It is the same mark as ADD Craft's icon (`DanielPierre2023/craft-anything`,
`assets/app-icon/`), copied unmodified, and replaces upstream's ArtCraft "A" mark, which belongs to
the ArtCraft Team and is not part of this fork.

The letters are outlines of the glyphs "A" and "D" from **Fraunces** ExtraBold (800), converted to
paths so no font is embedded or needed at runtime. Fraunces is Copyright 2020 The Fraunces Project
Authors (github.com/undercasetype/Fraunces) and licensed under the SIL Open Font License 1.1, which
allows its glyphs to be used in artwork such as logos and icons. The icon is covered by the
repository's MIT OR Apache-2.0 license; the ADD name and mark are ADD Individual Solutions Ltd's.

## Files

- `add-launcher.svg`: the master SVG (also the hicolor scalable icon and `assets/brand/add-mark.svg`).
- `add-launcher-1024.png`, `add-launcher.ico` (16–256 px), `add-launcher.icns`: renders for the
  platforms; the `.ico` is embedded in the `.exe` by `apps/add-launcher/build.rs` and used by the MSI.
- `hicolor/<size>/apps/com.addindividualsolutions.add-launcher.png` (16–512) and
  `hicolor/scalable/apps/com.addindividualsolutions.add-launcher.svg`: Linux icon theme.
- The tray / menu-bar icon and the header mark are the same mark, in `assets/brand/`
  (`add-mark-44.png`, `add-mark-64.png`, `add-mark-256.png`, `add-mark.svg`).

## Regenerate

Run `packaging/icons.sh` (needs `resvg`) after changing `add-launcher.svg`; the `.ico` and `.icns`
are packed by `cargo xtask ico` / `cargo xtask icns`.

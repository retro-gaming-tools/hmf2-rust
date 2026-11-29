FAKK 2 Recompiled: Heavy Metal: F.A.K.K. 2 (Ritual Entertainment, 2000) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Heavy Metal: F.A.K.K. 2**: an installed game patched to 1.02 (any language), or its CD (with the UK patch 1.02 for a CD that needs it). No game data is included.

## Changes in 0.5-beta

The first public release.

- Any resolution, with Hor+ widescreen: a wide screen shows more at the sides, with a *Field of view* row in the launcher, and the HUD scales to the screen (F8 steps its size).
- The whole game: menus, every level, cut-scenes, saving and loading, music and sound.
- Keyboard and mouse as in the original, and a controller, with a light push of the left stick to walk.
- Installing from the CD (a drive, a disc image or copied files), with the UK patch 1.02 added for a CD that needs it, and the CD's other language packs.
- A launcher in the look of the game's menus, with white text and colours that colour-blind players can tell apart.

The full history is in `CHANGELOG.md`.

## Downloads

- `fakk2-rust-0.5-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `fakk2-rust-0.5-beta-linux-x64.AppImage`: make it executable and start it.
- `fakk2-rust-0.5-beta-SHA256SUMS.txt`: checksums of both.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window.

## Status

This is the first release. If something doesn't work, please open an issue and attach `fakk2-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/hmf2-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.

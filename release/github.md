FAKK 2 Recompiled: Heavy Metal: F.A.K.K. 2 (Ritual Entertainment, 2000) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Heavy Metal: F.A.K.K. 2**: an installed game patched to 1.02 (any language), or its CD (with the UK or US patch 1.02 for a CD that needs it). No game data is included.

## Changes in 0.5.3-beta

- Shift and AltGr now count when you type in the game, so the console takes underscores, capitals and the other shifted characters.
- The console is shown whole and where the game puts it: over the main menu it looked zoomed in, with only part of it on screen, and in a level the larger HUD moved parts of it.
- Starting in fullscreen no longer shows the game for a moment as a window first, and the first pictures are placed for the full screen from the start.
- A full diagonal push of the controller's left stick runs, where Julie only walked.
- Straight ahead, back and sideways are easier to hold with the left stick: it moves diagonally only when pushed more than about 22 degrees off them, where a small push to the side was enough. The launcher's *Left stick* row on *Original* keeps the original's way.
- Crouching with the controller no longer rolls by accident: Julie rolls only when the left stick is within about 30 degrees of straight left or right, and crawls forward or back otherwise, where a push a little to the side rolled. With *Left stick* on *Original* nothing changes.
- The port's folders under your home folder no longer have a colon in their names (Linux, *Files kept*): `heavy-metal-f.a.k.k.-2-rust`. If you already have the folders with the colon, they stay in use, with everything in them.

The full history is in `CHANGELOG.md`.

## Downloads

- `fakk2-rust-0.5.3-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `fakk2-rust-0.5.3-beta-linux-x64.AppImage`: make it executable and start it.
- `fakk2-rust-0.5.3-beta-SHA256SUMS.txt`: checksums of both.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window.

## Status

If something doesn't work, please open an issue and attach `fakk2-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/hmf2-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.

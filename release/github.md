FAKK 2 Recompiled: Heavy Metal: F.A.K.K. 2 (Ritual Entertainment, 2000) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Heavy Metal: F.A.K.K. 2**: an installed game patched to 1.02 (any language), or its CD (with the UK or US patch 1.02 for a CD that needs it). No game data is included.

## Changes in 0.5.2-beta

- Held mouse buttons stay held while the mouse or the controller's stick moves, so held attacks and combos are no longer cut off.
- The boss bar is whole again, at the left in the middle of the screen: with the HUD drawn larger, its fill showed at the upper left, apart from its frame.
- More CDs install: the US CD and the Argentine one with the same files (English, with the US or UK patch 1.02 added), and the Russian CD from Buka (Russian, no patch needed). Their language can also be chosen in the *Language* row.
- The US patch 1.02 (`fakk2p2.zip`) can be added to a CD that needs a patch, as the UK one can.
- The launcher shows error messages in full, on a page of their own, where it used to cut them to one line, with a button that copies the message to the clipboard. *Start game* shows the message again.
- The *Language* row names the language alone, and the disc it comes from is named in full under the rows while the row is chosen, instead of a few letters of its name beside the language.
- A change of the *Files kept* row counts at once: a game installed or unpacked right after it no longer goes to the old place.
- Several ports can share one folder: a disc is now unpacked or installed into `fakk2-rust-game` beside the program. A `game` folder from an earlier version keeps being used.

The full history is in `CHANGELOG.md`.

## Downloads

- `fakk2-rust-0.5.2-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `fakk2-rust-0.5.2-beta-linux-x64.AppImage`: make it executable and start it.
- `fakk2-rust-0.5.2-beta-SHA256SUMS.txt`: checksums of both.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window.

## Status

If something doesn't work, please open an issue and attach `fakk2-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/hmf2-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.

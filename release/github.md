FAKK 2 Recompiled: Heavy Metal: F.A.K.K. 2 (Ritual Entertainment, 2000) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Heavy Metal: F.A.K.K. 2**: an installed game patched to 1.02 (any language), or its CD (with the UK or US patch 1.02 for a CD that needs it). No game data is included.

## Changes in 0.7-beta

- Every controller button can be bound in the game's own Controls menu, A and B included, and any share, paddle or touchpad buttons your controller has: click an action's key, click it again so that it waits, then press the button. The left stick's four directions can be bound the same way, so it can turn instead of strafe. Your binds are kept, and *Default* brings back the controller's standard layout at once.
- Anti-aliasing (MSAA 2x, 4x or 8x) smooths the edges of everything the game draws: a row on the launcher's *Graphics* tab, **F1** while you play, or `--msaa=2`, `4` or `8`.
- The launcher has tabs: *Main*, *Graphics*, *Sound*, *Hotkeys* and *Advanced*. Change tab with LB and RB, Q and E, or a click. *Field of view* is now on *Graphics*, the speaker test on *Sound*, and *Skip launcher next time* on *Advanced*.
- *Quit* in the launcher keeps your settings too, not only *Start game*.
- VSync is off by default for new installations, with a row on the *Graphics* tab beside **F7**. A setting saved by an earlier version stays as it was.
- The echo with the *EAX* and *EAX2* drivers now follows the rooms' presets more closely: far sounds are wetter, and with *EAX* the echo is quieter than before. The ambience under water has no hiss.
- A new frame counter (**F10**): frames a second, the frame time and a graph of the last frames.
- The speaker test's lines no longer overlap.
- The *Hotkeys* tab lists the keys in their order.
- The game's memory is reused when it's freed, so long sessions don't fill it, and on Linux a crash now leaves a report in `fakk2-rust.log`.
- The README describes matrix surround, set in the console with `s_speaker_type 2`.

The full history is in `CHANGELOG.md`.

## Downloads

- `fakk2-rust-0.7-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `fakk2-rust-0.7-beta-linux-x64.AppImage`: make it executable and start it.
- `openal-soft-1.25.2.tar.bz2`: the unchanged source of the OpenAL Soft library that both programs come with (LGPL). You don't need it to play.
- `fakk2-rust-0.7-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window.

## Status

If something doesn't work, please open an issue and attach `fakk2-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/hmf2-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.

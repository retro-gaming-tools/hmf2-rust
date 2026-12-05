FAKK 2 Recompiled: Heavy Metal: F.A.K.K. 2 (Ritual Entertainment, 2000) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Heavy Metal: F.A.K.K. 2**: an installed game patched to 1.02 (any language), or its CD (with the UK or US patch 1.02 for a CD that needs it). No game data is included.

## Changes in 0.6-beta

- All of the original's sound modes, set in the game's *Video / Audio* menu (the README explains each): the sound drivers *Software*, *EAX*, *EAX2* and *A3D*, the echo of the levels' rooms and caves (*Reverb On*), sounds placed all round you on headphones, four speakers (*Surround* and *Quad Speakers*), and lower sound quality (11 or 22 kHz, 8-bit). There is no 5.1, since the game has none.
- A new installation starts with the *EAX2* driver, the echo on and 44 kHz. Settings from an earlier version keep *Software* with the echo off until you change them, and a saved 22 kHz, which had no effect before, becomes 44 once.
- A speaker test, in the launcher's *Advanced settings* (now on Windows too) or with `--speaker-test`.
- The echo, the 3D sound and the headphone sound are made by [OpenAL Soft](https://openal-soft.org/), which now comes with the port as a library of its own, with its licences, and with its source in each release.
- VSync is now on by default, so no picture is torn; the frame rate then follows the screen, such as 60 frames a second on a 60 Hz screen instead of 90. The game's own `r_swapInterval` console setting does nothing.
- **F7** turns VSync off and on while you play, with a short note saying which, and the choice is kept for the next start. The key can be moved on the launcher's *Hotkeys...* page, and `--vsync=off` or `--vsync=on` on the command line works too.
- Linux desktops with scaling, such as 150%: the main menu is no longer split in two, and the game draws at the screen's own pixels instead of a smaller picture that the desktop stretches.
- At 3840 x 2160 the menu's pointer reaches the whole menu: it stopped short of the right side, so that *NO* on the quit screen couldn't be clicked.
- Launcher texts that ran off the window or lost their beginning are shown whole, such as on the *Hotkeys...* page.
- Linux: the program needs glibc 2.34 or newer again. A change to the controller's left stick had made it ask for 2.35.

The full history is in `CHANGELOG.md`.

## Downloads

- `fakk2-rust-0.6-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `fakk2-rust-0.6-beta-linux-x64.AppImage`: make it executable and start it.
- `openal-soft-1.25.2.tar.bz2`: the unchanged source of the OpenAL Soft library that both programs come with (LGPL). You don't need it to play.
- `fakk2-rust-0.6-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window.

## Status

If something doesn't work, please open an issue and attach `fakk2-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/hmf2-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.

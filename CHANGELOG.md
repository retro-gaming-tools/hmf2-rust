# Changelog

Newest first. Each version has a tag `v<version>`, and `./changes.sh <old> <new>` shows the full diff between two of them.

## 0.7-beta (2026-12-16)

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

## 0.6.1-beta (2026-12-08)

- Crackling in the sound is fixed: a little less sound was made than the sound card played, and the gaps that left could be heard.
- A size picked in the game's *Video / Audio* menu is now kept for the next start. The first start uses the screen's own size, and the launcher's *Resolution* row is gone. After an update, the size you last played at stays until you pick another.
- More sizes in that menu: 16:10, such as the Steam Deck's 1280 x 800, and 21:9, such as 3440 x 1440, up to 5120 x 2160.
- The menus fill the screen's height at every resolution, with black bars only at the sides. On a screen narrower than 4:3, such as 5:4, they fill its width instead.
- *Field of view* has a new default, *Automatic*: 100 degrees up to 16:9 and more on wider screens, such as about 108 degrees at 21:9. The row is now in the launcher's *Advanced settings*. A choice made in an earlier version becomes *Automatic* once, so choose it again if you want it back.
- macOS: the port can now be built from source (*Building on macOS* in the README). The releases are still for Windows and Linux only. Thank you to [byronhulcher](https://github.com/byronhulcher) for contributing it ([pull request 5](https://github.com/retro-gaming-tools/hmf2-rust/pull/5)).

## 0.6-beta (2026-12-05)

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

## 0.5.3-beta (2026-12-04)

- Shift and AltGr now count when you type in the game, so the console takes underscores, capitals and the other shifted characters.
- The console is shown whole and where the game puts it: over the main menu it looked zoomed in, with only part of it on screen, and in a level the larger HUD moved parts of it.
- Starting in fullscreen no longer shows the game for a moment as a window first, and the first pictures are placed for the full screen from the start.
- A full diagonal push of the controller's left stick runs, where Julie only walked.
- Straight ahead, back and sideways are easier to hold with the left stick: it moves diagonally only when pushed more than about 22 degrees off them, where a small push to the side was enough. The launcher's *Left stick* row on *Original* keeps the original's way.
- Crouching with the controller no longer rolls by accident: Julie rolls only when the left stick is within about 30 degrees of straight left or right, and crawls forward or back otherwise, where a push a little to the side rolled. With *Left stick* on *Original* nothing changes.
- The port's folders under your home folder no longer have a colon in their names (Linux, *Files kept*): `heavy-metal-f.a.k.k.-2-rust`. If you already have the folders with the colon, they stay in use, with everything in them.

## 0.5.2-beta (2026-12-03)

- Held mouse buttons stay held while the mouse or the controller's stick moves, so held attacks and combos are no longer cut off.
- The boss bar is whole again, at the left in the middle of the screen: with the HUD drawn larger, its fill showed at the upper left, apart from its frame.
- More CDs install: the US CD and the Argentine one with the same files (English, with the US or UK patch 1.02 added), and the Russian CD from Buka (Russian, no patch needed). Their language can also be chosen in the *Language* row.
- The US patch 1.02 (`fakk2p2.zip`) can be added to a CD that needs a patch, as the UK one can.
- The launcher shows error messages in full, on a page of their own, where it used to cut them to one line, with a button that copies the message to the clipboard. *Start game* shows the message again.
- The *Language* row names the language alone, and the disc it comes from is named in full under the rows while the row is chosen, instead of a few letters of its name beside the language.
- A change of the *Files kept* row counts at once: a game installed or unpacked right after it no longer goes to the old place.
- Several ports can share one folder: a disc is now unpacked or installed into `fakk2-rust-game` beside the program. A `game` folder from an earlier version keeps being used.

## 0.5.1-beta (2026-11-29)

- No more thin light line at the right edge of the blue water bar when the HUD is drawn larger than the original's pixel size.

## 0.5-beta (2026-11-29)

The first public release.

- Heavy Metal: F.A.K.K. 2 (patch 1.02) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3.
- Any resolution, with Hor+ widescreen: a wide screen shows more at the sides, with a *Field of view* row in the launcher, and the HUD scales to the screen (F8 steps its size).
- The whole game: menus, every level, cut-scenes, saving and loading, music and sound.
- Keyboard and mouse as in the original, and a controller, with a light push of the left stick to walk.
- Installing from the CD (a drive, a disc image or copied files), with the UK patch 1.02 added for a CD that needs it, and the CD's other language packs.
- A launcher in the look of the game's menus, with white text and colours that colour-blind players can tell apart: the game's files, display, language, field of view, left stick, resolution, *Skip launcher next time* and *Hotkeys...*.

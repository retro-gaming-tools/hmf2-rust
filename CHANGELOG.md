# Changelog

Newest first. Each version has a tag `v<version>`, and `./changes.sh <old> <new>` shows the full diff between two of them.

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

# Heavy Metal: F.A.K.K. 2, recompiled

A native Windows and Linux version of Heavy Metal: F.A.K.K. 2, made by translating the game's original Windows program statically into Rust, on a new runtime built on SDL3. The version is in `VERSION`, and releases are at https://github.com/retro-gaming-tools/hmf2-rust/releases. On macOS there are no releases, but you can [build it yourself](#building-on-macos).

The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**No game data is included.** You need Heavy Metal: F.A.K.K. 2 with the official patch 1.02 (any language), or its CD (with the UK or US patch 1.02 file for a CD that needs it). The program reads the game's files from your copy when it starts, and checks every program file by SHA-256 before it runs.

## Enhancements

- **Widescreen**: Hor+, so a wide screen shows more at the sides, with a choice of field of view.
- **Any resolution**: the first start uses the screen's own size. Pick another in the game's Video menu (16:9, 16:10 such as the Steam Deck's 1280 x 800, 21:9 such as 3440 x 1440, or 4:3, up to 5120 x 2160); the game keeps it.
- **Full-height menus**: the 4:3 menus fill the screen's height, with black bars only at the sides, whatever resolution is picked. On a screen narrower than 4:3, such as 5:4, they fill its width instead.
- **Scaled HUD**: it grows with the resolution, in the size you pick with F8. While the console is open, the HUD and menus show at their original pixel size.
- **Controller support**: a full twin-stick layout without set-up, where a light push of the stick walks and a full push runs ([controls](#controller)).
- **Native on Windows and Linux** (AppImage): no Wine or compatibility settings.
- **Easy installation from the CD**: the port installs the game from a drive, a disc image or copied files, adds patch 1.02 where needed, and offers the CD's languages.
- **A launcher** in the look of the game, which finds and checks your game files.
- **VSync on or off**, in the launcher's Graphics tab or with F7 while you play.
- **Anti-aliasing** (MSAA 2x, 4x or 8x) for smooth edges, in the launcher's Graphics tab or with F1 while you play.

## The launcher

![The launcher](release/launcher.png)

The launcher opens before the game. Your choices are saved in `fakk2-rust.settings.ini` beside the program (beside the `.AppImage` file on Linux; see *Files kept* under the *Advanced* tab), and `--play` on the command line skips the launcher.

The settings are on tabs along the top: **Main**, **Graphics**, **Sound**, **Hotkeys** and **Advanced**. Change tab with LB and RB on a controller, Q and E, Page Up and Page Down, Ctrl+Tab (with Shift to go back), or a click on the tab. Escape or B goes back to *Main*, and leaves the launcher from there. *Start game* and *Quit* stay at the bottom of every tab. Both keep the settings for the next start.

**Main**

- **Game files** (information only): where your copy of the game is. The line below it says whether the game files were found and are the right version (patch 1.02), and whether they're an installed game or a CD.
- **Choose folder...**: pick a folder in a dialog. You can also drop a folder or disc image onto the window.
- **Choose a disc image or game file**: pick any file of the game, or a disc image of the CD.
- **Add patch 1.02**: shown only for a CD whose program isn't 1.02 yet. Pick the UK patch (`hmf2uk102.zip`) or the US patch (`fakk2p2.zip`): the zip, the program in it (`HMF2_UK_102.exe`, `fakk2_102.exe`), or its unpacked `Disk1` folder.
- **Language**: *As installed* keeps the language your copy has. With a CD chosen as the game files, its language packs are offered too: *English*, *Deutsch*, *Francais*, *Espanol* or *Italiano* from a CD with several, *English* or *Russian* from a CD of one language (*CD's own* for one the port doesn't know). While the row is chosen, the lines at the bottom name the disc the languages come from.
- **Left stick**: *Light push walks* (the default) makes a light push of the controller's left stick walk and a full push run, in any direction, while the game's *Always run* is on; it moves diagonally when the stick is more than about 22 degrees off straight ahead, back or sideways. While crouching, Julie rolls sideways only when the stick is within about 30 degrees of straight left or right, and crawls forward or back otherwise. *Original* moves at one speed however far the stick is pushed and takes each of its two axes by itself, as in the original, so a small push to the side already moves diagonally. See *Controller* below.

**Graphics**

- **Display**: *Window* or *Fullscreen*.
- **Anti-aliasing**: *Off* (the default), *2x*, *4x* or *8x* smooths the edges of everything the game draws, the higher the smoother and the more work for the graphics card. A card that offers fewer samples gets its most. The same as F1 in the game; `--msaa=2`, `4` or `8` on the command line sets it too.
- **VSync**: *Off* by default; *On* shows each picture at the screen's refresh, so none is torn. The same as F7 in the game.
- **Field of view**: how wide the view is on a wide screen. *Automatic* (the default) caps the horizontal angle at 100 degrees up to 16:9 and allows more on wider screens, such as about 108 degrees at 21:9. *90*, *95*, *100* or *105 degrees* cap it at that angle on every screen; *Full height* widens a wide screen by its whole aspect. A 4:3 screen always sees what the original showed.

**Sound**

- **Speaker test...**: checks your surround system; see *Speaker test* below.

**Hotkeys**

- Change the port's own keys (anti-aliasing, VSync, HUD size, frame counter, fullscreen, listed in the order of their keys) or controller buttons for them: choose a row, press the new key or button (Escape or B cancels); Delete, Backspace or X turns a hotkey off, and *Reset to defaults* brings back the keys below. While a row waits for its key, every key and button is taken for it, so the tab keys can be chosen as hotkeys too.

**Advanced**

- **Skip launcher next time**: *On* starts the game straight away from then on. `--launcher` on the command line, or Shift held while the port starts, brings the launcher back.
- **Files kept** (Linux only): where the port keeps its own files (settings, logs, the controller's binds, and an unpacked, installed or copied game), beside the program or in the usual Linux folders. A change counts at once and saves the settings; files already there aren't moved, and the running program's log stays where it was opened.

When something is wrong with the game files, or installing, unpacking or copying fails, the whole message is shown on a page of its own (Up and Down or the wheel scroll a long one); *Start game* shows it again. *Copy to clipboard* on that page (or C, or X on a controller) copies the message with the version number, to paste into a report; on Linux, paste it before closing the launcher unless your desktop keeps a clipboard history.

The two lines at the bottom give hints, such as where more languages come from.

The launcher works with the mouse, the keyboard (arrow keys to choose and change, Enter to confirm, Escape to go back or quit) and a controller (d-pad to choose and change, A to confirm, Start to start the game, B to go back or quit, LB and RB to change tab).

In the game, **F11** switches between fullscreen and a window, **F10** shows or hides a frame counter, and **F8** steps the HUD's size through Original, 75%, 100%, 125% and 150%, with a short note saying which (*100%* covers the share of the screen the original HUD had at 640 x 480; the choice is kept for the next start). **F7** turns VSync off and on, with a short note saying which: on shows each picture at the screen's refresh, so none is torn, and the frame rate follows the screen, such as 60 frames a second on a 60 Hz screen; off (the default; a setting saved by an earlier version stays on) shows each picture at once, at 90 frames a second, and it can tear (turn it on if you see tearing). The game's own `r_swapInterval` console setting does nothing. The choice is kept for the next start, and `--vsync=off` or `--vsync=on` on the command line sets it too. **F1** steps anti-aliasing through Off, 2x, 4x and 8x (as far as the graphics card goes), with a short note saying which; the choice is kept for the next start. **The hotkeys belong to the port**: the game never sees them. Move or turn them off on the launcher's *Hotkeys* tab if you need those keys. The game's own keys stay as they were, such as **F6** for a quick save and **F9** to load it.

## Supported versions

The port carries the programs of patch 1.02 and checks them by SHA-256:

| Version | Program | SHA-256 | Where it comes from |
|---|---|---|---|
| patch 1.02 | `fakk2.exe` | `681bc51c` | an installed game patched to 1.02 (any language), the US patch `fakk2_102.exe`, the European and Russian CDs |
| patch 1.02 | `fakk/gamex86.dll` | `f7f54f72` | the same |
| patch 1.02 | `fakk/cgamex86.dll` | `0ba4dc3e` | the same |
| UK patch 1.02 | `fakk2.exe` | `7e62194a` | the UK patch `HMF2_UK_102.exe` |
| UK patch 1.02 | `fakk/gamex86.dll` | `bcf1453a` | the same |
| UK patch 1.02 | `fakk/cgamex86.dll` | `95d23329` | the same |

The UK patch's programs are the same build, rebuilt a month later. To see your files' values, run `sha256sum fakk2.exe` (Linux), `Get-FileHash fakk2.exe` (Windows PowerShell) or `certutil -hashfile fakk2.exe SHA256` (Windows Command Prompt) in the game's folder; `fakk2-rust.log` also lists each value the port checked.

Versions 1.00 and 1.01 aren't supported: their programs differ. A CD that holds them works once a 1.02 patch is added (see *Starting*).

| CD | Languages | Needs a patch |
|---|---|---|
| European (also the Italian magazine cover CD) | English, German, French, Spanish, Italian | no |
| German | German, English | yes, UK or US |
| US, and the Argentine CD with the same files (version 1.00) | English | yes, UK or US |
| Russian (Buka) | Russian | no |

## Starting

Pick your installed game's folder (patched to 1.02), or any file in it, in the launcher, or drop the folder on the window.

Or pick the CD: a drive, a disc image or the copied files. At *Start game* the port installs the game from it into `fakk2-rust-game` beside the program (a `game` folder that an earlier version installed keeps being used), as the original's setup would, with the language chosen in the *Language* row. The European and Russian CDs already hold the 1.02 programs. A CD with another program (the German, US and Argentine ones) needs a 1.02 patch, the UK or the US one: add it with the *Add patch 1.02* row, which appears for such a CD, or with `--add-patch=FILE`. `--install-dir=DIR` installs somewhere else.

## What works

- The whole game: menus, every level, cut-scenes, saving and loading (quick save F6, quick load F9).
- Music and sound, with the original's sound drivers, reverb, quality settings and speaker setups (see *Sound* below).
- Keyboard and mouse, as in the original.
- Installing from the CD, with the UK or US patch 1.02 where needed.
- The language packs on the CD.
- A speaker test.

### Sound

The settings are the game's own, in the *Video / Audio* menu: **Sound Driver** on its first page, and **Speaker Setup**, **Reverb On**, **Sound Quality** and **Force 8-bit Sound** on its advanced page (the names are the English game's; the German one calls them *Treiber*, *Lautsprecher*, *Hall An*, *Soundqualitaet* and *Nur 8-bit Sound*). Click *Apply* to use a change: the sound restarts.

What to choose:

| You listen on | Speaker Setup | Sound Driver |
|---|---|---|
| Stereo speakers or a TV | *Normal* | *EAX2* (the default) |
| Headphones | *Headphones* | *EAX2*, or any other |
| Four speakers, or a 5.1 system | *Surround* or *Quad Speakers* | *EAX2*, or any other |

**Speaker Setup** places the sounds that come from somewhere in the game world. Music and menu sounds are plain stereo in every setting.

| Setting | What you hear |
|---|---|
| *Normal* | Stereo. With the *A3D* driver, sounds are placed for headphones instead |
| *Headphones* | Sounds are placed all round you, behind you too, for headphones (HRTF: each ear gets the sound as it would arrive from that direction). Works with every driver |
| *Surround* | Four speakers, front and rear |
| *Quad Speakers* (*Vierfach-Lautsprecher*) | The same as *Surround*. In the original this setting appears to have given plain stereo |

- **Matrix surround** (console only): `s_speaker_type 2` in the console, then `snd_restart`, puts the rear sounds into the two stereo channels, out of phase, for a receiver that decodes surround from stereo (such as Dolby Pro Logic). It's the port's own encoding, and how well the rear sounds come back depends on the receiver. The game keeps it for the next start; `s_speaker_type 0` goes back to *Normal*.
- **No 5.1**: the game has none. With four speakers, music and menu sounds stay in front, and the centre speaker and the subwoofer stay silent. The system has to offer the rear speakers: on Windows, set the output's speaker setup to 5.1 (Sound settings, *More sound settings*, *Playback*, *Configure*); on Linux, choose a 5.1 surround profile for the output in the desktop's sound settings.

**Sound Driver** stands for the kinds of sound card the game knew. No such card is needed: the port offers all four on any system, and they differ mainly in the echo.

| Driver | Echo | What it is |
|---|---|---|
| *Software* | yes | The game's sound without a special card. A far-off sound's echo fades as much as the sound itself |
| *EAX* | yes | Creative's environmental audio. Far-off sounds keep more of their echo than with *Software* |
| *EAX2* | yes | Creative's second version: like *EAX*, with its own balance of how strong and how bright the echo is. A new installation starts with it |
| *A3D* | no | Aureal's 3D sound, without echo, as in the original. With *Normal* it places sounds for headphones |

Settings from an earlier version of the port keep *Software* with the echo off until you change them.

**Reverb On** switches the echo of the levels' rooms and caves. The levels set it as you pass certain places, in about a dozen of them: the other levels, and the start of each level, have no echo, whichever driver you choose.

**Sound Quality** (11, 22 or 44 kHz) and **Force 8-bit Sound** lower the quality of everything you hear, as on an older sound card: at 11 or 22 kHz it sounds duller, and 8-bit adds a hiss that is easiest to hear with the volume slider low. The port starts with 44 kHz and 16 bits, the best. A 22 kHz saved by an earlier version, where the setting had no effect, is changed to 44 once.

The 3D sound, the reverb and the headphone sound are made by [OpenAL Soft](https://openal-soft.org/), which comes with the port as a library of its own under the GNU LGPL. Its licences are in the `OpenAL-Soft-licences` folder of the Windows zip, and in `usr/share/licenses/openal-soft` inside the AppImage; each release also holds its source (`openal-soft-*.tar.bz2`, which you don't need for playing). Its headphone data is based on the KEMAR measurements of Bill Gardner and Keith Martin, MIT Media Lab.

### Speaker test

Open it with the launcher's *Sound* tab, then *Speaker test...*; `--speaker-test` on the command line plays it instead of the game (in Steam: *Properties*, *Launch Options*). It beeps on the front left, front right, rear left and rear right speakers in turn, then lets a noise go once round you, and lights the speaker you should be hearing. The centre speaker and the subwoofer stay silent. It repeats until you press Esc, B on a controller, or click. It writes what your sound device offers to `fakk2-rust.log`.

For the rear speakers, the system has to offer them, as for the game itself (see *Sound* above).

### Controller

In the game, the controller plays as below. You can change them in the game's own Controls menu: press A on an action's key to select it, press A again so that it waits, then press the button. The left stick's four directions can be chosen the same way: push the stick while the key waits. So it can turn instead of strafe, with *Turn Left* and *Turn Right*; a direction is on or off, so it turns at one speed, and the menu shows it as an arrow key, which is what the game takes it for. The right stick can't be chosen. The menu shows two keys for each action, so a controller button can be hidden behind a keyboard key and a mouse button, as *Use* is. Every button and the d-pad can be chosen, A and B too, and any share, paddle or touchpad buttons your controller has; Start cancels. The menu names them JOY1, JOY2 and so on. Your changes are kept by the game; *Default* in the Controls menu brings back the binds below, with the game's own keys.

| Control | Does |
|---|---|
| Left stick | Walk and strafe, in eight directions. With the game's *Always run* on, a light push walks and a full push runs, diagonally too (the launcher's *Left stick* row; *Original* runs at any tilt). With *Always run* off, Julie walks. While crouching: crawl forward and back, roll left and right; there's no diagonal roll, and the stick rolls only within about 30 degrees of straight sideways |
| Right stick | Look around (turns as the mouse does, with the mouse sensitivity) |
| A | Jump |
| B | Crouch |
| X | Use |
| Y | Camera look (held) |
| LT | Left hand attack |
| RT | Right hand attack |
| LB | Previous item |
| RB | Next item |
| Back | Inventory |
| Left stick click | Run or walk (held: the reverse of *Always run*) |
| Right stick click | Centre the view |
| D-pad up | Swords |
| D-pad right | Guns |
| D-pad down | Health |
| D-pad left | Defence (shields) |
| Start | Menu (Escape) |

In the menus, both sticks move the pointer, A clicks, and B or Start go back (while the Controls menu waits for a button, only Start does).

The port's own hotkeys, such as VSync (**F7** on the keyboard), have no buttons of their own; give them one on the launcher's *Hotkeys* tab.

## Known limits

- No multiplayer: the game has none.
- No 5.1 sound: the game has none, and its *Surround* and *Quad Speakers* settings both play on four speakers (see *Sound*).
- The reverb and the sound for headphones are made by [OpenAL Soft](https://openal-soft.org/), not by the sound cards the game was made for, so they don't sound exactly as they did on those.
- The frame rate is held at no more than 90 frames a second, since the game's movement depends on its frame time. With VSync on (F7), it also follows the screen's refresh.
- The game keeps its settings in `recomp-registry.txt` in the game folder, where the original used the Windows registry.

If something doesn't work, please open an issue and attach `fakk2-rust.log`, which is beside the program (beside the `.AppImage` file on Linux). After starting again, it's `fakk2-rust-previous.log`.

## Why the source is here

So you don't have to trust a download. Everything that makes the release is in this repository:

- `src/`: the game's code, translated to Rust by the recompiler. Don't edit it by hand: it's regenerated.
- `mods/`: hand-written Rust that replaces some of the game's functions (see below).
- `runtime/`: the hand-written runtime: the CPU state, the Windows functions the game calls, video, sound and input on SDL3, and the launcher.
- `recompiler/`: the static recompiler that wrote `src/`.
- `build/`, `build.sh`, `regenerate.sh`: the Docker build for the release, and the check that the code matches your game.
- `.github/workflows/build.yml`: GitHub builds the release from a tagged commit, with build provenance.
- `CHANGELOG.md`: what changed in each version, and `changes.sh`, which shows the full diff between two versions.

## Building

You need Docker, and nothing else.

    ./build.sh

This builds an image with pinned tools (Rust, MinGW, SDL3, appimagetool), then the Windows zip and the Linux AppImage, into `dist/`.

### Building on macOS

The releases are for Windows and Linux only. Thank you to [byronhulcher](https://github.com/byronhulcher), who contributed the macOS build and tried it on Apple Silicon.

You don't need Docker here. You need:

- the Xcode Command Line Tools: `xcode-select --install`
- Rust, from [rustup.rs](https://rustup.rs/) (1.88 was used)
- SDL3, and OpenAL Soft for the 3D sound and the reverb, such as from [Homebrew](https://brew.sh/)
- your copy of the game, as above

Then, in a terminal:

```sh
brew install sdl3 openal-soft
git clone https://github.com/retro-gaming-tools/hmf2-rust.git fakk2-source
cd fakk2-source
cargo build --release --locked
ln -sf "$(brew --prefix sdl3)/lib/libSDL3.0.dylib" target/release/
ln -sf "$(brew --prefix openal-soft)/lib/libopenal.1.dylib" target/release/
./target/release/fakk2-rust
```

- The program looks for the two libraries beside itself, which is what the `ln` lines are for. Rust and the libraries must be for the same architecture (Apple Silicon or Intel).
- Choose your game files in the launcher as usual.
- To start it again, run the last line. To update, run `git pull` and the `cargo build` line.
- The settings, `fakk2-rust.log` and a game the port installs or unpacks are in `target/release/`, beside the program, so `cargo clean` deletes them.

## Checking the code against your game

    ./regenerate.sh /path/to/your/game

This builds the recompiler, runs it on your copy of the game with the settings in `recomp.json`, and compares the result with `src/` and the rest of this repository. No difference means the published code is exactly what the recompiler makes from the game.

## Checking a release

Release files built by GitHub carry a provenance attestation. With the GitHub CLI:

    gh attestation verify <file> --repo retro-gaming-tools/hmf2-rust

It tells you which workflow run and which commit built the file.

## Comparing versions

Each version has a tag `v<version>`, such as `v0.5-beta`.

    ./changes.sh 0.5-beta 0.6-beta > changes.diff

This lists the changelog entries, the commits and the files that changed, then the diff of everything written by hand: the runtime, the mods, the recompiler and the build. The translated code in `src/code/` is only summarised, because a regeneration rewrites much of it. Add `--code` for its full diff.

## Mods

Each `.rs` file in `mods/` is hand-written Rust, and a `pub fn f_XXXXXXXX(cpu: &mut Cpu)` in one replaces the game's function at that address everywhere. The translated original stays callable as `o_XXXXXXXX`. Start a mod file with `use crate::code::*;` and `use recomp_runtime::Cpu;`. A line `//! launcher: LABEL` gives the mod an On/Off row in the launcher (`launcher-off:` for one that starts off, `launcher-advanced:` for one on the advanced page), and its functions then begin with `if !host::mod_enabled(cpu, "FILE") { return o_XXXXXXXX(cpu); }`. `//! launcher-choice: LABEL = A | *B | C` gives a row with several values (`*` marks the default), read with `host::mod_choice(cpu, "FILE")`.

## Licence

The recompiler, the runtime, the mods and the build scripts are under the MIT licence in `LICENSE`.

The launcher's text is drawn in two bitmap fonts that are built into the program: Unscii-16 by Viznut (https://github.com/viznut/unscii, public domain; see `host/assets/Unscii-LICENSE.txt`) and Spleen by Frederic Cambus (https://github.com/fcambus/spleen, BSD 2-Clause; its licence is in `host/assets/Spleen-LICENSE.txt`).

The code in `src/code/` is translated from the program files of the original game, including the Microsoft C runtime it comes with. That code belongs to its rights holders, so no licence is granted for it here. This project isn't affiliated with or endorsed by them. Please buy the game.

Generated for `fakk2` by the recompiler in `recompiler/`.

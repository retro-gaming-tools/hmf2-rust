FAKK 2 Recompiled: Heavy Metal: F.A.K.K. 2 (Ritual Entertainment, 2000) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Heavy Metal: F.A.K.K. 2**: an installed game patched to 1.02 (any language), or its CD (with the UK or US patch 1.02 for a CD that needs it). No game data is included.

## Changes in 0.6.1-beta

- Crackling in the sound is fixed: a little less sound was made than the sound card played, and the gaps that left could be heard.
- A size picked in the game's *Video / Audio* menu is now kept for the next start. The first start uses the screen's own size, and the launcher's *Resolution* row is gone. After an update, the size you last played at stays until you pick another.
- More sizes in that menu: 16:10, such as the Steam Deck's 1280 x 800, and 21:9, such as 3440 x 1440, up to 5120 x 2160.
- The menus fill the screen's height at every resolution, with black bars only at the sides. On a screen narrower than 4:3, such as 5:4, they fill its width instead.
- *Field of view* has a new default, *Automatic*: 100 degrees up to 16:9 and more on wider screens, such as about 108 degrees at 21:9. The row is now in the launcher's *Advanced settings*. A choice made in an earlier version becomes *Automatic* once, so choose it again if you want it back.
- macOS: the port can now be built from source (*Building on macOS* in the README). The releases are still for Windows and Linux only. Thank you to [byronhulcher](https://github.com/byronhulcher) for contributing it ([pull request 5](https://github.com/retro-gaming-tools/hmf2-rust/pull/5)).

The full history is in `CHANGELOG.md`.

## Downloads

- `fakk2-rust-0.6.1-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `fakk2-rust-0.6.1-beta-linux-x64.AppImage`: make it executable and start it.
- `openal-soft-1.25.2.tar.bz2`: the unchanged source of the OpenAL Soft library that both programs come with (LGPL). You don't need it to play.
- `fakk2-rust-0.6.1-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, pick your game folder, CD or disc image, or drop it onto the window.

## Status

If something doesn't work, please open an issue and attach `fakk2-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/hmf2-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.

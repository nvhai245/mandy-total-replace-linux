# mandy-totalReplace for Linux (PengVIn)

Mandy's voice in place of Lucia's for **GTA VI Xbox build 1.0.2.1**, on Linux with **PengVIn**.
Lucia's lines keep their words, timing and lip-sync; only the voice is Mandy's.

This is a Linux port of [mandy-total-replace](https://github.com/JoJohanse/mandy-total-replace)
v2.1.0 by JoJohanse. The voice files are the same; the Windows loader and installer are replaced by
a native PengVIn mod and a shell installer. To make Lucia *look* like Mandy too, use the PengVIn build
of **Mandy Love** (model swap) beside it.

> **Offline / single-player only.** Do not use this mod online or with an anti-cheat-enabled build.

- **Only PengVIn is supported.** VODKA, and LARP under Wine/Proton, are not supported or tested.
- **No game file is changed.** The rebuilt archives are kept in PengVIn's mods folder, and PengVIn
  shows them to the game in place of `pack/story000/story000.rpf` and
  `pack/story000_restofworld/story000_restofworld.rpf`. The game's archive signature check, and two
  "corrupted .rpf" checks that the rebuilt archives trip, are turned off in memory while the game
  runs. VISE is not needed.
- **Safe for saves.** The mod changes only voice audio and nothing is written to your saves. Saves
  made with it load fine without it: switch it off at any time and you hear Lucia again.
  (Mandy Love is different; see [Saves and Mandy Love](#saves-and-mandy-love).)
- **Known limit: cutscene dialogue stays Lucia.** A cutscene's dialogue is one track with every
  character in it, so Lucia's lines cannot be swapped one by one as in gameplay; only a few
  cutscene banks are converted.

## Requirements

- A GTA VI Xbox 1.0.2.1 game folder with `game_scarlett_master.exe`,
  `pack/story000/story000.rpf` and `pack/story000_restofworld/story000_restofworld.rpf`.
- **PengVIn** for 1.0.2.1, 0.3.2 or later, with the game set up in it.
- `cargo` (Rust) to build the mod, and `wine` to run `tools/vicerpf/vicerpf.exe`.
- **About 21 GB free on the drive that holds PengVIn's mods folder** (see
  [Where the ~20 GB goes](#where-the-20-gb-goes)).
- Git LFS only if you want the voice model files (`voice/models/`); playing does not need them.

## Install

With the game closed, from this folder:

```bash
./install-pengvin.sh
```

The installer:

1. Finds a PengVIn source tree for the mod interface: `../PengVIn` beside this folder, else the one
   PengVIn installed (`~/.local/share/PengVIn/current/source`). Set `PENGVIN_SRC` to choose.
2. Builds the mod (`pengvin/`) with cargo.
3. Finds the game (`game =` in `~/.config/PengVIn/config.toml`, or `GAME=/path`) and only reads it.
4. Stops if the mods folder's drive has less than about 21 GB free, then checks the 48,569 voice
   files against your game (`vicerpf mod check`).
5. Rebuilds the two archives with `vicerpf mod pack` into the mod's data folder, stops if any voice
   file was left out, and checks each archive with `vicerpf verify`. This takes a few minutes.
6. Installs the mod as `<mods>/mandy-voice/` and switches it on.

Then start the game from PengVIn as usual. Options:

```bash
./install-pengvin.sh --no-enable   # install, but switch it on yourself (Launcher, Mods)
./install-pengvin.sh --repack      # rebuild the archives even if they look current
```

Running it again (after an update, say) is safe: it only rebuilds the archives when the voice files
or the game changed.

The log is `<mods>/.pengvin/data/mandy-voice/mandy-voice.log`. A good start looks like:

```
mandy-voice 2.1.0 (PengVIn build) loaded
game at 0x140000000 (1.0.2.1)
archive signature switch off at game+0x8ec200 (staged)
rpf block lookup assertion off at game+0x29defa6 (staged)
rpf boot check assertion off at game+0x1ce6e0f (staged)
overlay: pack/story000/story000.rpf (20245615296 bytes)
overlay: pack/story000_restofworld/story000_restofworld.rpf (198375120 bytes)
2 rebuilt archive(s) shown in place of the game's
```

### Where the ~20 GB goes

The rebuilt archives are not in the mod's own folder (`<mods>/mandy-voice/`, which holds only
`mod.toml`, the library and a README) but in its data folder, which is hidden because it starts with
a dot:

```
<mods>/.pengvin/data/mandy-voice/rpf/pack/story000/story000.rpf                          ~20.2 GB
<mods>/.pengvin/data/mandy-voice/rpf/pack/story000_restofworld/story000_restofworld.rpf  ~198 MB
```

`<mods>` is PengVIn's mods folder: `[title] mods` in `~/.config/PengVIn/config.toml`, else
`~/.local/share/PengVIn/mods`. They are kept there so reinstalling or updating the mod does not
throw them away. Switching the mod off in the Launcher keeps them on disk, and PengVIn never deletes
a mod's data folder: to free the space, [uninstall](#uninstall), or delete that `rpf/` folder
yourself. They must be real files on that drive; PengVIn does not accept symlinks there.

If that drive is too small, move the whole mods folder to a bigger drive and point PengVIn at it:

```toml
# ~/.config/PengVIn/config.toml
[title]
mods = "/path/to/a/bigger/drive/PengVIn/mods"
```

## Uninstall

```bash
./install-pengvin.sh --uninstall
```

It removes `<mods>/mandy-voice/`, the rebuilt archives, and the mod's line in PengVIn's list of
switched-on mods. Its log stays in `<mods>/.pengvin/data/mandy-voice/`. Nothing else is touched,
and the game folder never was.

## Saves and Mandy Love

The voice mod alone never affects saves. **Mandy Love (the model swap) does:** removing it can break
a save made while it was on (Lucia's body becomes invisible). Before you remove Mandy Love, in game:

1. Switch Mandy Love **off** in its in-game menu.
2. Save the game.
3. Load that save once.
4. Play once as Lucia and once as Jason, then save and exit.

Keeping a copy of your saves before any modding is a good habit either way.

## What is in this repository

```
install-pengvin.sh   builds, installs and uninstalls the PengVIn mod
pengvin/             the PengVIn mod (Rust): overlays the archives, turns off the checks
audio/               48,569 voice files (.opus) in vicerpf's mod-tree layout
                     (pack/story000/ 48,565 + pack/story000_restofworld/ 4)
tools/vicerpf/       vicerpf.exe (MIT): checks and rebuilds the archives on your machine
voice/models/mandy6/ the voice model (via Git LFS); only to convert audio yourself
checksums.sha256     SHA-256 of every voice file and binary
source/              the original Windows loader's source, conversion scripts and research notes
mod/                 the original Windows loader and Mandy Love builds (not used on Linux)
```

The installer reads `checksums.sha256` to tell whether the voice files changed. To check the files
yourself:

```bash
sha256sum --quiet -c checksums.sha256
```

(The two model files only match after `git lfs pull`; without Git LFS they are small pointer
files, which the game never needs.)

### About the voice

The conversion was made with the **mandy6** voice model, and covers about 35,700 voice streams of
the story pack: everyday speech, phone calls, mission and scripted lines. The archives differ from
the game's only in replaced voice streams: nothing is added or removed.

The model files in `voice/models/mandy6/` are for people who want to convert audio themselves:

- `mandy6_final.pth`: the checkpoint (Applio/RVC, epoch 25 / step 1800). Recommended settings:
  pitch 0, rmvpe, protect 0.5, index rate 0.85.
- `mandy6.index`: the FAISS index (169.5 MB, tracked with Git LFS).
- `model_info.json`: how it was trained.

See `source/docs/mandy6-eval.md` for the model's evaluation.

## Credits and licences

- **mandy-total-replace** (voice files, conversion, research, the Windows loader): by **JoJohanse**,
  https://github.com/JoJohanse/mandy-total-replace. This repository is a Linux port of it.
- **Mandy Love** (model swap): https://github.com/Cosatal/Mandy-love by **Cosatal**,
  GPL-3.0-or-later. It is built on **Sweet-Victory's Protagonist Swap Mod** and uses callhook code
  derived from **Darner / TrustNo1**. Its character/clothing tables also credit **KLVS and Z-ROX**
  and the **Modmee Character Editor** (see `source/docs/NOTICE-Z-ROX.md`). The compiled
  `mod/mandy-love.asi` is included with attribution under its own licence.
- **The Windows loader (`source/loader/`) and its hook code adapted from Mandy Love / Darner**:
  GPL-3.0-or-later (see `source/loader/LICENSE` and `source/loader/LICENSES.md`).
- **The PengVIn mod (`pengvin/`)**: GPL-3.0-or-later. It is built against PengVIn's mod interface
  (`pengvin-mod`).
- **The original project's own scripts, docs and other files**: MITNC-1.0, see
  `LICENSE`. Its notice and Section 2 apply to every copy and derivative.
- **vicerpf** (RPF9/AWC toolkit): https://github.com/0x000NULL/vicerpf, MIT, see
  `tools/vicerpf/LICENSE` and `THIRD_PARTY_NOTICES.md`.
- **Applio / RVC**: https://github.com/IAHispano/Applio, used to make the converted audio.

The voice conversion is derived from in-game dialogue; no new voice recordings were made. This is a
fan modification and is not affiliated with Rockstar Games or Take-Two Interactive.

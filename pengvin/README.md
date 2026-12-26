# Mandy Voice (PengVIn)

Mandy's voice in place of Lucia's, for GTA VI Xbox 1.0.2.1 on PengVIn (Linux).

- The rebuilt story archives are in this mod's data folder,
  `<mods>/.pengvin/data/mandy-voice/rpf/`. PengVIn shows them to the game in place of
  `pack/story000/story000.rpf` and `pack/story000_restofworld/story000_restofworld.rpf`.
  Nothing in the game folder is written, linked or renamed.
- The game's archive signature check and two "corrupted .rpf" assertions are turned off in
  memory, as the Windows loader does.
- Log: `<mods>/.pengvin/data/mandy-voice/mandy-voice.log`.

Install, update and remove it with `install-pengvin.sh` in the mod's repository
(`--uninstall` removes it and the rebuilt archives). Switch it off in the Launcher's Mods tab to
hear Lucia again.

Known limit, as on Windows: cutscene dialogue stays Lucia.

# Yu Narukami over Lucina, own slots (c08–c11), smashline 2

Yu Narukami's moveset from **The WuBor Patch** (by WuBoy and Bor), pulled out on its own,
using the 4 colours, voice and sword SFX from the GameBanana Yu Narukami skin:

* Yu is on **added Lucina slots c08, c09, c10 and c11** (the skin's c01, c03, c05 and c07
  colours). Lucina c00–c07 stay completely vanilla.
* Doesn't need WuBor installed. **Remove The WuBor Patch** if you have it, since it also
  turns every Lucina into Yu and the two mods clash.
* Built against the **current smashline 2** (HDR-Development/smashline, Nov 2026). It uses the
  costume-scoped APIs, so Yu's scripts, status code and vtable hooks only run on his slot.

## Folders in this package

| Folder | What it is |
|---|---|
| `Yu Narukami (Lucina c08-c11)/` | The ARCropolis mod: models, animations, effects, voice, SFX, UI, names, `config.json`. Put it in `ultimate/mods/`. |
| `Yu Narukami - one-slot victory theme (needs victory plugin)/` | Optional. Yu's victory theme on c08–c11 only. It only works with a one-slot victory plugin that reads `victory.toml`, which isn't included. |
| `yu-narukami-plugin-src/` | Source for `plugin.nro` (the moveset code). |

Voice and sword SFX are one-slotted: c08–c11 get Yu's voice, and Lucina's other slots keep hers.
The skin's announcer call isn't included. It replaces the whole announcer sound bank and
`soundlabelinfo.sli`, which would conflict with your other movesets' announcers.

## 1. Get the plugin

A prebuilt `plugin.nro` is on this repo's `build` branch
(https://github.com/dankomusto/yu-narukami-smashline/raw/build/plugin.nro). GitHub Actions rebuilds
it on every push to `main`. To build it yourself instead:


You need [Rust](https://rustup.rs) and [git](https://git-scm.com). On Windows, open
*Command Prompt* in `yu-narukami-plugin-src` and run:

```
cargo install cargo-skyline
cargo skyline update-std
cargo skyline build --release
```

The first build downloads the dependencies and the Switch toolchain, so it takes a while.
The output is `target\aarch64-skyline-switch\release\libyu_narukami.nro`.

Or just run `build.bat`. It builds and copies the result to
`..\Yu Narukami (Lucina c08-c11)\plugin.nro`.

## 2. Install

1. Copy the `.nro` into the mod folder and name it **`plugin.nro`**. ARCropolis loads a plugin
   from a mod folder, the same way WuBor ships its plugin.
2. Copy `Yu Narukami (Lucina c08-c11)` to your mods folder (for Eden:
   `%APPDATA%\eden\sdmc\ultimate\mods\`).
3. Make sure you're on the **latest smashline 2 plugin** (`libsmashline_plugin.nro`, Oct/Nov
   2026 or newer). An older one crashes at boot with
   `Could not find 'smashline_replace_fighter_vtable_costume'`.
4. Optional: copy the victory theme folder to `mods` too, if you have the victory plugin.

## 3. One manual file: the small CSS portrait

Neither source mod replaced `chara_0` (the small portrait), so it isn't in the package. Export
`ui/replace/chara/chara_0/chara_0_lucina_00.bntx` with ArcExplorer, make four copies named
`chara_0_lucina_08.bntx` to `chara_0_lucina_11.bntx`, and put them in
`Yu Narukami (Lucina c08-c11)/ui/replace/chara/chara_0/`. Without them those portraits show
up blank. Nothing else is affected.

## What was ported, and what changed

Ported as-is from `fighters/lucina` in WuBor: every ACMD script, status script, cancel table,
the SP meter / EX moves / One More! / Awakening logic, and the command-input specials.

WuBor runs Yu on top of its own global engine. That engine changes every character, so only
the parts Yu needs were carried over, and they're scoped to his slot:

* **VarModule** (`vendor/custom-var`) plus its lifecycle hooks and per-status reset. Yu's
  meter, EX flags, etc. live there.
* **Custom cancels** (`vendor/custom-cancel`). WuBor runs these from rewritten common status
  scripts for everyone. Here they run from Yu's own per-frame callback, only on his slot,
  only for the moves he registers cancels for.
* **Hit-frame tracking** for the 20-frame cancel window, and the **aerial-string** rule
  (each aerial once per chain).
* **motion_list patch** (loop/move flags, intangibility frames, script remaps). WuBor's
  patcher edits every Lucina costume. This plugin patches only Yu's slots at runtime.
* **vl.prc params** (`param_special_n/hi/lw` values). These are returned for Yu's slots only, by
  hooking `WorkModule::get_param_float`.

Left out, since they're WuBor-wide systems and not part of Yu's moveset: the guard-cancel
attack, WuBor's directional-airdodge timing, and every other global engine change.

Known differences from playing Yu inside WuBor:

* `hit_data` / `cliff_hang_data` from WuBor's `vl.prcxml` (hurtbox part tags, ledge-grab box)
  are read by engine code and can't be set per slot. Yu uses Lucina's values for those.
* Special-move names in the move list are shared by all Lucina slots, so they keep Lucina's
  names. Yu's name, title and portraits are per-slot and are included.
* Effects use ARCropolis one-slot effects (`ef_lucina_c08.eff`, `trail_c08/`, etc.). If your
  ARCropolis build doesn't one-slot Lucina's effects, Yu's slash trails look like Lucina's.
  That's cosmetic only.
* WuBor's own common-script changes (dash, shield, jump squat, etc.) aren't here, so Yu
  moves on vanilla Ultimate's engine. The moves themselves are unchanged.

## Rebuilding the mod folder / more slots

The slot list is in `src/slots.rs` (`YU_SLOTS`). The mod folder is generated by
`tools/make_slot.py`; this package was made with:

```
python tools/make_slot.py --wubor <ultimate/mods/wubor> --skin "<skin mod>/Yu Narukami" ^
  --dir-info dir_info_with_files_trimmed.json ^
  --slot c08=c01 --slot c09=c03 --slot c10=c05 --slot c11=c07 "Yu Narukami (Lucina c08-c11)"
```

`dir_info_with_files_trimmed.json` comes from https://github.com/CSharpM7/reslotter. Without
`--skin` it uses WuBor's 8 colours instead (`--slot c12=c02`, etc.). Rebuild the plugin
after changing `YU_SLOTS`.

## Building on GitHub instead of your PC

`.github/workflows/build.yml` builds the plugin in GitHub Actions with the same prebuilt
skyline toolchain image WuBor and smashline use. Push this folder to a GitHub repo, and the
compiled `.nro` shows up as the `yu_narukami_plugin` artifact on the Actions run.

## License

The WuBor Patch is GNU AGPL v3, so this port is too (see `LICENSE`). If you share it, include
the source. The model, colours, voice and SFX come from the GameBanana Yu Narukami skin;
credit its authors if you share this. WuBoy also asks that you let him know if you use parts of the project (WuBoy#0238
on Discord).

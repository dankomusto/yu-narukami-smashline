#!/usr/bin/env python3
"""
Builds the ARCropolis mod folder for Yu Narukami on added Lucina slots (c08 and up).

Inputs
  --wubor  The WuBor Patch mod folder (ultimate/mods/wubor). Source of Yu's animations
           and effects, and of the model/UI when no --skin is given.
  --skin   Optional: a Yu skin mod folder that one-slots Yu on Lucina's vanilla slots
           (e.g. the "Yu Narukami" folder from the GameBanana skin). When given, model,
           portraits, voice and sword SFX come from it.
  --dir-info  reslotter's dir_info_with_files_trimmed.json (vanilla file listing,
              https://github.com/CSharpM7/reslotter).
  --slot NEW=SRC  one per slot, e.g. --slot c08=c01 --slot c09=c03

Outputs (in <out>)
  fighter/lucina/model/body/cXX/, fighter/lucina/motion/body/cXX/
  effect/fighter/lucina/ef_lucina_cXX.eff, trail_cXX/       (one-slotted effects)
  sound/bank/fighter(_voice)/{se,vc}_lucina_cXX.nus3audio   (one-slotted voice/SFX)
  ui/replace/chara/chara_N/chara_N_lucina_XX.bntx
  ui/message/msg_name.xmsbt, ui/param/database/ui_chara_db.prcxml
  config.json  (added-slot dir infos + sharing, following BluJay/Coolsonickirby's reslotter)
"""
import argparse
import json
import os
import re
import shutil

FIGHTER = "lucina"
LUCINA_UI_CHARA_DB_INDEX = 24  # db_root index of ui_chara_lucina
UI_PER_SLOT = ["chara_0", "chara_1", "chara_2", "chara_3", "chara_4", "chara_6"]

NAMES = {
    "nam_chr0_{n}_lucina": "Yu Narukami",
    "nam_chr1_{n}_lucina": "Yu Narukami",
    "nam_chr2_{n}_lucina": "YU NARUKAMI",
    "nam_chr3_{n}_lucina": "YU NARUKAMI",
    "nam_stage_name_{n}_lucina": "The Sister-Complex\nKingpin of Steel",
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--wubor", required=True)
    ap.add_argument("--skin")
    ap.add_argument("--dir-info", required=True)
    ap.add_argument("--slot", action="append", required=True, help="NEW=SRC, e.g. c08=c01")
    ap.add_argument("out")
    a = ap.parse_args()

    slots = []
    for spec in a.slot:
        new, src = spec.split("=")
        if int(new[1:]) < 8:
            raise SystemExit("only added slots (c08 and up) are supported")
        slots.append((new, src))

    out = a.out
    os.makedirs(out, exist_ok=True)
    written = set()  # arc-relative paths written into the mod
    missing_ui = []

    def put(src_abs, rel_dst):
        dst = os.path.join(out, rel_dst)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        shutil.copyfile(src_abs, dst)
        written.add(rel_dst)

    skin = a.skin
    art = skin or a.wubor  # where model + UI come from

    for slot, src in slots:
        n, sn = slot[1:], src[1:]
        # model
        mdir = os.path.join(art, f"fighter/{FIGHTER}/model/body/{src}")
        for f in sorted(os.listdir(mdir)):
            put(os.path.join(mdir, f), f"fighter/{FIGHTER}/model/body/{slot}/{f}")
        # animations (WuBor ships them once, in c00)
        adir = os.path.join(a.wubor, f"fighter/{FIGHTER}/motion/body/c00")
        for f in sorted(os.listdir(adir)):
            if f.endswith(".nuanmb"):
                put(os.path.join(adir, f), f"fighter/{FIGHTER}/motion/body/{slot}/{f}")
        # effects
        edir = os.path.join(a.wubor, f"effect/{'fighter'}/{FIGHTER}")
        eff = os.path.join(edir, f"ef_{FIGHTER}.eff")
        if os.path.exists(eff):
            put(eff, f"effect/fighter/{FIGHTER}/ef_{FIGHTER}_{slot}.eff")
        tdir = os.path.join(edir, "trail")
        if os.path.isdir(tdir):
            for f in sorted(os.listdir(tdir)):
                put(os.path.join(tdir, f), f"effect/fighter/{FIGHTER}/trail_{slot}/{f}")
        # voice / sword SFX (only per-slot nus3audio files can be one-slotted)
        if skin:
            for kind, name in (("fighter_voice", "vc"), ("fighter", "se")):
                p = os.path.join(skin, f"sound/bank/{kind}/{name}_{FIGHTER}_{src}.nus3audio")
                if os.path.exists(p):
                    put(p, f"sound/bank/{kind}/{name}_{FIGHTER}_{slot}.nus3audio")
        # UI
        for c in UI_PER_SLOT:
            p = os.path.join(art, f"ui/replace/chara/{c}/{c}_{FIGHTER}_{sn}.bntx")
            if os.path.exists(p):
                put(p, f"ui/replace/chara/{c}/{c}_{FIGHTER}_{n}.bntx")
            else:
                missing_ui.append(f"{c}_{FIGHTER}_{n}.bntx")

    # names
    entries = []
    for slot, _ in slots:
        for label, text in NAMES.items():
            text = text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
            entries.append(f'\t<entry label="{label.format(n=slot[1:])}">\r\n\t\t<text>{text}</text>\r\n\t</entry>')
    xmsbt = '<?xml version="1.0" encoding="utf-16"?>\r\n<xmsbt>\r\n' + "\r\n".join(entries) + "\r\n</xmsbt>\r\n"
    p = os.path.join(out, "ui/message/msg_name.xmsbt")
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w", encoding="utf-16", newline="") as fh:
        fh.write(xmsbt)

    # ui_chara_db colour count
    color_num = max(int(s[1:]) for s, _ in slots) + 1
    db = ['<?xml version="1.0" encoding="utf-8"?>', "<struct>", '  <list hash="db_root">']
    for i in range(LUCINA_UI_CHARA_DB_INDEX):
        db.append(f'    <hash40 index="{i}">dummy</hash40>')
    db += ["    <!-- Lucina -->", f'    <struct index="{LUCINA_UI_CHARA_DB_INDEX}">',
           f'      <byte hash="color_num">{color_num}</byte>', "    </struct>", "  </list>", "</struct>", ""]
    p = os.path.join(out, "ui/param/database/ui_chara_db.prcxml")
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(db))

    # config.json
    info = json.load(open(a.dir_info))
    file_array = info["file_array"]
    fighter_dir = info["dirs"]["directories"]["fighter"]["directories"][FIGHTER]
    cfg = {"new-dir-infos": [], "new-dir-infos-base": {}, "share-to-vanilla": {},
           "share-to-added": {}, "new-dir-files": {}}
    base_path = f"fighter/{FIGHTER}"

    for slot, _ in slots:
        share_slot = "c00"  # vanilla data for everything Yu doesn't replace

        def add_files(dir_info, files):
            lst = cfg["new-dir-files"].setdefault(dir_info, [])
            for idx in files:
                path = file_array[idx]
                if path.startswith("0x"):
                    continue
                new = re.sub(r"c0[0-9]", slot, path, count=1)
                if new not in lst:
                    lst.append(new)

        def add_shared(files):
            for idx in files:
                path = file_array[idx]
                if path.startswith("0x"):
                    continue
                new = re.sub(r"c0[0-9]", slot, path, count=1)
                if new in written:
                    continue
                key = "share-to-added" if ("motion/" in path or "camera/" in path or "sound/bank/fighter" in path) else "share-to-vanilla"
                lst = cfg[key].setdefault(path, [])
                if new not in lst:
                    lst.append(new)

        share_dir = fighter_dir["directories"][share_slot]
        new_path = f"{base_path}/{slot}"
        cfg["new-dir-infos"].append(new_path)
        add_files(new_path, share_dir["files"])
        add_shared(share_dir["files"])
        for child in share_dir["directories"]:
            cfg["new-dir-infos-base"][f"{new_path}/{child}"] = f"{base_path}/{share_slot}/{child}"
        for name, sub in fighter_dir["directories"].items():
            if share_slot not in sub.get("directories", {}):
                continue
            s_dir = sub["directories"][share_slot]
            new_sub = f"{base_path}/{name}/{slot}"
            if new_sub not in cfg["new-dir-infos"]:
                cfg["new-dir-infos"].append(new_sub)
            add_files(new_sub, s_dir["files"])
            add_shared(s_dir["files"])
            for child in s_dir["directories"]:
                cfg["new-dir-infos-base"][f"{new_sub}/{child}"] = f"{base_path}/{name}/{share_slot}/{child}"
        # this slot's own files not in the vanilla listing (one-slot effects etc.)
        lst = cfg["new-dir-files"][new_path]
        for f in sorted(written):
            if f.startswith("ui/"):
                continue
            if re.search(rf"(/|_){slot}(/|\.|$)", f) and f not in lst:
                lst.append(f)

    for k in ("share-to-vanilla", "share-to-added"):
        if not cfg[k]:
            del cfg[k]
    with open(os.path.join(out, "config.json"), "w", newline="\n") as fh:
        json.dump(cfg, fh, indent=4)
        fh.write("\n")

    print(f"wrote {len(written)} files + config.json to {out}")
    if missing_ui:
        print("UI images not found in the source (export from vanilla with ArcExplorer): " + ", ".join(sorted(set(missing_ui))))


if __name__ == "__main__":
    main()

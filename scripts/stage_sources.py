#!/usr/bin/env python3
"""Stage modular Will / MzMod / JCY reference assets into KQMod/sources/."""

import json
import os
import shutil
import sys
from pathlib import Path


def copy_file(src: Path, dst: Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(src, dst)


def copy_tree(src: Path, dst: Path, filter_fn=None) -> int:
    count = 0
    if not src.exists():
        return 0
    for root, _, files in os.walk(src):
        for fname in files:
            sp = Path(root) / fname
            rel = sp.relative_to(src).as_posix()
            if filter_fn and not filter_fn(rel, sp):
                continue
            copy_file(sp, dst / rel)
            count += 1
    return count


def main() -> None:
    kq_root = Path(__file__).resolve().parent.parent
    mods_root = Path(os.environ.get("D2R_MODS_ROOT", kq_root.parent))
    w_mpq = mods_root / "Will" / "Will.mpq"
    m_mpq = mods_root / "MzMod" / "MzMod.mpq"
    j_mpq = mods_root / "jcy" / "jcy.mpq"

    for label, p in [("Will", w_mpq), ("MzMod", m_mpq), ("jcy", j_mpq)]:
        if not p.exists():
            print(f"ERROR: Missing sibling reference mod {label}: {p}", file=sys.stderr)
            sys.exit(1)

    src_root = kq_root / "sources"
    src_root.mkdir(parents=True, exist_ok=True)

    # 1. String baselines & metadata
    copy_tree(j_mpq / "config/original/local", src_root / "strings/vanilla")
    copy_tree(w_mpq / "Data/Local/Lng/Strings", src_root / "strings/will")
    copy_tree(m_mpq / "data/local/lng/strings", src_root / "strings/mzmod")
    for fn in ["npcs.json", "monsters.json", "item-runes.json", "item-names.json", "ui.json"]:
        copy_file(j_mpq / "data/local/lng/strings" / fn, src_root / "strings/jcy" / fn)

    # Enrich JCY npcs.json with dual-language zhCN entries from config/ext/npcs.json
    ext_npcs = j_mpq / "config/ext/npcs.json"
    cur_npcs = src_root / "strings/jcy/npcs.json"
    if ext_npcs.exists():
        ext_data = json.loads(ext_npcs.read_text(encoding="utf-8-sig"))
        cur_arr = json.loads(cur_npcs.read_text(encoding="utf-8-sig"))
        if isinstance(ext_data, dict):
            for item in cur_arr:
                k = item.get("Key")
                if k in ext_data and isinstance(ext_data[k], dict):
                    if ext_data[k].get("zhCN"):
                        item["zhCN"] = ext_data[k]["zhCN"]
                    if ext_data[k].get("zhTW"):
                        item["zhTW"] = ext_data[k]["zhTW"]
            cur_npcs.write_text(json.dumps(cur_arr, ensure_ascii=False, indent=2), encoding="utf-8")

    for fn in ["item-names.data.json", "item-runes.data.json", "item-modifiers.data.json"]:
        copy_file(j_mpq / "config/data" / fn, src_root / "strings/jcy_meta" / fn)

    # 2. Will assets
    copy_tree(
        w_mpq / "Data/HD/Global/UI",
        src_root / "will/uncensored_icons/data/hd/global/ui",
        filter_fn=lambda rel, _: not rel.lower().startswith(("items/misc/rune/", "panel/horadric_cube/")),
    )
    copy_tree(w_mpq / "Data/HD/Global/UI/Items/Misc/Rune", src_root / "will/rune_icons/data/hd/global/ui/items/misc/rune")
    copy_tree(w_mpq / "Data/HD/Character/Player", src_root / "will/player_lights/data/hd/character/player")

    obj_groups = {
        "chests": ["Chests"],
        "racks": ["Armor_Weapons"],
        "caskets_corpses": ["Caskets", "Characters"],
        "destructibles_misc": [
            "Destructibles",
            "Env_Manmade",
            "Env_Organic",
            "Env_Pillars",
            "Env_Skeletons",
            "Env_Stone",
            "Env_Wood",
        ],
    }
    for grp, folders in obj_groups.items():
        for fld in folders:
            copy_tree(
                w_mpq / "Data/HD/Objects" / fld,
                src_root / f"will/objects_{grp}/data/hd/objects/{fld.lower()}",
                filter_fn=lambda rel, _: Path(rel).name.lower() not in ("arcane_tome.json", "tower_tome.json"),
            )

    copy_file(w_mpq / "Data/HD/Objects/Env_Pillars/Arcane_tome.json", src_root / "will/arcane_tome/data/hd/objects/env_pillars/arcane_tome.json")
    copy_file(w_mpq / "Data/HD/Objects/Env_Pillars/tower_tome.json", src_root / "will/tower_tome/data/hd/objects/env_pillars/tower_tome.json")
    copy_tree(w_mpq / "Data/HD/RoomTiles", src_root / "will/roomtiles/data/hd/roomtiles")
    copy_tree(w_mpq / "Data/HD/Objects/Waypoint_Portals", src_root / "will/waypoints/data/hd/objects/waypoint_portals")
    copy_tree(w_mpq / "Data/HD/Items/Misc/Shard", src_root / "will/shards/data/hd/items/misc/shard")
    copy_tree(w_mpq / "Data/Global/UI/Layouts", src_root / "will/layouts")
    copy_tree(w_mpq / "Data/HD/Global/UI/Panel/Horadric_Cube", src_root / "will/cube_sprite/data/hd/global/ui/panel/horadric_cube")

    # 3. MzMod assets
    copy_tree(m_mpq / "data/hd/env/preset/expansion/wildtemple", src_root / "mzmod/nihlathak/data/hd/env/preset/expansion/wildtemple")
    copy_tree(
        m_mpq / "data/hd/roomtiles",
        src_root / "mzmod/tomb_symbols/data/hd/roomtiles",
        filter_fn=lambda rel, _: rel.lower().startswith("act_2_desert_to_tomb_tal_"),
    )
    copy_tree(
        m_mpq / "data/hd/roomtiles",
        src_root / "mzmod/roomtiles/data/hd/roomtiles",
        filter_fn=lambda rel, _: not rel.lower().startswith("act_2_desert_to_tomb_tal_"),
    )
    copy_tree(m_mpq / "data/hd/objects/waypoint_portals", src_root / "mzmod/waypoints/data/hd/objects/waypoint_portals")
    copy_file(m_mpq / "data/hd/objects/env_pillars/arcane_tome.json", src_root / "mzmod/arcane_tome/data/hd/objects/env_pillars/arcane_tome.json")
    for fn in ["lam_esens_tome.json", "tower_tome.json"]:
        copy_file(m_mpq / "data/hd/objects/env_pillars" / fn, src_root / "mzmod/quest_books/data/hd/objects/env_pillars" / fn)
    copy_tree(m_mpq / "data/hd/vfx", src_root / "mzmod/quest_books/data/hd/vfx")

    copy_file(m_mpq / "data/hd/items/items.json", src_root / "mzmod/items_meta/items.json")
    copy_file(m_mpq / "data/hd/items/uniques.json", src_root / "mzmod/items_meta/uniques.json")
    copy_tree(m_mpq / "data/hd/items/misc", src_root / "mzmod/item_beams/data/hd/items/misc")
    for sub in ["body_part", "gem", "quest", "torch"]:
        copy_tree(m_mpq / "data/hd/global/ui/items/misc" / sub, src_root / "mzmod/item_sprites/data/hd/global/ui/items/misc" / sub)

    copy_file(m_mpq / "data/hd/missiles/missiles.json", src_root / "mzmod/missiles/missiles.json")
    copy_file(m_mpq / "data/hd/overlays/sorceress/thunderstormcast.json", src_root / "mzmod/sorc_thunderstorm/data/hd/overlays/sorceress/thunderstormcast.json")
    copy_tree(m_mpq / "data/global/ui/layouts", src_root / "mzmod/layouts")
    copy_tree(m_mpq / "data/hd/global/ui/panel/hud_02", src_root / "mzmod/hud_sprites/data/hd/global/ui/panel/hud_02")
    copy_tree(m_mpq / "data/hd/ui/fonts", src_root / "mzmod/font/data/hd/ui/fonts")

    # 4. JCY non-txt assets
    for sub in ["data/global/video", "data/hd/global/video", "data/hd/local/video", "data/local/video"]:
        copy_tree(j_mpq / sub, src_root / "jcy/skip_videos" / sub)

    copy_tree(j_mpq / "data/hd/env/vis", src_root / "jcy/env_vis/data/hd/env/vis")
    copy_file(j_mpq / "data/hd/global/textures/vignette/vignette.texture", src_root / "jcy/remove_vignette/data/hd/global/textures/vignette/vignette.texture")
    copy_tree(j_mpq / "data/hd/env/model/act4", src_root / "jcy/act4_no_lava/data/hd/env/model/act4")

    for act in ["act1", "act2", "act3", "act4", "expansion"]:
        copy_tree(j_mpq / "data/hd/env/preset" / act, src_root / f"jcy/preset_{act}/data/hd/env/preset/{act}")
    copy_tree(j_mpq / "data/hd/env/porory", src_root / "jcy/porory/data/hd/env/porory")

    for fp in sorted((j_mpq / "data/hd/roomtiles").glob("*.json")):
        txt = fp.read_text(encoding="utf-8-sig", errors="replace").lower()
        if any(k in txt for k in ("jcy_entity_pointer", "porory", "horadric_light", "vfx2")):
            copy_file(fp, src_root / "jcy/roomtiles_extra/data/hd/roomtiles" / fp.name)

    for fp in sorted((j_mpq / "data/hd/character/enemy").glob("*.json")):
        txt = fp.read_text(encoding="utf-8-sig", errors="replace")
        if "entity_monster_dangerous" in txt:
            copy_file(fp, src_root / "jcy/enemy_danger/data/hd/character/enemy" / fp.name)
        if "entity_monster_light" in txt:
            copy_file(fp, src_root / "jcy/enemy_light/data/hd/character/enemy" / fp.name)

    copy_tree(j_mpq / "data/hd/character/npc", src_root / "jcy/cain_aura/data/hd/character/npc")
    for fn in ["mephisto_key.json", "mephisto_key1.json", "mephisto_key2.json", "mephisto_key3.json"]:
        copy_file(j_mpq / "data/hd/items/misc/key" / fn, src_root / "jcy/uber_keys/data/hd/items/misc/key" / fn)
    copy_tree(j_mpq / "data/hd/global/ui/items/misc/key", src_root / "jcy/uber_keys/data/hd/global/ui/items/misc/key")
    copy_file(j_mpq / "data/hd/items/misc/rune/ber_rune.json", src_root / "jcy/thunder_beam_ref/ber_rune.json")
    copy_tree(j_mpq / "data/hd/items/misc/shard", src_root / "jcy/shards_thunder/data/hd/items/misc/shard")

    copy_tree(j_mpq / "data/hd/missiles", src_root / "jcy/missiles/data/hd/missiles")
    for fn in ["glaive.json", "javelin.json", "maiden_javelin_missile.json", "short_spear_missile.json", "throwing_spear_missile.json"]:
        mp = src_root / "jcy/missiles/data/hd/missiles" / fn
        if mp.exists():
            raw = mp.read_bytes()
            try:
                raw.decode("utf-8-sig")
            except UnicodeDecodeError:
                mp.write_text(raw.decode("gb18030"), encoding="utf-8")

    copy_tree(
        j_mpq / "data/hd/overlays",
        src_root / "jcy/overlays_native/data/hd/overlays",
        filter_fn=lambda rel, _: Path(rel).name.lower()
        not in ("herald.json", "hex_bane.json", "hex_purge.json", "hex_siphon.json", "fire_hit.json.tmp"),
    )
    copy_tree(j_mpq / "data/hd/vfx", src_root / "jcy/vfx/data/hd/vfx")
    copy_tree(j_mpq / "data/hd/vfx2", src_root / "jcy/vfx/data/hd/vfx2")
    copy_tree(j_mpq / "data/global/ui/layouts", src_root / "jcy/layouts")
    for fn in ["hudmonsterhealthhd.json.1", "hudmonsterhealthhd.json.2", "hudmonsterhealthhd.json.3"]:
        copy_file(j_mpq / "config/select" / fn, src_root / "jcy/select" / fn)
    copy_tree(j_mpq / "data/hd/global/ui/jcy", src_root / "jcy/ui_sprites/data/hd/global/ui/jcy")
    copy_tree(j_mpq / "data/hd/global/ui/panel", src_root / "jcy/ui_sprites/data/hd/global/ui/panel")

    print(f"Successfully staged KQMod sources at: {src_root}")


if __name__ == "__main__":
    main()

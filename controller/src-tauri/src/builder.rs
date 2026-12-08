use crate::buff_textures::generate_missing_buff_textures;
use crate::config::{
    ApplyReport, AssassinEyeCareMode, BeamStyle, EntrancesMode, KqModSettings, MiniCubeMode,
    MonsterHealthBarMode, PersistedConfig, WaypointsMode,
};
use crate::strings::synthesize_all_strings;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

const RUNE_FILE_NAMES: [&str; 33] = [
    "el_rune.json",
    "eld_rune.json",
    "tir_rune.json",
    "nef_rune.json",
    "eth_rune.json",
    "ith_rune.json",
    "tal_rune.json",
    "ral_rune.json",
    "ort_rune.json",
    "thul_rune.json",
    "amn_rune.json",
    "sol_rune.json",
    "shael_rune.json",
    "dol_rune.json",
    "hel_rune.json",
    "io_rune.json",
    "lum_rune.json",
    "ko_rune.json",
    "fal_rune.json",
    "lem_rune.json",
    "pul_rune.json",
    "um_rune.json",
    "mal_rune.json",
    "ist_rune.json",
    "gul_rune.json",
    "vex_rune.json",
    "ohm_rune.json",
    "lo_rune.json",
    "sur_rune.json",
    "ber_rune.json",
    "jah_rune.json",
    "cham_rune.json",
    "zod_rune.json",
];

/// Strip // line comments, /* */ block comments, BOM, and trailing commas for JSONC parsing
pub fn parse_jsonc(raw: &str) -> Result<Value, String> {
    let text = raw.trim_start_matches('\u{feff}');
    let mut no_comments = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut in_str = false;
    let mut escaped = false;

    while i < chars.len() {
        let c = chars[i];
        if in_str {
            no_comments.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            i += 1;
            continue;
        }

        if c == '"' {
            in_str = true;
            no_comments.push(c);
            i += 1;
        } else if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i += 2;
        } else {
            no_comments.push(c);
            i += 1;
        }
    }

    // Remove trailing commas before } or ] outside strings
    let mut clean = String::with_capacity(no_comments.len());
    let nc: Vec<char> = no_comments.chars().collect();
    let mut j = 0;
    in_str = false;
    escaped = false;
    while j < nc.len() {
        let c = nc[j];
        if in_str {
            clean.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            j += 1;
            continue;
        }
        if c == '"' {
            in_str = true;
            clean.push(c);
            j += 1;
        } else if c == ',' {
            let mut k = j + 1;
            while k < nc.len() && nc[k].is_whitespace() {
                k += 1;
            }
            if k < nc.len() && (nc[k] == '}' || nc[k] == ']') {
                j += 1;
            } else {
                clean.push(c);
                j += 1;
            }
        } else {
            clean.push(c);
            j += 1;
        }
    }

    serde_json::from_str(&clean).map_err(|e| format!("JSONC 解析失败: {}", e))
}

fn read_jsonc_file(path: &Path) -> Result<Value, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("读取 {} 失败: {}", path.display(), e))?;
    parse_jsonc(&raw).map_err(|e| format!("{}: {}", path.display(), e))
}

fn to_pretty_bytes(v: &Value) -> Result<Vec<u8>, String> {
    serde_json::to_vec_pretty(v).map_err(|e| format!("序列化 JSON 失败: {}", e))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn stage_dir_into(
    base_dir: &Path,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    if !base_dir.exists() {
        return Ok(());
    }
    stage_dir_recursive(base_dir, base_dir, out)
}

fn stage_dir_recursive(
    root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    let entries = fs::read_dir(dir)
        .map_err(|e| format!("遍历目录 {} 失败: {}", dir.display(), e))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            stage_dir_recursive(root, &path, out)?;
        } else if path.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/")
                .to_lowercase();
            let bytes = fs::read(&path)
                .map_err(|e| format!("读取 {} 失败: {}", path.display(), e))?;
            out.insert(rel, bytes);
        }
    }
    Ok(())
}

fn stage_single_file(
    src_path: &Path,
    rel_dst: &str,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    let bytes = fs::read(src_path)
        .map_err(|e| format!("读取 {} 失败: {}", src_path.display(), e))?;
    out.insert(rel_dst.to_lowercase(), bytes);
    Ok(())
}

/// Convert a Horadric-beamed item JSON into JCY thunder+valkyrie+porory beam style
fn apply_beam_style(item_val: &mut Value, style: BeamStyle) {
    if style == BeamStyle::Horadric {
        return;
    }
    if let Some(entities) = item_val.get_mut("entities").and_then(|v| v.as_array_mut()) {
        // Remove existing horadric drop beam if present, replace with full JCY thunder stack
        entities.retain(|e| {
            let n = e.get("name").and_then(|x| x.as_str()).unwrap_or("");
            !n.contains("drop_beam") && !n.contains("will_drop_light") && !n.contains("jcy_entity_pointer")
        });
        entities.push(json!({
            "type": "Entity",
            "name": "kqmod_drop_light",
            "id": 7467890001u64,
            "components": [
                {
                    "type": "TransformDefinitionComponent",
                    "name": "transform_drop_light",
                    "position": {"x": 0.0, "y": 0.0, "z": 0.0},
                    "orientation": {"x": 0.0, "y": 0.0, "z": 0.0, "w": 1.0},
                    "scale": {"x": 1.0, "y": 1.0, "z": 1.0},
                    "inheritOnlyPosition": false
                },
                {
                    "type": "VfxDefinitionComponent",
                    "name": "vfx_drop_light",
                    "filename": "data/hd/vfx/particles/overlays/object/horadric_light/fx_horadric_light.particles",
                    "hardKillOnDestroy": false
                }
            ]
        }));
        entities.push(json!({
            "type": "Entity",
            "name": "kqmod_drop_porory",
            "id": 7467890035u64,
            "components": [
                {
                    "type": "TransformDefinitionComponent",
                    "name": "prefab_TransformDefinitionComponent",
                    "position": {"x": 0.0, "y": 0.0, "z": 0.0},
                    "orientation": {"x": 0.0, "y": 0.0, "z": 0.0, "w": 1.0},
                    "scale": {"x": 1.0, "y": 25.0, "z": 1.0},
                    "inheritOnlyPosition": false
                },
                {
                    "type": "PrefabPlacementDefinitionComponent",
                    "name": "prefab_PrefabPlacementDefinitionComponent",
                    "prefab": "data/hd/env/porory/beacon/pf_beacon_items.json"
                }
            ]
        }));
        entities.push(json!({
            "type": "Entity",
            "name": "kqmod_drop_valk",
            "id": 7467890002u64,
            "components": [
                {
                    "type": "TransformDefinitionComponent",
                    "name": "transform_drop_effect",
                    "position": {"x": 0.0, "y": 0.0, "z": 0.0},
                    "orientation": {"x": 0.0, "y": 0.0, "z": 0.0, "w": 1.0},
                    "scale": {"x": 1.0, "y": 1.0, "z": 1.0},
                    "inheritOnlyPosition": false
                },
                {
                    "type": "VfxDefinitionComponent",
                    "name": "vfx_drop_effect",
                    "filename": "data/hd/vfx/particles/overlays/common/valkyriestart/valkriestart_overlay.particles",
                    "hardKillOnDestroy": false
                }
            ]
        }));
        entities.push(json!({
            "type": "Entity",
            "name": "kqmod_drop_thunder",
            "id": 7467890006u64,
            "components": [
                {
                    "type": "TransformDefinitionComponent",
                    "name": "transform_drop_thunder",
                    "position": {"x": 0.0, "y": 0.0, "z": 0.0},
                    "orientation": {"x": 0.0, "y": 0.0, "z": 0.0, "w": 1.0},
                    "scale": {"x": 1.0, "y": 1.0, "z": 1.0},
                    "inheritOnlyPosition": false
                },
                {
                    "type": "VfxDefinitionComponent",
                    "name": "vfx_drop_thunder",
                    "filename": "data/hd/vfx/particles/missiles/lightningbolt_big/lightning_bolt_big_herald.particles",
                    "hardKillOnDestroy": false
                }
            ]
        }));
    }
}

/// Convert an Uber Key JSON (JCY default has thunder) to Horadric style when BeamStyle::Horadric is selected
fn normalize_uber_key_beam(item_val: &mut Value, style: BeamStyle) {
    if style == BeamStyle::JcyThunder {
        return;
    }
    if let Some(entities) = item_val.get_mut("entities").and_then(|v| v.as_array_mut()) {
        entities.retain(|e| {
            let n = e.get("name").and_then(|x| x.as_str()).unwrap_or("");
            !n.contains("jcy_entity_pointer")
        });
        entities.push(json!({
            "type": "Entity",
            "name": "kqmod_drop_beam_0",
            "id": 1297743873u64,
            "components": [
                {
                    "type": "TransformDefinitionComponent",
                    "name": "kqmod_drop_beam_0_transform",
                    "position": {"x": 0.0, "y": 0.0, "z": 0.0},
                    "orientation": {"x": 0.0, "y": 0.0, "z": 0.0, "w": 1.0},
                    "scale": {"x": 1.0, "y": 1.0, "z": 1.0},
                    "inheritOnlyPosition": false
                },
                {
                    "type": "VfxDefinitionComponent",
                    "name": "kqmod_drop_beam_0_vfx",
                    "filename": "data/hd/vfx/particles/overlays/object/horadric_light/fx_horadric_light.particles",
                    "hardKillOnDestroy": false
                }
            ]
        }));
    }
}

fn build_items_and_beams(
    sources: &Path,
    settings: &KqModSettings,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<bool, String> {
    let mut needs_porory = false;
    let mz_beams = sources.join("mzmod").join("item_beams").join("data/hd/items/misc");
    let mz_sprites = sources.join("mzmod").join("item_sprites").join("data/hd/global/ui/items/misc");

    // 1. Rune beams (all 33 individually selectable)
    for (idx, fname) in RUNE_FILE_NAMES.iter().enumerate() {
        if settings.rune_beams.get(idx).copied().unwrap_or(false) {
            let mut val = read_jsonc_file(&mz_beams.join("rune").join(fname))?;
            apply_beam_style(&mut val, settings.beam_style);
            if settings.beam_style == BeamStyle::JcyThunder {
                needs_porory = true;
            }
            out.insert(
                format!("data/hd/items/misc/rune/{}", fname),
                to_pretty_bytes(&val)?,
            );
        }
    }

    // 2. Charms (SC / LC / GC)
    for (enabled, fname) in [
        (settings.beam_small_charm, "charm_small.json"),
        (settings.beam_large_charm, "charm_medium.json"),
        (settings.beam_grand_charm, "charm_large.json"),
    ] {
        if enabled {
            let mut val = read_jsonc_file(&mz_beams.join("charm").join(fname))?;
            apply_beam_style(&mut val, settings.beam_style);
            if settings.beam_style == BeamStyle::JcyThunder {
                needs_porory = true;
            }
            out.insert(
                format!("data/hd/items/misc/charm/{}", fname),
                to_pretty_bytes(&val)?,
            );
        }
    }

    // 3. Zero-false-positive split items (Jewel, Annihilus, Torch, 3.0 6x Unique Fragments, Uber Keys)
    let need_items_json = settings.beam_jewel || settings.beam_uber_keys;
    let need_uniques_json = settings.beam_jewel
        || settings.beam_annihilus
        || settings.beam_hellfire_torch
        || settings.beam_sunder_jewels_30;

    if need_items_json {
        let mut items_arr = read_jsonc_file(&sources.join("mzmod/items_meta/items.json"))?;
        if let Value::Array(ref mut arr) = items_arr {
            for entry in arr.iter_mut() {
                if let Value::Object(map) = entry {
                    if !settings.beam_jewel {
                        for k in ["jew", "cjw"] {
                            if let Some(obj) = map.get_mut(k).and_then(|v| v.as_object_mut()) {
                                obj.insert("asset".to_string(), json!("gem/perfect_diamond"));
                            }
                        }
                    }
                    if settings.beam_uber_keys {
                        for (k, asset) in [
                            ("pk1", "key/mephisto_key1"),
                            ("pk2", "key/mephisto_key2"),
                            ("pk3", "key/mephisto_key3"),
                        ] {
                            if let Some(obj) = map.get_mut(k).and_then(|v| v.as_object_mut()) {
                                obj.insert("asset".to_string(), json!(asset));
                            }
                        }
                    }
                }
            }
        }
        out.insert("data/hd/items/items.json".to_string(), to_pretty_bytes(&items_arr)?);
    }

    if need_uniques_json {
        let mut uniq_arr = read_jsonc_file(&sources.join("mzmod/items_meta/uniques.json"))?;
        if let Value::Array(ref mut arr) = uniq_arr {
            for entry in arr.iter_mut() {
                if let Value::Object(map) = entry {
                    if !settings.beam_jewel {
                        if let Some(obj) = map.get_mut("rainbow_facet").and_then(|v| v.as_object_mut()) {
                            for tier in ["normal", "uber", "ultra"] {
                                obj.insert(tier.to_string(), json!("gem/perfect_diamond"));
                            }
                        }
                    }
                    if !settings.beam_annihilus {
                        if let Some(obj) = map.get_mut("annihilus").and_then(|v| v.as_object_mut()) {
                            for tier in ["normal", "uber", "ultra"] {
                                obj.insert(tier.to_string(), json!("quest/mephisto_soul_stone"));
                            }
                        }
                    }
                    if !settings.beam_hellfire_torch {
                        if let Some(obj) = map.get_mut("hellfire_torch").and_then(|v| v.as_object_mut()) {
                            for tier in ["normal", "uber", "ultra"] {
                                obj.insert(tier.to_string(), json!("torch/torch"));
                            }
                        }
                    }
                    if !settings.beam_sunder_jewels_30 {
                        for (k, orig) in [
                            ("guardians_light", "../misc/body_part/fragment_magic"),
                            ("guardians_thunder", "../misc/body_part/fragment_lightning"),
                            ("protectors_frost", "../misc/body_part/fragment_cold"),
                            ("protectors_stone", "../misc/body_part/fragment_physical"),
                            ("defenders_fire", "../misc/body_part/fragment_fire"),
                            ("defenders_bile", "../misc/body_part/fragment_poison"),
                        ] {
                            if let Some(obj) = map.get_mut(k).and_then(|v| v.as_object_mut()) {
                                for tier in ["normal", "uber", "ultra"] {
                                    obj.insert(tier.to_string(), json!(orig));
                                }
                            }
                        }
                    }
                }
            }
        }
        out.insert("data/hd/items/uniques.json".to_string(), to_pretty_bytes(&uniq_arr)?);
    }

    if settings.beam_jewel {
        let mut val = read_jsonc_file(&mz_beams.join("gem/mzmod_jewel.json"))?;
        apply_beam_style(&mut val, settings.beam_style);
        if settings.beam_style == BeamStyle::JcyThunder {
            needs_porory = true;
        }
        out.insert("data/hd/items/misc/gem/mzmod_jewel.json".to_string(), to_pretty_bytes(&val)?);
        stage_dir_into(&mz_sprites.join("gem"), &mut BTreeMap::new())?; // verify exists
        for entry in fs::read_dir(mz_sprites.join("gem")).map_err(|e| e.to_string())? {
            let p = entry.map_err(|e| e.to_string())?.path();
            if p.is_file() {
                let name = p.file_name().unwrap().to_string_lossy().to_lowercase();
                stage_single_file(&p, &format!("data/hd/global/ui/items/misc/gem/{}", name), out)?;
            }
        }
    }

    if settings.beam_annihilus {
        let mut val = read_jsonc_file(&mz_beams.join("quest/mzmod_annihilus.json"))?;
        apply_beam_style(&mut val, settings.beam_style);
        if settings.beam_style == BeamStyle::JcyThunder {
            needs_porory = true;
        }
        out.insert("data/hd/items/misc/quest/mzmod_annihilus.json".to_string(), to_pretty_bytes(&val)?);
        for fname in ["mzmod_annihilus.sprite", "mzmod_annihilus.lowend.sprite"] {
            stage_single_file(
                &mz_sprites.join("quest").join(fname),
                &format!("data/hd/global/ui/items/misc/quest/{}", fname),
                out,
            )?;
        }
    }

    if settings.beam_hellfire_torch {
        let mut val = read_jsonc_file(&mz_beams.join("torch/mzmod_hellfire_torch.json"))?;
        apply_beam_style(&mut val, settings.beam_style);
        if settings.beam_style == BeamStyle::JcyThunder {
            needs_porory = true;
        }
        out.insert("data/hd/items/misc/torch/mzmod_hellfire_torch.json".to_string(), to_pretty_bytes(&val)?);
        for fname in ["mzmod_hellfire_torch.sprite", "mzmod_hellfire_torch.lowend.sprite"] {
            stage_single_file(
                &mz_sprites.join("torch").join(fname),
                &format!("data/hd/global/ui/items/misc/torch/{}", fname),
                out,
            )?;
        }
    }

    if settings.beam_sunder_jewels_30 {
        for elem in ["cold", "fire", "lightning", "magic", "physical", "poison"] {
            let jf = format!("mzmod_fragment_{}.json", elem);
            let mut val = read_jsonc_file(&mz_beams.join("body_part").join(&jf))?;
            apply_beam_style(&mut val, settings.beam_style);
            if settings.beam_style == BeamStyle::JcyThunder {
                needs_porory = true;
            }
            out.insert(format!("data/hd/items/misc/body_part/{}", jf), to_pretty_bytes(&val)?);
            for ext in ["sprite", "lowend.sprite"] {
                let sf = format!("mzmod_fragment_{}.{}", elem, ext);
                stage_single_file(
                    &mz_sprites.join("body_part").join(&sf),
                    &format!("data/hd/global/ui/items/misc/body_part/{}", sf),
                    out,
                )?;
            }
        }
    }

    // 4. 3.0 Worldstone Shards (Will Horadric vs JCY Thunder)
    if settings.beam_worldstone_shards {
        if settings.beam_style == BeamStyle::JcyThunder {
            stage_dir_into(&sources.join("jcy/shards_thunder"), out)?;
            needs_porory = true;
        } else {
            stage_dir_into(&sources.join("will/shards"), out)?;
        }
    }

    // 5. Uber Keys (JCY mephisto_key1~3)
    if settings.beam_uber_keys {
        let key_src = sources.join("jcy/uber_keys/data/hd/items/misc/key");
        for fname in ["mephisto_key1.json", "mephisto_key2.json", "mephisto_key3.json"] {
            let mut val = read_jsonc_file(&key_src.join(fname))?;
            normalize_uber_key_beam(&mut val, settings.beam_style);
            if settings.beam_style == BeamStyle::JcyThunder {
                needs_porory = true;
            }
            out.insert(format!("data/hd/items/misc/key/{}", fname), to_pretty_bytes(&val)?);
        }
        stage_dir_into(
            &sources.join("jcy/uber_keys/data/hd/global/ui/items/misc/key"),
            &mut BTreeMap::new(),
        )?;
        for entry in fs::read_dir(sources.join("jcy/uber_keys/data/hd/global/ui/items/misc/key"))
            .map_err(|e| e.to_string())?
        {
            let p = entry.map_err(|e| e.to_string())?.path();
            if p.is_file() {
                let name = p.file_name().unwrap().to_string_lossy().to_lowercase();
                stage_single_file(&p, &format!("data/hd/global/ui/items/misc/key/{}", name), out)?;
            }
        }
    }

    Ok(needs_porory)
}

fn build_missiles_and_eyecare(
    sources: &Path,
    settings: &KqModSettings,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<bool, String> {
    let mut needs_jcy_vfx = false;

    if settings.eyecare_sorc_thunderstorm {
        stage_dir_into(&sources.join("mzmod/sorc_thunderstorm"), out)?;
    }

    let need_missiles_json = settings.assassin_eyecare != AssassinEyeCareMode::Off
        || settings.eyecare_sorc_thunderstorm
        || settings.eyecare_sorc_blizzard_nova;

    if need_missiles_json {
        // Start from MzMod's 757-key 3.4.0 missiles.json (which has MzModSoft assassin + sorc tweaks)
        let mut mm = read_jsonc_file(&sources.join("mzmod/missiles/missiles.json"))?;
        if let Value::Object(ref mut map) = mm {
            match settings.assassin_eyecare {
                AssassinEyeCareMode::Off => {
                    // Revert Assassin Mosaic tweaks to vanilla values
                    for (k, v) in [
                        ("fistsoffireexplode", "fire_arrow_explode_2"),
                        ("fistsoffirefirewall", "ground_fire_medium"),
                        ("clawsofthunderbolt", "charged_bolt"),
                        ("clawsofthundernova", "electric_nova"),
                        ("bladesoficeexplode", "ice_break_large"),
                        ("bladesoficecubes", "ice_break_small"),
                        ("bladesoficecubesmelt", "ice_break_small_melt"),
                        ("royalstrikemeteorexplode", "exp_arrow_explode"),
                        ("royalstrikemeteorfire", "ground_fire_medium"),
                        ("royalstrikechainlightning", "chainlightningBolt"),
                        ("royalstrikechaosice", "ice_bolt"),
                    ] {
                        map.insert(k.to_string(), json!(v));
                    }
                }
                AssassinEyeCareMode::MzModSoft => {
                    // Already applied in MzMod's missiles.json!
                }
                AssassinEyeCareMode::JcyExtreme => {
                    for k in [
                        "fistsoffireexplode",
                        "fistsoffirefirewall",
                        "clawsofthunderbolt",
                        "clawsofthundernova",
                        "bladesoficeexplode",
                        "bladesoficecubes",
                        "bladesoficecubesmelt",
                        "royalstrikemeteor",
                        "royalstrikemeteorcenter",
                        "royalstrikemeteortail",
                        "royalstrikemeteorexplode",
                        "royalstrikemeteorfire",
                        "royalstrikechainlightning",
                        "royalstrikechaosice",
                    ] {
                        map.insert(k.to_string(), json!("null"));
                    }
                }
            }

            if !settings.eyecare_sorc_thunderstorm {
                for k in ["thunderstorm_1", "thunderstorm_2", "thunderstorm_3", "thunderstorm_4"] {
                    map.insert(k.to_string(), json!("lightningbolt_big"));
                }
            }
            if !settings.eyecare_sorc_blizzard_nova {
                map.insert("blizzardcenter".to_string(), json!("blizzard_center"));
            }
        }
        out.insert("data/hd/missiles/missiles.json".to_string(), to_pretty_bytes(&mm)?);
    }

    let j_missiles = sources.join("jcy/missiles/data/hd/missiles");
    if settings.jcy_warlock_skill_vfx {
        for fname in [
            "apocalypse_missile.json",
            "flamewave.json",
            "flamewavelingerfire.json",
            "ringoffire.json",
            "ringoffireexplode.json",
            "seal_lethargy.json",
        ] {
            let fp = j_missiles.join(fname);
            if fp.exists() {
                stage_single_file(&fp, &format!("data/hd/missiles/{}", fname), out)?;
            }
        }
        needs_jcy_vfx = true;
    }

    if settings.jcy_paladin_hammer_vfx {
        stage_single_file(
            &j_missiles.join("blessedhammer.json"),
            "data/hd/missiles/blessedhammer.json",
            out,
        )?;
    }

    if settings.jcy_missile_projectiles {
        for fname in [
            "arrow.json",
            "balanced_axe_missile.json",
            "balanced_knife_missile.json",
            "blowdart.json",
            "glaive.json",
            "javelin.json",
            "maiden_javelin_missile.json",
            "missile_dagger.json",
            "missile_hand_axe.json",
            "short_spear_missile.json",
            "spike_fiend_missle.json",
            "throwing_spear_missile.json",
            "x_bow_bolt.json",
        ] {
            let fp = j_missiles.join(fname);
            if fp.exists() {
                stage_single_file(&fp, &format!("data/hd/missiles/{}", fname), out)?;
            }
        }
    }

    Ok(needs_jcy_vfx)
}

/// Set the 3D position of every `vfx2` Buff indicator entity in an overlay JSON so all Buffs float cleanly ABOVE the character's head
/// matching BO/BC/Shout height (y = 103.0), instead of below the feet (y = 100.0).
fn set_vfx2_overlay_pos(val: &mut Value, x: f64, y: f64, z: f64) {
    if let Some(ents) = val.get_mut("entities").and_then(|v| v.as_array_mut()) {
        for e in ents.iter_mut() {
            let has_vfx2 = e
                .get("components")
                .and_then(|c| c.as_array())
                .map(|comps| {
                    comps.iter().any(|c| {
                        c.get("filename")
                            .and_then(|f| f.as_str())
                            .map(|f| f.contains("vfx2/particles/"))
                            .unwrap_or(false)
                    })
                })
                .unwrap_or(false);
            if has_vfx2 {
                if let Some(comps) = e.get_mut("components").and_then(|c| c.as_array_mut()) {
                    for c in comps.iter_mut() {
                        if c.get("type").and_then(|t| t.as_str()) == Some("TransformDefinitionComponent") {
                            c.as_object_mut().map(|obj| {
                                obj.insert("position".to_string(), json!({ "x": x, "y": y, "z": z }));
                            });
                        }
                    }
                }
            }
        }
    }
}

fn build_buff_overlays(
    sources: &Path,
    settings: &KqModSettings,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<bool, String> {
    let ov_root = sources.join("jcy/overlays_native/data/hd/overlays");
    let mut copied_any = false;

    // Above-head aligned columns (exact same height y=103.0 as BO/BC/Shout):
    //   Right column (BO/BC/Shout):    (128.25, 103.0, 123.75)
    //   Left column (Class Buffs):     (123.75, 103.0, 128.25)
    //   Center column (MA secondary):  (126.0,  103.0, 126.0)
    let left_col = (123.75_f64, 103.0_f64, 128.25_f64);
    let center_col = (126.0_f64, 103.0_f64, 126.0_f64);

    let mut copy_overlay = |rel_files: &[&str], pos: Option<(f64, f64, f64)>| -> Result<(), String> {
        for rel in rel_files {
            let fp = ov_root.join(rel);
            if fp.exists() {
                if let Some((x, y, z)) = pos {
                    let mut val = read_jsonc_file(&fp)?;
                    set_vfx2_overlay_pos(&mut val, x, y, z);
                    out.insert(format!("data/hd/overlays/{}", rel), to_pretty_bytes(&val)?);
                } else {
                    stage_single_file(&fp, &format!("data/hd/overlays/{}", rel), out)?;
                }
                copied_any = true;
            }
        }
        Ok(())
    };

    if settings.buff_barb_warcries {
        // BO / BC / Shout stay in their native Right Column (128.25, 103.0, 123.75)
        copy_overlay(
            &[
                "common/battleorders.json",
                "common/battlecommand.json",
                "common/shout.json",
            ],
            None,
        )?;
        copy_overlay(&["barbarian/frenzy.json"], Some(left_col))?;
    }
    if settings.buff_sorc_armors_es {
        // All Sorceress buffs cleanly above head in Left Column (y=103.0), stacking upward (Cold Armors -> ES+ -> FIRE+ -> TS+)
        copy_overlay(
            &[
                "sorceress/frozenarmor.json",
                "sorceress/shiverarmor.json",
                "sorceress/chillarmor.json",
                "sorceress/energyshield.json",
                "sorceress/enchant.json",
                "sorceress/thunderstormback.json",
            ],
            Some(left_col),
        )?;
    }
    if settings.buff_sin_fade_bos {
        copy_overlay(&["assassin/fade.json", "assassin/quickness.json"], Some(left_col))?;
    }
    if settings.buff_sin_ma_charges {
        copy_overlay(
            &[
                "common/progressive_other_1.json",
                "common/progressive_other_2.json",
                "common/progressive_other_3.json",
                "common/progressive_fire_1.json",
                "common/progressive_fire_2.json",
                "common/progressive_fire_3.json",
                "common/progressive_lightning_1.json",
                "common/progressive_lightning_2.json",
                "common/progressive_lightning_3.json",
            ],
            Some(left_col),
        )?;
        copy_overlay(
            &[
                "common/progressive_cold_1.json",
                "common/progressive_cold_2.json",
                "common/progressive_cold_3.json",
                "common/progressive_damage_1.json",
                "common/progressive_damage_2.json",
                "common/progressive_damage_3.json",
                "common/progressive_steal_1.json",
                "common/progressive_steal_2.json",
                "common/progressive_steal_3.json",
            ],
            Some(center_col),
        )?;
    }
    if settings.buff_necro_bone_armor {
        copy_overlay(&["necro/bonearmor_front.json"], Some(left_col))?;
    }
    if settings.buff_druid_forms_armor {
        copy_overlay(
            &[
                "druid/cyclonearmor_1back.json",
                "druid/feralrage_1.json",
                "druid/feralrage_2.json",
                "druid/feralrage_3.json",
                "druid/feralrage_4.json",
                "druid/feralrage_5.json",
                "common/bloodlust_state.json",
                "common/impregnated.json",
            ],
            Some(left_col),
        )?;
    }
    if settings.buff_warlock_native {
        copy_overlay(
            &[
                "warlock/warlockconsume.json",
                "warlock/psychicward.json",
                "warlock/eldritchblastperiodic.json",
                "warlock/engorgestate.json",
            ],
            Some(left_col),
        )?;
    }
    if settings.buff_shrines_exp_stamina {
        let single_pillar = load_mzmod_guide_entities(sources)?
            .into_iter()
            .take(1)
            .collect::<Vec<_>>();
        // Only highlight Experience Shrine (leave Stamina Shrine completely vanilla with no SFX/VFX changes)
        let fp = ov_root.join("common/shrine_experience.json");
        if fp.exists() {
            let mut val = read_jsonc_file(&fp)?;
            replace_porory_with_mzmod_guides(&mut val, &single_pillar);
            out.insert(
                "data/hd/overlays/common/shrine_experience.json".to_string(),
                to_pretty_bytes(&val)?,
            );
            copied_any = true;
        }
    }

    Ok(copied_any)
}

fn load_mzmod_guide_entities(sources: &Path) -> Result<Vec<Value>, String> {
    let ref_path = sources.join("mzmod/roomtiles/data/hd/roomtiles/act_1_catacombs_down.json");
    let val = read_jsonc_file(&ref_path)?;
    let guides = val
        .get("entities")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter(|e| {
                    e.get("name")
                        .and_then(|n| n.as_str())
                        .map(|n| n.starts_with("mzmod_entrance_guide_"))
                        .unwrap_or(false)
                })
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    Ok(guides)
}

/// Replace any JCY Porory ground contour-ring beacon prefab entities with MzMod's clean Horadric starlight guides.
fn replace_porory_with_mzmod_guides(val: &mut Value, guide_template: &[Value]) -> bool {
    let mut offsets: Vec<(f64, f64)> = Vec::new();
    if let Some(ents) = val.get_mut("entities").and_then(|v| v.as_array_mut()) {
        ents.retain(|e| {
            let is_porory = e
                .get("components")
                .and_then(|c| c.as_array())
                .map(|comps| {
                    comps.iter().any(|c| {
                        c.get("prefab")
                            .and_then(|p| p.as_str())
                            .map(|p| p.to_ascii_lowercase().contains("porory/beacon/"))
                            .unwrap_or(false)
                    })
                })
                .unwrap_or(false);
            if is_porory {
                let mut px = 0.0_f64;
                let mut pz = 0.0_f64;
                if let Some(comps) = e.get("components").and_then(|c| c.as_array()) {
                    for c in comps {
                        if c.get("type").and_then(|t| t.as_str()) == Some("TransformDefinitionComponent") {
                            if let Some(pos) = c.get("position") {
                                px = pos.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0);
                                pz = pos.get("z").and_then(|v| v.as_f64()).unwrap_or(0.0);
                            }
                        }
                    }
                }
                offsets.push((px, pz));
                false
            } else {
                true
            }
        });

        if offsets.is_empty() {
            return false;
        }

        let mut next_id: u64 = 1297750000;
        for (oi, (ox, oz)) in offsets.iter().enumerate() {
            for (gi, tmpl) in guide_template.iter().enumerate() {
                let mut clone = tmpl.clone();
                if let Some(obj) = clone.as_object_mut() {
                    obj.insert("name".to_string(), json!(format!("kqmod_mz_guide_{}_{}", oi, gi)));
                    obj.insert("id".to_string(), json!(next_id));
                    next_id += 1;
                }
                if let Some(comps) = clone.get_mut("components").and_then(|v| v.as_array_mut()) {
                    for c in comps.iter_mut() {
                        if c.get("type").and_then(|t| t.as_str()) == Some("TransformDefinitionComponent") {
                            if let Some(pos) = c.get_mut("position").and_then(|p| p.as_object_mut()) {
                                let bx = pos.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0);
                                let bz = pos.get("z").and_then(|v| v.as_f64()).unwrap_or(0.0);
                                pos.insert("x".to_string(), json!(bx + ox));
                                pos.insert("z".to_string(), json!(bz + oz));
                            }
                        }
                    }
                }
                ents.push(clone);
            }
        }
    } else {
        return false;
    }

    // Ensure horadric_light particle dependency is registered
    let horadric_path = "data/hd/vfx/particles/overlays/object/horadric_light/fx_horadric_light.particles";
    if let Some(deps_p) = val
        .get_mut("dependencies")
        .and_then(|d| d.get_mut("particles"))
        .and_then(|p| p.as_array_mut())
    {
        let has_it = deps_p.iter().any(|item| {
            item.get("path")
                .and_then(|s| s.as_str())
                .map(|s| s.eq_ignore_ascii_case(horadric_path))
                .unwrap_or(false)
        });
        if !has_it {
            deps_p.push(json!({ "path": horadric_path }));
        }
    }
    true
}

/// Unify any JCY preset/roomtile custom VFX (`porory/beacon/`, `fx_horadric_light_WP`, `fx_horadric_light_Exit`,
/// `light_thin`, or MzMod's 6 `FX_light_beams_missiles` 3D crosses) into MzMod's clean `fx_horadric_light.particles` style.
fn unify_vfx_to_mzmod_horadric(val: &mut Value, guide_template: &[Value]) -> bool {
    let horadric_path = "data/hd/vfx/particles/overlays/object/horadric_light/fx_horadric_light.particles";
    let mut changed = replace_porory_with_mzmod_guides(val, guide_template);

    let is_legacy_directional_vfx = |p: &str| -> bool {
        let low = p.to_ascii_lowercase();
        low.contains("fx_horadric_light_wp.particles")
            || low.contains("fx_horadric_light_exit.particles")
            || low.contains("light_thin.particles")
    };
    let is_missile_beam_cross = |p: &str| -> bool {
        p.to_ascii_lowercase()
            .contains("fx_light_beams_missiles.particles")
    };

    if let Some(ents) = val.get_mut("entities").and_then(|v| v.as_array_mut()) {
        // 1. Replace MzMod's 6 roomtile FX_light_beams_missiles 3D crosses with the clean 28-ray horadric starlight template
        let had_beam_cross = ents.iter().any(|e| {
            e.get("components")
                .and_then(|c| c.as_array())
                .map(|cs| {
                    cs.iter().any(|c| {
                        c.get("type").and_then(|t| t.as_str()) == Some("VfxDefinitionComponent")
                            && c.get("filename")
                                .and_then(|f| f.as_str())
                                .map(is_missile_beam_cross)
                                .unwrap_or(false)
                    })
                })
                .unwrap_or(false)
        });
        if had_beam_cross {
            ents.retain(|e| {
                !e.get("components")
                    .and_then(|c| c.as_array())
                    .map(|cs| {
                        cs.iter().any(|c| {
                            c.get("type").and_then(|t| t.as_str()) == Some("VfxDefinitionComponent")
                                && c.get("filename")
                                    .and_then(|f| f.as_str())
                                    .map(is_missile_beam_cross)
                                    .unwrap_or(false)
                        })
                    })
                    .unwrap_or(false)
            });
            for (i, tmpl) in guide_template.iter().enumerate() {
                let mut cloned = tmpl.clone();
                if let Some(obj) = cloned.as_object_mut() {
                    obj.insert("name".to_string(), json!(format!("kqmod_unified_guide_{}", i)));
                    obj.insert("id".to_string(), json!(3_482_200_000u64 + i as u64));
                }
                ents.push(cloned);
            }
            changed = true;
        }

        // 2. Swap JCY's directional pointer particles (WP / Exit / light_thin) in-place to vanilla horadric_light
        for e in ents.iter_mut() {
            if let Some(comps) = e.get_mut("components").and_then(|v| v.as_array_mut()) {
                for c in comps.iter_mut() {
                    if c.get("type").and_then(|t| t.as_str()) == Some("VfxDefinitionComponent") {
                        let should_swap = c
                            .get("filename")
                            .and_then(|f| f.as_str())
                            .map(is_legacy_directional_vfx)
                            .unwrap_or(false);
                        if should_swap {
                            if let Some(obj) = c.as_object_mut() {
                                obj.insert("filename".to_string(), json!(horadric_path));
                                changed = true;
                            }
                        }
                    }
                }
            }
        }
    }

    if changed {
        if let Some(deps_p) = val
            .get_mut("dependencies")
            .and_then(|d| d.get_mut("particles"))
            .and_then(|p| p.as_array_mut())
        {
            deps_p.retain(|item| {
                item.get("path")
                    .and_then(|s| s.as_str())
                    .map(|s| !is_legacy_directional_vfx(s) && !is_missile_beam_cross(s))
                    .unwrap_or(true)
            });
            let has_it = deps_p.iter().any(|item| {
                item.get("path")
                    .and_then(|s| s.as_str())
                    .map(|s| s.eq_ignore_ascii_case(horadric_path))
                    .unwrap_or(false)
            });
            if !has_it {
                deps_p.push(json!({ "path": horadric_path }));
            }
        }
    }

    changed
}

fn stage_dir_unified_mzmod_vfx(
    base_dir: &Path,
    guide_template: &[Value],
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    let mut temp = BTreeMap::new();
    stage_dir_into(base_dir, &mut temp)?;
    for (rel, bytes) in temp {
        if rel.ends_with(".json") {
            if let Ok(raw) = std::str::from_utf8(&bytes) {
                let low = raw.to_ascii_lowercase();
                if low.contains("porory/beacon/")
                    || low.contains("fx_horadric_light_wp.particles")
                    || low.contains("fx_horadric_light_exit.particles")
                    || low.contains("light_thin.particles")
                    || low.contains("fx_light_beams_missiles.particles")
                {
                    if let Ok(mut val) = parse_jsonc(raw) {
                        if unify_vfx_to_mzmod_horadric(&mut val, guide_template) {
                            out.insert(rel, to_pretty_bytes(&val)?);
                            continue;
                        }
                    }
                }
            }
        }
        out.insert(rel, bytes);
    }
    Ok(())
}

fn build_enemies(
    sources: &Path,
    settings: &KqModSettings,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<bool, String> {
    if !settings.jcy_monster_danger_mark && !settings.jcy_monster_light {
        return Ok(false);
    }

    let mut processed = HashSet::new();
    let mut needs_vfx = false;

    let danger_dir = sources.join("jcy/enemy_danger/data/hd/character/enemy");
    let light_dir = sources.join("jcy/enemy_light/data/hd/character/enemy");

    let mut process_enemy = |fp: &Path, fname: &str| -> Result<(), String> {
        if !processed.insert(fname.to_lowercase()) {
            return Ok(());
        }
        let mut val = read_jsonc_file(fp)?;
        if let Some(ents) = val.get_mut("entities").and_then(|v| v.as_array_mut()) {
            if !settings.jcy_monster_danger_mark {
                ents.retain(|e| e.get("name").and_then(|x| x.as_str()) != Some("entity_monster_dangerous"));
            }
            if !settings.jcy_monster_light {
                ents.retain(|e| e.get("name").and_then(|x| x.as_str()) != Some("entity_monster_light"));
            }
            if ents.iter().any(|e| e.get("name").and_then(|x| x.as_str()) == Some("entity_monster_dangerous")) {
                needs_vfx = true;
            }
        }
        out.insert(
            format!("data/hd/character/enemy/{}", fname.to_lowercase()),
            to_pretty_bytes(&val)?,
        );
        Ok(())
    };

    if settings.jcy_monster_danger_mark && danger_dir.exists() {
        for entry in fs::read_dir(&danger_dir).map_err(|e| e.to_string())? {
            let p = entry.map_err(|e| e.to_string())?.path();
            if p.is_file() {
                let fname = p.file_name().unwrap().to_string_lossy().to_string();
                process_enemy(&p, &fname)?;
            }
        }
    }
    if settings.jcy_monster_light && light_dir.exists() {
        for entry in fs::read_dir(&light_dir).map_err(|e| e.to_string())? {
            let p = entry.map_err(|e| e.to_string())?.path();
            if p.is_file() {
                let fname = p.file_name().unwrap().to_string_lossy().to_string();
                process_enemy(&p, &fname)?;
            }
        }
    }

    Ok(needs_vfx)
}

/// Build a 41x40 uncompressed RGBA8888 D2R SpA1 sprite for the bottom-left Alt Eye indicator,
/// borrowing the authentic gothic bronze-gold beveled border from weapon_swap.sprite.
fn build_eye_sprite_bytes(weapon_swap_sprite: &[u8], open: bool) -> Vec<u8> {
    let w: usize = 41;
    let h: usize = 40;
    let src_total_w: usize = 82;
    let has_ws = weapon_swap_sprite.len() >= 40 + src_total_w * h * 4;
    let brighten: f64 = if open { 1.12 } else { 0.72 };

    let mut buf = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let dst = (y * w + x) * 4;
            if x < 5 || x >= w - 5 || y < 5 || y >= h - 5 {
                if has_ws {
                    let s = 40 + (y * src_total_w + x) * 4;
                    buf[dst] = ((weapon_swap_sprite[s] as f64) * brighten).clamp(0.0, 255.0) as u8;
                    buf[dst + 1] =
                        ((weapon_swap_sprite[s + 1] as f64) * brighten).clamp(0.0, 255.0) as u8;
                    buf[dst + 2] =
                        ((weapon_swap_sprite[s + 2] as f64) * brighten).clamp(0.0, 255.0) as u8;
                    buf[dst + 3] = 255;
                } else {
                    let g = if open { 155 } else { 95 };
                    buf[dst] = g;
                    buf[dst + 1] = (g as f64 * 0.8) as u8;
                    buf[dst + 2] = (g as f64 * 0.4) as u8;
                    buf[dst + 3] = 255;
                }
            } else if open {
                buf[dst] = 18;
                buf[dst + 1] = 16;
                buf[dst + 2] = 14;
                buf[dst + 3] = 255;
            } else {
                buf[dst] = 10;
                buf[dst + 1] = 10;
                buf[dst + 2] = 12;
                buf[dst + 3] = 255;
            }
        }
    }

    let blend = |b: &mut [u8], x: isize, y: isize, r: f64, g: f64, bl: f64, a: f64| {
        if x >= 0 && (x as usize) < w && y >= 0 && (y as usize) < h && a > 0.0 {
            let off = (y as usize * w + x as usize) * 4;
            let a = a.clamp(0.0, 1.0);
            b[off] = (b[off] as f64 * (1.0 - a) + r * a) as u8;
            b[off + 1] = (b[off + 1] as f64 * (1.0 - a) + g * a) as u8;
            b[off + 2] = (b[off + 2] as f64 * (1.0 - a) + bl * a) as u8;
            b[off + 3] = 255;
        }
    };

    if open {
        let (cx, cy, rx) = (20.0_f64, 20.0_f64, 12.0_f64);
        for y in 5..(h - 5) {
            for x in 5..(w - 5) {
                let xf = x as f64;
                let yf = y as f64;
                let dx = (xf - cx) / rx;
                if dx.abs() <= 1.05 {
                    let arch = 6.8 * (1.0 - dx * dx).max(0.0);
                    let top_y = cy - arch;
                    let bot_y = cy + arch;
                    if yf >= top_y && yf <= bot_y {
                        let dc = (xf - cx).hypot(yf - cy);
                        if dc < 2.2 {
                            blend(&mut buf, x as isize, y as isize, 22.0, 16.0, 12.0, 0.95);
                        } else if dc < 4.8 {
                            blend(&mut buf, x as isize, y as isize, 232.0, 185.0, 86.0, 0.95);
                        } else {
                            blend(&mut buf, x as isize, y as isize, 185.0, 175.0, 155.0, 0.35);
                        }
                    }
                    let d_out = (yf - top_y).abs().min((yf - bot_y).abs());
                    if d_out < 1.65 {
                        let a = ((1.65 - d_out) / 1.15).clamp(0.0, 1.0);
                        blend(&mut buf, x as isize, y as isize, 240.0, 212.0, 150.0, a);
                    }
                }
            }
        }
        blend(&mut buf, 19, 18, 255.0, 252.0, 235.0, 0.95);
        blend(&mut buf, 20, 18, 255.0, 248.0, 220.0, 0.70);
    } else {
        let (cx, cy, rx) = (20.0_f64, 18.5_f64, 11.5_f64);
        for y in 5..(h - 5) {
            for x in 5..(w - 5) {
                let xf = x as f64;
                let yf = y as f64;
                let dx = (xf - cx) / rx;
                if dx.abs() <= 1.02 {
                    let lid_y = cy + 5.2 * (1.0 - dx * dx);
                    let d = (yf - lid_y).abs();
                    if d < 1.75 {
                        let a = ((1.75 - d) / 1.15).clamp(0.0, 1.0);
                        blend(&mut buf, x as isize, y as isize, 165.0, 158.0, 148.0, a);
                    }
                }
            }
        }
        for &(lx, dx_lash) in &[(13.5_f64, -0.55_f64), (20.0, 0.0), (26.5, 0.55)] {
            let nd = (lx - cx) / rx;
            let sy = cy + 5.2 * (1.0 - nd * nd) + 0.8;
            for step in 0..5 {
                let px = (lx + dx_lash * step as f64).round() as isize;
                let py = (sy + step as f64 * 0.95).round() as isize;
                blend(&mut buf, px, py, 145.0, 138.0, 128.0, 0.85 - step as f64 * 0.12);
            }
        }
    }

    // 40-byte SpA1 header + RGBA8888 pixels
    let mut out = Vec::with_capacity(40 + buf.len());
    out.extend_from_slice(b"SpA1");
    out.extend_from_slice(&31u16.to_le_bytes());
    out.extend_from_slice(&(w as u16).to_le_bytes());
    out.extend_from_slice(&(w as u32).to_le_bytes());
    out.extend_from_slice(&(h as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);
    out.extend_from_slice(&buf);
    out
}

fn strip_health_ball_recolor(hud_val: &mut Value) {
    if let Some(children) = hud_val.get_mut("children").and_then(|v| v.as_array_mut()) {
        for child in children.iter_mut() {
            if child.get("name").and_then(|v| v.as_str()) == Some("HealthBall") {
                if let Some(hc) = child.get_mut("children").and_then(|v| v.as_array_mut()) {
                    for sub in hc.iter_mut() {
                        if sub.get("name").and_then(|v| v.as_str()) == Some("BallImage") {
                            if let Some(fields) = sub.get_mut("fields").and_then(|v| v.as_object_mut()) {
                                fields.remove("useAdvancedColoring");
                                fields.remove("recolorRange");
                                fields.remove("hsvTransform");
                            }
                        }
                    }
                }
            }
        }
    }
}

fn build_ui_and_hud(
    sources: &Path,
    settings: &KqModSettings,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    let w_lay = sources.join("will/layouts");
    let m_lay = sources.join("mzmod/layouts");
    let j_lay = sources.join("jcy/layouts");

    // 1. _profilehd.json, _profilelv.json, controller/_profilelv.json
    if settings.ground_socket_eth_colors || settings.needs_jcy_profile_vars() {
        let mut prof = read_jsonc_file(&w_lay.join("_profilehd.json"))?;
        if !settings.ground_socket_eth_colors {
            if let Value::Object(ref mut map) = prof {
                let vanilla_gray = json!({"r": 105, "g": 105, "b": 105, "a": 255});
                map.insert("FontColorSocketed".to_string(), vanilla_gray.clone());
                map.insert("FontColorEthereal".to_string(), vanilla_gray);
            }
        }
        if settings.needs_jcy_profile_vars() {
            let j_prof = read_jsonc_file(&j_lay.join("_profilehd.json"))?;
            if let (Value::Object(ref mut dst), Value::Object(src_map)) = (&mut prof, j_prof) {
                for (k, v) in src_map {
                    if !dst.contains_key(&k) {
                        dst.insert(k, v);
                    }
                }
                // Make Knowledge Scroll / formula hover tooltips high-opacity dark obsidian with crisp gold border
                dst.insert(
                    "StandardToolTipStyle".to_string(),
                    json!({
                        "fontStyle": { "options": { "newlineHandling": "standard" } },
                        "backgroundColor": [0.0, 0.0, 0.0, 0.96],
                        "inGameBackgroundColor": [0.0, 0.0, 0.0, 0.95],
                        "drawBorder": true,
                        "borderColor": [0.55, 0.45, 0.25, 0.95]
                    }),
                );
                dst.insert(
                    "StandardLeftToolTipStyle".to_string(),
                    json!({
                        "fontStyle": {
                            "alignment": { "h": "left", "v": "center" },
                            "options": { "newlineHandling": "standard" }
                        },
                        "backgroundColor": [0.0, 0.0, 0.0, 0.96],
                        "inGameBackgroundColor": [0.0, 0.0, 0.0, 0.95],
                        "drawBorder": true,
                        "borderColor": [0.55, 0.45, 0.25, 0.95]
                    }),
                );
                dst.insert(
                    "MonstersinfoToolTipStyle".to_string(),
                    json!({
                        "fontStyle": {
                            "alignment": { "h": "left", "v": "center" },
                            "options": { "newlineHandling": "standard" }
                        },
                        "backgroundColor": [0.0, 0.0, 0.0, 0.96],
                        "inGameBackgroundColor": [0.0, 0.0, 0.0, 0.95],
                        "drawBorder": true,
                        "borderColor": [0.55, 0.45, 0.25, 0.95]
                    }),
                );
                if let Some(ts) = dst.get_mut("TooltipStyle").and_then(|v| v.as_object_mut()) {
                    ts.insert("backgroundColor".to_string(), json!([0.0, 0.0, 0.0, 0.94]));
                }
            }
        }
        out.insert("data/global/ui/layouts/_profilehd.json".to_string(), to_pretty_bytes(&prof)?);

        if settings.ground_socket_eth_colors {
            let lv = read_jsonc_file(&w_lay.join("_profilelv.json"))?;
            out.insert("data/global/ui/layouts/_profilelv.json".to_string(), to_pretty_bytes(&lv)?);
            let clv = read_jsonc_file(&w_lay.join("controller/_profilelv.json"))?;
            out.insert(
                "data/global/ui/layouts/controller/_profilelv.json".to_string(),
                to_pretty_bytes(&clv)?,
            );
        }
    }

    // 2. HUD panel (MzMod auto-open cube + dark health orb toggle + exp bar sprite)
    let need_mzmod_hud = settings.mini_cube_mode == MiniCubeMode::MzModAutoBottomRight
        || settings.mzmod_dark_health_orb;

    if need_mzmod_hud {
        let mut hud = read_jsonc_file(&m_lay.join("hudpanelhd.json"))?;
        let mut g_hud = read_jsonc_file(&m_lay.join("mzmodgameplayhudhd.json"))?;

        if !settings.mzmod_dark_health_orb {
            strip_health_ball_recolor(&mut hud);
            strip_health_ball_recolor(&mut g_hud);
        }

        if settings.mini_cube_mode == MiniCubeMode::MzModAutoBottomRight {
            out.insert("data/global/ui/layouts/hudpanelhd.json".to_string(), to_pretty_bytes(&hud)?);
            out.insert(
                "data/global/ui/layouts/mzmodgameplayhudhd.json".to_string(),
                to_pretty_bytes(&g_hud)?,
            );
            stage_single_file(
                &m_lay.join("mzmodcubestartuphd.json"),
                "data/global/ui/layouts/mzmodcubestartuphd.json",
                out,
            )?;
            stage_single_file(
                &m_lay.join("controller/hudpanelhd.json"),
                "data/global/ui/layouts/controller/hudpanelhd.json",
                out,
            )?;
            stage_single_file(
                &m_lay.join("controller/mzmodgameplayhudhd.json"),
                "data/global/ui/layouts/controller/mzmodgameplayhudhd.json",
                out,
            )?;
            for ext in ["sprite", "lowend.sprite"] {
                stage_single_file(
                    &sources.join(format!("mzmod/hud_sprites/data/hd/global/ui/panel/hud_02/minicubeicon.{}", ext)),
                    &format!("data/hd/global/ui/panel/hud_02/minicubeicon.{}", ext),
                    out,
                )?;
            }
        } else {
            // Only dark health orb enabled (without auto-open cube bootstrap)
            if let Some(children) = hud.get_mut("children").and_then(|v| v.as_array_mut()) {
                children.retain(|c| {
                    c.get("name").and_then(|x| x.as_str()) != Some("MzModStartMiniCubeBootstrap")
                });
            }
            out.insert("data/global/ui/layouts/hudpanelhd.json".to_string(), to_pretty_bytes(&hud)?);
        }
    }

    if settings.mzmod_exp_bar_ticks {
        for ext in ["sprite", "lowend.sprite"] {
            stage_single_file(
                &sources.join(format!("mzmod/hud_sprites/data/hd/global/ui/panel/hud_02/experience_bar.{}", ext)),
                &format!("data/hd/global/ui/panel/hud_02/experience_bar.{}", ext),
                out,
            )?;
        }
    }

    // 3. Mini Cube panel & cube grid sprite
    match settings.mini_cube_mode {
        MiniCubeMode::MzModAutoBottomRight => {
            // Persistent bottom-right cube: remove close (X) button; optionally place Knowledge Scroll button right above Transmute
            let mut cube = read_jsonc_file(&m_lay.join("horadriccubeminilayouthd.json"))?;
            if let Some(children) = cube.get_mut("children").and_then(|v| v.as_array_mut()) {
                children.retain(|c| c.get("name").and_then(|x| x.as_str()) != Some("close"));
                if settings.jcy_encyclopedia_panel {
                    children.push(json!({
                        "type": "ButtonWidget",
                        "name": "KQModKnowledgeButton",
                        "fields": {
                            "rect": { "x": -71.75, "y": 155, "scale": 0.9 },
                            "filename": "panel\\HUD_02\\QuestLog",
                            "hoveredFrame": 2,
                            "tooltipString": "@JcyKnowledge",
                            "onClickMessage": "PanelManager:TogglePanel:messagePanel"
                        }
                    }));
                }
            }
            out.insert(
                "data/global/ui/layouts/horadriccubeminilayouthd.json".to_string(),
                to_pretty_bytes(&cube)?,
            );
            stage_dir_into(&sources.join("will/cube_sprite"), out)?;
        }
        MiniCubeMode::WillRightManual => {
            let mut cube = read_jsonc_file(&w_lay.join("horadriccubeminilayouthd.json"))?;
            if settings.jcy_encyclopedia_panel {
                if let Some(children) = cube.get_mut("children").and_then(|v| v.as_array_mut()) {
                    children.push(json!({
                        "type": "ButtonWidget",
                        "name": "KQModKnowledgeButton",
                        "fields": {
                            "rect": { "x": 112, "y": 454, "scale": 0.8 },
                            "filename": "panel\\HUD_02\\QuestLog",
                            "hoveredFrame": 2,
                            "tooltipString": "@JcyKnowledge",
                            "onClickMessage": "PanelManager:TogglePanel:messagePanel"
                        }
                    }));
                }
            }
            out.insert(
                "data/global/ui/layouts/horadriccubeminilayouthd.json".to_string(),
                to_pretty_bytes(&cube)?,
            );
            let open_helper = json!({
                "type": "Panel",
                "name": "KQModOpenMiniCube",
                "fields": { "priority": 102 },
                "children": [
                    {
                        "type": "TimerWidget",
                        "name": "KQOpenMiniCube",
                        "fields": {
                            "time": 0.01,
                            "message": "PanelManager:OpenPanel:HoradricCubeMiniLayout"
                        }
                    },
                    {
                        "type": "TimerWidget",
                        "name": "KQCloseInventory",
                        "fields": {
                            "time": 0.04,
                            "message": "PlayerInventoryPanelMessage:Close"
                        }
                    },
                    {
                        "type": "TimerWidget",
                        "name": "KQUnloadOpenMiniCube",
                        "fields": {
                            "time": 0.06,
                            "message": "PanelManager:UnloadPanel:KQModOpenMiniCube"
                        }
                    }
                ]
            });
            out.insert(
                "data/global/ui/layouts/kqmodopenminicubehd.json".to_string(),
                to_pretty_bytes(&open_helper)?,
            );
            stage_dir_into(&sources.join("will/cube_sprite"), out)?;
        }
        MiniCubeMode::JcyLinkedInventory => {
            stage_single_file(&j_lay.join("JcyMiniCubehd.json"), "data/global/ui/layouts/jcyminicubehd.json", out)?;
            stage_single_file(&j_lay.join("JcyMiniCubeClosehd.json"), "data/global/ui/layouts/jcyminicubeclosehd.json", out)?;
        }
        MiniCubeMode::Off => {}
    }

    // 4. PlayerInventoryExpansionLayoutHD
    // Only use JCY's recessed-cube background when JcyLinkedInventory fills that left cube slot;
    // otherwise use vanilla PANEL\Inventory\Background (no empty cube hole!) and place the 6 formula icons cleanly left of the gold bar!
    let need_inv = matches!(
        settings.mini_cube_mode,
        MiniCubeMode::WillRightManual | MiniCubeMode::JcyLinkedInventory
    ) || settings.jcy_inventory_formulas;
    if need_inv {
        let use_jcy_recessed_bg =
            settings.jcy_inventory_formulas && settings.mini_cube_mode == MiniCubeMode::JcyLinkedInventory;

        let mut inv = if use_jcy_recessed_bg {
            read_jsonc_file(&j_lay.join("playerinventoryexpansionlayouthd.json"))?
        } else {
            read_jsonc_file(&w_lay.join("playerinventoryexpansionlayouthd.json"))?
        };
        if let Some(children) = inv.get_mut("children").and_then(|v| v.as_array_mut()) {
            // Strip any pre-existing cube buttons/timers so we attach only what's needed
            children.retain(|c| {
                let n = c.get("name").and_then(|x| x.as_str()).unwrap_or("");
                !matches!(
                    n,
                    "WillMiniCube"
                        | "MzModMiniCubeInventoryButton"
                        | "OpenJcyMiniCube"
                        | "UnloadJcyMiniCubeClose"
                        | "OpenJcyMiniCubeClose"
                )
            });

            match settings.mini_cube_mode {
                MiniCubeMode::MzModAutoBottomRight | MiniCubeMode::Off => {
                    // Persistent bottom-right cube needs no inventory toggle button
                }
                MiniCubeMode::WillRightManual => {
                    children.push(json!({
                        "type": "ButtonWidget",
                        "name": "WillMiniCube",
                        "fields": {
                            "rect": { "x": 1230, "y": 1050, "scale": 0.5 },
                            "filename": "Items\\Misc\\Quest\\Horadric_Cube",
                            "tooltipString": "Open Mini Cube",
                            "sound": "cursor_select_hd",
                            "onClickMessage": "PanelManager:OpenPanel:HoradricCubeMiniLayout"
                        }
                    }));
                }
                MiniCubeMode::JcyLinkedInventory => {
                    let jinv = read_jsonc_file(&j_lay.join("playerinventoryexpansionlayouthd.json"))?;
                    if let Some(j_children) = jinv.get("children").and_then(|v| v.as_array()) {
                        let mut prepend = Vec::new();
                        for jc in j_children {
                            let n = jc.get("name").and_then(|x| x.as_str()).unwrap_or("");
                            if matches!(n, "OpenJcyMiniCube" | "UnloadJcyMiniCubeClose" | "OpenJcyMiniCubeClose") {
                                prepend.push(jc.clone());
                            }
                        }
                        for p in prepend.into_iter().rev() {
                            children.insert(0, p);
                        }
                    }
                }
            }

            // On vanilla inventory background, dock JCY's 6 formula icons cleanly in 1 compact row to the RIGHT of the gold bar
            if settings.jcy_inventory_formulas && !use_jcy_recessed_bg {
                let jinv = read_jsonc_file(&j_lay.join("playerinventoryexpansionlayouthd.json"))?;
                if let Some(j_children) = jinv.get("children").and_then(|v| v.as_array()) {
                    if let Some(mut tooltip) = j_children
                        .iter()
                        .find(|jc| jc.get("name").and_then(|x| x.as_str()) == Some("tooltip"))
                        .cloned()
                    {
                        if let Some(f) = tooltip.get_mut("fields").and_then(|v| v.as_object_mut()) {
                            f.insert("rect".to_string(), json!({ "x": 774, "y": 1356 }));
                        }
                        if let Some(btns) = tooltip.get_mut("children").and_then(|v| v.as_array_mut()) {
                            for (idx, btn) in btns.iter_mut().enumerate() {
                                if let Some(bf) = btn.get_mut("fields").and_then(|v| v.as_object_mut()) {
                                    bf.insert(
                                        "rect".to_string(),
                                        json!({ "x": (idx as i64) * 50, "y": 0, "scale": 0.58 }),
                                    );
                                }
                            }
                        }
                        children.push(tooltip);
                    }
                }
            }
        }
        out.insert(
            "data/global/ui/layouts/playerinventoryexpansionlayouthd.json".to_string(),
            to_pretty_bytes(&inv)?,
        );
    }

    // 5. Monster Health Bar
    match settings.monster_health_bar {
        MonsterHealthBarMode::Vanilla => {}
        MonsterHealthBarMode::MzMod => {
            stage_single_file(
                &m_lay.join("hudmonsterhealthhd.json"),
                "data/global/ui/layouts/hudmonsterhealthhd.json",
                out,
            )?;
            stage_single_file(
                &m_lay.join("controller/hudmonsterhealthhd.json"),
                "data/global/ui/layouts/controller/hudmonsterhealthhd.json",
                out,
            )?;
        }
        MonsterHealthBarMode::Jcy1 => {
            stage_single_file(
                &sources.join("jcy/select/hudmonsterhealthhd.json.1"),
                "data/global/ui/layouts/hudmonsterhealthhd.json",
                out,
            )?;
        }
        MonsterHealthBarMode::Jcy2 => {
            stage_single_file(
                &sources.join("jcy/select/hudmonsterhealthhd.json.2"),
                "data/global/ui/layouts/hudmonsterhealthhd.json",
                out,
            )?;
        }
        MonsterHealthBarMode::Jcy3 => {
            stage_single_file(
                &sources.join("jcy/select/hudmonsterhealthhd.json.3"),
                "data/global/ui/layouts/hudmonsterhealthhd.json",
                out,
            )?;
        }
    }

    // 6. MzMod Hireables Panel & Custom Font
    if settings.mzmod_hireables_panel {
        stage_single_file(
            &m_lay.join("hireablespanelhd.json"),
            "data/global/ui/layouts/hireablespanelhd.json",
            out,
        )?;
    }
    if settings.mzmod_custom_font {
        stage_dir_into(&sources.join("mzmod/font"), out)?;
    }

    // 7. JCY Modular UI Panels (100% independently toggleable!)
    if settings.jcy_stash_9pages {
        stage_single_file(
            &j_lay.join("bankexpansionlayouthd.json"),
            "data/global/ui/layouts/bankexpansionlayouthd.json",
            out,
        )?;
        stage_single_file(
            &j_lay.join("panelborderspanelhd.json"),
            "data/global/ui/layouts/panelborderspanelhd.json",
            out,
        )?;
        for i in 1..=9 {
            stage_single_file(
                &j_lay.join(format!("JcyStashPage{}hd.json", i)),
                &format!("data/global/ui/layouts/jcystashpage{}hd.json", i),
                out,
            )?;
        }
    }

    if settings.jcy_merc_gear_table {
        stage_single_file(
            &j_lay.join("hirelinginventorypanelhd.json"),
            "data/global/ui/layouts/hirelinginventorypanelhd.json",
            out,
        )?;
    }

    if settings.jcy_encyclopedia_panel {
        for fn_name in [
            "messagepanelhd.json",
            "message1panelhd.json",
            "message2panelhd.json",
            "message3panelhd.json",
        ] {
            stage_single_file(
                &j_lay.join(fn_name),
                &format!("data/global/ui/layouts/{}", fn_name),
                out,
            )?;
        }
    }

    if settings.jcy_mini_buttons {
        let mut mb = read_jsonc_file(&j_lay.join("JcyMiniButtonshd.json"))?;
        if let Some(children) = mb.get_mut("children").and_then(|v| v.as_array_mut()) {
            // Keep Mini Cube persistent without extra cube button in MzModAutoBottomRight mode; hide stash button unless enabled
            children.retain(|c| {
                let n = c.get("name").and_then(|x| x.as_str()).unwrap_or("");
                if n == "stash" && !settings.jcy_mini_stash_button {
                    return false;
                }
                if n == "cube"
                    && matches!(
                        settings.mini_cube_mode,
                        MiniCubeMode::Off | MiniCubeMode::MzModAutoBottomRight
                    )
                {
                    return false;
                }
                if n == "knowledge" && !settings.jcy_encyclopedia_panel {
                    return false;
                }
                true
            });
            // Re-pack button X offsets cleanly with no blank gaps and wire cube target accurately
            for (idx, c) in children.iter_mut().enumerate() {
                let n = c.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
                if let Some(f) = c.get_mut("fields").and_then(|v| v.as_object_mut()) {
                    f.insert(
                        "rect".to_string(),
                        json!({ "x": (idx as f64) * 65.0, "y": 0, "scale": 0.8 }),
                    );
                    if n == "cube" {
                        let target_msg = match settings.mini_cube_mode {
                            MiniCubeMode::JcyLinkedInventory => "PanelManager:TogglePanel:JcyMiniCube",
                            _ => "PanelManager:OpenPanel:KQModOpenMiniCube",
                        };
                        f.insert("onClickMessage".to_string(), json!(target_msg));
                    }
                }
            }
        }
        out.insert("data/global/ui/layouts/jcyminibuttonshd.json".to_string(), to_pretty_bytes(&mb)?);
    }

    if settings.jcy_persistent_res_bar {
        stage_single_file(&j_lay.join("JcyCharacterReshd.json"), "data/global/ui/layouts/jcycharacterreshd.json", out)?;
        stage_single_file(&j_lay.join("JcyCharacterResOpenhd.json"), "data/global/ui/layouts/jcycharacterresopenhd.json", out)?;
        stage_single_file(&j_lay.join("characterstatspanelhd.json"), "data/global/ui/layouts/characterstatspanelhd.json", out)?;
    }

    // Place weapon-swap (I/II) and Alt (eye) status indicators at bottom-left so they NEVER overlap the bottom-right persistent Mini Cube!
    if settings.jcy_weapon_swap_indicator {
        let mut ws = read_jsonc_file(&j_lay.join("JcyWeaponSwaphd.json"))?;
        if let Some(f) = ws.get_mut("fields").and_then(|v| v.as_object_mut()) {
            f.insert("anchor".to_string(), json!({ "x": 0, "y": 1 }));
        }
        if let Some(children) = ws.get_mut("children").and_then(|v| v.as_array_mut()) {
            for c in children.iter_mut() {
                if let Some(f) = c.get_mut("fields").and_then(|v| v.as_object_mut()) {
                    f.insert("rect".to_string(), json!({ "x": 78, "y": -64, "scale": 1.4 }));
                }
            }
        }
        out.insert("data/global/ui/layouts/jcyweaponswaphd.json".to_string(), to_pretty_bytes(&ws)?);
    }

    if settings.jcy_alt_show_items_indicator {
        // Generate matching gothic-gold framed open-eye & closed-eye sprites from weapon_swap border
        let ws_bytes = fs::read(
            sources.join("jcy/ui_sprites/data/hd/global/ui/jcy/swap/weapon_swap.sprite"),
        )
        .unwrap_or_default();
        let eye_open = build_eye_sprite_bytes(&ws_bytes, true);
        let eye_closed = build_eye_sprite_bytes(&ws_bytes, false);
        for suffix in ["sprite", "lowend.sprite"] {
            out.insert(
                format!("data/hd/global/ui/jcy/swap/kqmod_eye_open.{}", suffix),
                eye_open.clone(),
            );
            out.insert(
                format!("data/hd/global/ui/jcy/swap/kqmod_eye_closed.{}", suffix),
                eye_closed.clone(),
            );
        }

        // Persistent base layer (priority -15): shows CLOSED eye whenever ShowItemsPanel is hidden
        let eye_base = json!({
            "type": "TooltipsPanel",
            "name": "KQModAltEyeBase",
            "fields": {
                "priority": -15,
                "anchor": { "x": 0, "y": 1 }
            },
            "children": [
                {
                    "type": "ImageWidget",
                    "name": "KQModAltEyeClosed",
                    "fields": {
                        "rect": { "x": 16, "y": -64, "scale": 1.4 },
                        "filename": "jcy\\swap\\kqmod_eye_closed"
                    }
                }
            ]
        });
        out.insert(
            "data/global/ui/layouts/kqmodalteyebasehd.json".to_string(),
            to_pretty_bytes(&eye_base)?,
        );

        // Active ShowItemsPanel layer (priority -10 > -15): draws opaque OPEN eye right on top when Alt Show Items is ON
        let mut alt = read_jsonc_file(&j_lay.join("showitemspanelhd.json"))?;
        if let Some(f) = alt.get_mut("fields").and_then(|v| v.as_object_mut()) {
            f.insert("anchor".to_string(), json!({ "x": 0, "y": 1 }));
        }
        if let Some(children) = alt.get_mut("children").and_then(|v| v.as_array_mut()) {
            for c in children.iter_mut() {
                if let Some(f) = c.get_mut("fields").and_then(|v| v.as_object_mut()) {
                    f.insert("rect".to_string(), json!({ "x": 16, "y": -64, "scale": 1.4 }));
                    f.insert("filename".to_string(), json!("jcy\\swap\\kqmod_eye_open"));
                }
            }
        }
        out.insert("data/global/ui/layouts/showitemspanelhd.json".to_string(), to_pretty_bytes(&alt)?);
    }

    if settings.jcy_party_extra {
        stage_single_file(&j_lay.join("JcyPartyExtrahd.json"), "data/global/ui/layouts/jcypartyextrahd.json", out)?;
        stage_single_file(&j_lay.join("JcyPartyExtraOpenhd.json"), "data/global/ui/layouts/jcypartyextraopenhd.json", out)?;
        stage_single_file(&j_lay.join("partypanelhd.json"), "data/global/ui/layouts/partypanelhd.json", out)?;
    }

    if settings.jcy_quick_remake_difficulty {
        stage_single_file(&j_lay.join("JcyRemakeHellGamehd.json"), "data/global/ui/layouts/jcyremakehellgamehd.json", out)?;
        // Strip JCY's instant-exit TimerWidget ("gotomain" -> PausePanelMessage:ExitGame) so ESC opens the normal Pause Menu!
        let mut pause = read_jsonc_file(&j_lay.join("pauselayoutgardenhd.json"))?;
        if let Some(children) = pause.get_mut("children").and_then(|v| v.as_array_mut()) {
            children.retain(|c| {
                let is_timer = c.get("type").and_then(|x| x.as_str()) == Some("TimerWidget");
                let msg = c
                    .get("fields")
                    .and_then(|f| f.get("message"))
                    .and_then(|m| m.as_str())
                    .unwrap_or("");
                !(is_timer && msg.contains("ExitGame"))
            });
        }
        out.insert(
            "data/global/ui/layouts/pauselayoutgardenhd.json".to_string(),
            to_pretty_bytes(&pause)?,
        );
        stage_single_file(&j_lay.join("mainmenupanelhd.json"), "data/global/ui/layouts/mainmenupanelhd.json", out)?;
    }

    // Dynamic hudwarningshd.json — ONLY keeps enabled JCY HUD timers (avoids spurious inventory close/conflicts)
    if settings.needs_jcy_hudwarnings() {
        stage_single_file(&j_lay.join("JcyHudWarningshd.json"), "data/global/ui/layouts/jcyhudwarningshd.json", out)?;
        let mut hw = read_jsonc_file(&j_lay.join("hudwarningshd.json"))?;
        if let Some(children) = hw.get_mut("children").and_then(|v| v.as_array_mut()) {
            children.retain(|c| {
                let n = c.get("name").and_then(|x| x.as_str()).unwrap_or("");
                match n {
                    "OpenJcyMiniButtons" => settings.jcy_mini_buttons,
                    "OpenJcyMiniHud" => false,
                    "OpenJcyMiniCube" => false,
                    "OpenJcyRes" => settings.jcy_persistent_res_bar,
                    "OpenJcyPartyExtra" => settings.jcy_party_extra,
                    "OpenJcyWeaponSwap" => settings.jcy_weapon_swap_indicator,
                    "CloseInventory" => settings.jcy_weapon_swap_indicator || settings.jcy_persistent_res_bar,
                    _ => true,
                }
            });
            if settings.jcy_alt_show_items_indicator {
                children.push(json!({
                    "type": "TimerWidget",
                    "name": "OpenKQModAltEyeBase",
                    "fields": {
                        "time": 0.0065,
                        "message": "PanelManager:OpenPanel:KQModAltEyeBase"
                    }
                }));
            }
        }
        out.insert("data/global/ui/layouts/hudwarningshd.json".to_string(), to_pretty_bytes(&hw)?);
    }

    // Copy JCY UI sprites when any JCY UI feature needs them
    if settings.needs_jcy_profile_vars() || settings.jcy_quick_remake_difficulty {
        stage_dir_into(&sources.join("jcy/ui_sprites"), out)?;
    }

    // 8. KQMod Main Menu Version Badge
    if settings.kqmod_main_menu_badge {
        let mut ribbon = read_jsonc_file(&w_lay.join("mainmenubuttonribbonhd.json"))?;
        if let Some(children) = ribbon.get_mut("children").and_then(|v| v.as_array_mut()) {
            for c in children.iter_mut() {
                if c.get("name").and_then(|x| x.as_str()) == Some("Ribbon") {
                    if let Some(rc) = c.get_mut("children").and_then(|v| v.as_array_mut()) {
                        for item in rc.iter_mut() {
                            if item.get("name").and_then(|x| x.as_str()) == Some("WillModInfo") {
                                if let Some(obj) = item.as_object_mut() {
                                    obj.insert("name".to_string(), json!("KQModInfo"));
                                    if let Some(f) = obj.get_mut("fields").and_then(|v| v.as_object_mut()) {
                                        f.insert("textString".to_string(), json!("KQMod v1.0"));
                                        f.insert("onClickMessage".to_string(), json!("PanelManager:OpenPanel:KQModInfo"));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        out.insert(
            "data/global/ui/layouts/mainmenubuttonribbonhd.json".to_string(),
            to_pretty_bytes(&ribbon)?,
        );

        let info_modal = json!({
            "type": "UKComplianceModal",
            "name": "KQModInfo",
            "fields": {
                "anchor": { "x": 0.5, "y": 0.5 },
                "isDismissable": false
            },
            "children": [
                {
                    "type": "NineTileImageWidget",
                    "name": "KQModInfoTile",
                    "fields": {
                        "rect": { "x": -775, "y": -350, "width": 1550, "height": 700 },
                        "filename": "PANEL/TooltipBorder/TooltipBorder",
                        "backgroundColor": [ 0.0, 0.0, 0.0, 0.85 ],
                        "tileScale": 1.0
                    },
                    "children": [
                        {
                            "type": "TextBoxWidget",
                            "name": "Title",
                            "fields": {
                                "rect": { "x": 0, "y": 0, "width": 1550, "height": 150 },
                                "style": {
                                    "fontColor": "$FontColorGoldYellow",
                                    "alignment": { "h": "center", "v": "center" },
                                    "options": { "lineWrap": true, "newlineHandling": "standard" },
                                    "pointSize": "$MediumLargeFontSize",
                                    "spacing": "$ReducedSpacing"
                                },
                                "text": "KQMod — Will + MzMod + JCY"
                            }
                        },
                        {
                            "type": "TextBoxWidget",
                            "name": "PromptParagraph1",
                            "fields": {
                                "rect": { "x": 50, "y": 140, "width": 1450, "height": 120 },
                                "style": "$StyleModalDialogDescription",
                                "text": "纯前端整合版（无需 -txt，支持 Tauri 细粒度控制器）"
                            }
                        },
                        {
                            "type": "TextBoxWidget",
                            "name": "PromptParagraph2",
                            "fields": {
                                "rect": { "x": 50, "y": 270, "width": 1450, "height": 120 },
                                "style": "$StyleModalDialogDescription",
                                "text": format!("Data Build: {}", settings.data_version_build)
                            }
                        },
                        {
                            "type": "TextBoxWidget",
                            "name": "PromptParagraph3",
                            "fields": {
                                "rect": { "x": 50, "y": 390, "width": 1450, "height": 120 },
                                "style": "$StyleModalDialogDescription",
                                "text": "启动参数：-mod KQMod（纯前端，无需 -txt）"
                            }
                        },
                        {
                            "type": "ButtonWidget",
                            "name": "Close",
                            "fields": {
                                "rect": { "x": 510, "y": 550 },
                                "filename": "Panel\\Modals\\ModalButton",
                                "focusIndicatorFilename": "Controller/HoverImages/ModalButton_NoGap_Hover",
                                "hoveredFrame": 3,
                                "onClickMessage": "PanelManager:ClosePanel:KQModInfo",
                                "textColor": "$LightButtonTextColor",
                                "text/style": "$StyleFEMultiLineButtonText",
                                "textString": "@close"
                            }
                        }
                    ]
                }
            ]
        });
        out.insert(
            "data/global/ui/layouts/kqmodinfohd.json".to_string(),
            to_pretty_bytes(&info_modal)?,
        );
    }

    Ok(())
}

fn is_upstairs_roomtile(rel: &str) -> bool {
    if !rel.starts_with("data/hd/roomtiles/") {
        return false;
    }
    let name = rel.rsplit('/').next().unwrap_or(rel);
    name.contains("_up")
        || name.contains("to_wilderness")
        || name.contains("to_town")
        || name.contains("to_cathedral")
        || name.contains("to_mesa")
}

/// Generate the full desired file map in memory for KQMod.mpq
pub fn build_file_map(
    sources_dir: &Path,
    settings: &KqModSettings,
) -> Result<(BTreeMap<String, Vec<u8>>, Vec<String>), String> {
    if !sources_dir.exists() {
        return Err(format!("素材目录不存在: {}", sources_dir.display()));
    }

    let mut out: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut needs_jcy_vfx = false;
    let mut needs_jcy_porory = false;

    // 0. modinfo.json & dataversionbuild.txt
    out.insert(
        "modinfo.json".to_string(),
        to_pretty_bytes(&json!({
            "name": "KQMod",
            "author": "KQMod (Will + MzMod + JCY)",
            "savepath": "../"
        }))?,
    );
    let build_ver = settings.data_version_build.trim();
    let build_ver = if build_ver.is_empty() { "95032" } else { build_ver };
    out.insert(
        "data/global/dataversionbuild.txt".to_string(),
        build_ver.as_bytes().to_vec(),
    );

    // 1. Synthesize all fine-grained localized strings
    synthesize_all_strings(sources_dir, settings, &mut out)?;

    // 2. CN uncensored icons & numbered rune icons
    if settings.will_cn_uncensor_icons {
        stage_dir_into(&sources_dir.join("will/uncensored_icons"), &mut out)?;
    }
    if settings.rune_numbered_icons {
        stage_dir_into(&sources_dir.join("will/rune_icons"), &mut out)?;
    }

    // 3. Drop beams (MzMod zero-false-positive + Will shards + JCY Uber Keys)
    if build_items_and_beams(sources_dir, settings, &mut out)? {
        needs_jcy_porory = true;
    }

    // 4. Guides: RoomTiles, Waypoints, Tal Rasha Tomb Symbols, Nihlathak, Quest Books, Presets, Cain
    let mzmod_guides = load_mzmod_guide_entities(sources_dir)?;
    match settings.entrances_mode {
        EntrancesMode::Off => {}
        EntrancesMode::Will37 => {
            stage_dir_into(&sources_dir.join("will/roomtiles"), &mut out)?;
        }
        EntrancesMode::MzMod54 => {
            stage_dir_unified_mzmod_vfx(&sources_dir.join("mzmod/roomtiles"), &mzmod_guides, &mut out)?;
        }
        EntrancesMode::MergedFull => {
            // Unify all JCY & MzMod entrance guides to MzMod's clean Horadric starlight style
            stage_dir_unified_mzmod_vfx(&sources_dir.join("jcy/roomtiles_extra"), &mzmod_guides, &mut out)?;
            stage_dir_unified_mzmod_vfx(&sources_dir.join("mzmod/roomtiles"), &mzmod_guides, &mut out)?;
            needs_jcy_vfx = true;
        }
    }
    if settings.entrances_mode != EntrancesMode::Off && !settings.highlight_upstairs_entrances {
        out.retain(|rel, _| !is_upstairs_roomtile(rel));
    } else if settings.highlight_upstairs_entrances && settings.entrances_mode != EntrancesMode::Off {
        // Ensure all up-stairs roomtiles are included with MzMod starlight guides if explicitly turned ON
        let mut up_map = BTreeMap::new();
        stage_dir_unified_mzmod_vfx(&sources_dir.join("jcy/roomtiles_extra"), &mzmod_guides, &mut up_map)?;
        for (rel, bytes) in up_map {
            if is_upstairs_roomtile(&rel) {
                out.entry(rel).or_insert(bytes);
            }
        }
    }
    if settings.mzmod_tomb_symbols {
        stage_dir_into(&sources_dir.join("mzmod/tomb_symbols"), &mut out)?;
    }
    match settings.waypoints_mode {
        WaypointsMode::Off => {}
        WaypointsMode::Will13 => {
            stage_dir_into(&sources_dir.join("will/waypoints"), &mut out)?;
        }
        WaypointsMode::MzMod15 => {
            stage_dir_into(&sources_dir.join("mzmod/waypoints"), &mut out)?;
        }
    }
    if settings.mzmod_nihlathak_guide {
        stage_dir_into(&sources_dir.join("mzmod/nihlathak"), &mut out)?;
    }
    if settings.horazon_journal_guide {
        stage_dir_into(&sources_dir.join("mzmod/arcane_tome"), &mut out)?;
    }
    if settings.mzmod_quest_book_glow {
        stage_dir_into(&sources_dir.join("mzmod/quest_books"), &mut out)?;
    }
    for (enabled, act) in [
        (settings.jcy_preset_act1, "act1"),
        (settings.jcy_preset_act2, "act2"),
        (settings.jcy_preset_act3, "act3"),
        (settings.jcy_preset_act4, "act4"),
        (settings.jcy_preset_act5, "expansion"),
    ] {
        if enabled {
            let mut preset_map = BTreeMap::new();
            stage_dir_unified_mzmod_vfx(
                &sources_dir.join(format!("jcy/preset_{}", act)),
                &mzmod_guides,
                &mut preset_map,
            )?;
            // Avoid double-stacking Canyon of the Magi WP 7-tomb compass when MzMod's waypoint_desert_valley is active
            if act == "act2" && settings.waypoints_mode == WaypointsMode::MzMod15 {
                preset_map.retain(|rel, _| !rel.ends_with("/kingwarp.json"));
            }
            // Avoid double-stacking Worldstone Keep down-stairs beacons when MzMod's act_5_baal_temple_down_l/r is already active
            if act == "expansion" && settings.entrances_mode != EntrancesMode::Off {
                preset_map.retain(|rel, _| {
                    let name = rel.rsplit('/').next().unwrap_or(rel);
                    !(name.starts_with("baal") && name.contains("down"))
                });
            }
            for (rel, bytes) in preset_map {
                out.insert(rel, bytes);
            }
        }
    }
    if settings.jcy_cain_aura {
        stage_dir_into(&sources_dir.join("jcy/cain_aura"), &mut out)?;
    }

    // 5. Environment, lighting, clickables, monsters
    if settings.will_player_light {
        stage_dir_into(&sources_dir.join("will/player_lights"), &mut out)?;
    }
    if settings.jcy_env_daylight_nofog {
        stage_dir_into(&sources_dir.join("jcy/env_vis"), &mut out)?;
    }
    if settings.jcy_remove_vignette {
        stage_dir_into(&sources_dir.join("jcy/remove_vignette"), &mut out)?;
    }
    if settings.jcy_act4_remove_lava {
        stage_dir_into(&sources_dir.join("jcy/act4_no_lava"), &mut out)?;
    }
    if settings.will_clickable_chests {
        stage_dir_into(&sources_dir.join("will/objects_chests"), &mut out)?;
    }
    if settings.will_clickable_racks {
        stage_dir_into(&sources_dir.join("will/objects_racks"), &mut out)?;
    }
    if settings.will_clickable_caskets_corpses {
        stage_dir_into(&sources_dir.join("will/objects_caskets_corpses"), &mut out)?;
    }
    if settings.will_clickable_destructibles_misc {
        stage_dir_into(&sources_dir.join("will/objects_destructibles_misc"), &mut out)?;
    }
    if build_enemies(sources_dir, settings, &mut out)? {
        needs_jcy_vfx = true;
    }

    // 6. Eye care & skill VFX
    if build_missiles_and_eyecare(sources_dir, settings, &mut out)? {
        needs_jcy_vfx = true;
    }

    // 7. Native Buff Visual Monitors (no -txt)
    if build_buff_overlays(sources_dir, settings, &mut out)? {
        needs_jcy_vfx = true;
    }

    // Copy shared JCY vfx/vfx2 and porory dependencies only when needed
    if needs_jcy_vfx {
        stage_dir_into(&sources_dir.join("jcy/vfx"), &mut out)?;
    }
    // Synthesize crisp floating BC3 .texture labels for all enabled Buff overlays missing from JCY
    generate_missing_buff_textures(settings, &mut out);
    if needs_jcy_porory {
        stage_dir_into(&sources_dir.join("jcy/porory"), &mut out)?;
    }

    // 8. UI, Mini Cube, HUD, Tools, Skip Videos (preserve title-screen logoanim/logoloop!)
    if settings.jcy_skip_intro_videos {
        let mut vid_map = BTreeMap::new();
        stage_dir_into(&sources_dir.join("jcy/skip_videos"), &mut vid_map)?;
        for (rel, bytes) in vid_map {
            if rel.ends_with("/logoanim.webm")
                || rel.ends_with("/logoloop.webm")
                || rel.ends_with("/logoanim.flac")
            {
                continue;
            }
            out.insert(rel, bytes);
        }
    }
    build_ui_and_hud(sources_dir, settings, &mut out)?;

    if settings.will_player_light && settings.jcy_env_daylight_nofog {
        warnings.push("同时开启了「Will 角色照明」和「JCY 全图去雾提亮」，画面会非常明亮；如觉得过亮可二选一。".to_string());
    }

    Ok((out, warnings))
}

fn remove_empty_dirs(root: &Path, dir: &Path) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                remove_empty_dirs(root, &p);
            }
        }
    }
    if dir != root {
        let _ = fs::remove_dir(dir);
    }
}

pub fn load_persisted_config(mod_root: &Path) -> PersistedConfig {
    let cfg_path = mod_root.join("kqmod-settings.json");
    if let Ok(raw) = fs::read_to_string(&cfg_path) {
        if let Ok(parsed) = serde_json::from_str::<PersistedConfig>(&raw) {
            return parsed;
        }
    }
    PersistedConfig::default()
}

pub fn apply_settings_to_disk(
    mod_root: &Path,
    settings: &KqModSettings,
) -> Result<ApplyReport, String> {
    apply_settings_with_sources(mod_root, &mod_root.join("sources"), settings)
}

pub fn apply_settings_with_sources(
    mod_root: &Path,
    sources_dir: &Path,
    settings: &KqModSettings,
) -> Result<ApplyReport, String> {
    let start = Instant::now();
    let mpq_dir = mod_root.join("KQMod.mpq");
    fs::create_dir_all(&mpq_dir)
        .map_err(|e| format!("创建 {} 失败: {}", mpq_dir.display(), e))?;

    let prev = load_persisted_config(mod_root);
    let (desired, warnings) = build_file_map(sources_dir, settings)?;

    let mut written = 0usize;
    let mut unchanged = 0usize;
    let mut removed = 0usize;
    let mut new_manifest: BTreeMap<String, String> = BTreeMap::new();

    // Write new or modified files
    for (rel, bytes) in &desired {
        let hash = sha256_hex(bytes);
        let dst = mpq_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
        let is_same = prev.managed_files.get(rel) == Some(&hash) && dst.exists();
        if is_same {
            unchanged += 1;
        } else {
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("创建目录 {} 失败: {}", parent.display(), e))?;
            }
            fs::write(&dst, bytes)
                .map_err(|e| format!("写入 {} 失败: {}", dst.display(), e))?;
            written += 1;
        }
        new_manifest.insert(rel.clone(), hash);
    }

    // Remove obsolete managed files
    for old_rel in prev.managed_files.keys() {
        if !desired.contains_key(old_rel) {
            let old_path = mpq_dir.join(old_rel.replace('/', std::path::MAIN_SEPARATOR_STR));
            if old_path.exists() {
                let _ = fs::remove_file(&old_path);
                removed += 1;
            }
        }
    }
    remove_empty_dirs(&mpq_dir, &mpq_dir);

    // Persist kqmod-settings.json
    let persisted = PersistedConfig {
        format: 1,
        settings: settings.clone(),
        managed_files: new_manifest,
    };
    let cfg_bytes = serde_json::to_vec_pretty(&persisted)
        .map_err(|e| format!("保存配置失败: {}", e))?;
    fs::write(mod_root.join("kqmod-settings.json"), cfg_bytes)
        .map_err(|e| format!("写入 kqmod-settings.json 失败: {}", e))?;

    Ok(ApplyReport {
        written,
        unchanged,
        removed,
        total_managed: desired.len(),
        duration_ms: start.elapsed().as_millis() as u64,
        mpq_path: mpq_dir.to_string_lossy().to_string(),
        warnings,
    })
}

/// Automatically locate KQMod root directory (contains `sources/`)
pub fn resolve_mod_root() -> Result<PathBuf, String> {
    if let Ok(env_dir) = std::env::var("KQMOD_ROOT") {
        let p = PathBuf::from(env_dir);
        if p.join("sources").exists() {
            return Ok(p);
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        let mut cur = exe.parent();
        for _ in 0..6 {
            if let Some(d) = cur {
                candidates.push(d.to_path_buf());
                cur = d.parent();
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let mut cur = Some(cwd.as_path());
        for _ in 0..5 {
            if let Some(d) = cur {
                candidates.push(d.to_path_buf());
                candidates.push(d.join("KQMod"));
                cur = d.parent();
            }
        }
    }
    for c in candidates {
        if c.join("sources").exists() {
            return Ok(c);
        }
    }
    Err("未能定位 KQMod/sources 目录，请先运行 python scripts/stage_sources.py 或确保控制器位于 mods/KQMod 目录内".to_string())
}

/// Detect local D2R client build number (e.g. "95032") from `../../.build.info`
pub fn detect_d2r_build_version(mod_root: &Path) -> Result<String, String> {
    let mut cur = mod_root.parent();
    for _ in 0..3 {
        if let Some(dir) = cur {
            let bi = dir.join(".build.info");
            if bi.exists() {
                let raw = fs::read_to_string(&bi)
                    .map_err(|e| format!("读取 .build.info 失败: {}", e))?;
                let mut lines = raw.lines();
                let header = lines.next().unwrap_or("");
                let ver_col = header
                    .split('|')
                    .position(|c| c.starts_with("Version!"));
                if let (Some(idx), Some(row)) = (ver_col, lines.next()) {
                    if let Some(ver) = row.split('|').nth(idx) {
                        if let Some(build) = ver.trim().rsplit('.').next() {
                            if !build.is_empty() && build.chars().all(|c| c.is_ascii_digit()) {
                                return Ok(build.to_string());
                            }
                        }
                    }
                }
            }
            cur = dir.parent();
        }
    }
    Err("未在游戏根目录找到 .build.info，请手动填写版本号".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn real_sources_root() -> PathBuf {
        resolve_mod_root()
            .expect("resolve_mod_root failed; run python scripts/stage_sources.py first")
            .join("sources")
    }

    #[test]
    fn test_all_presets_produce_valid_json_and_zero_excel() {
        let sources = real_sources_root();
        assert!(sources.exists(), "sources dir must exist");

        for preset in ["recommended", "full_power", "will_enhanced", "minimal_uncensor"] {
            let settings = KqModSettings::by_preset_name(preset).unwrap();
            let (map, _warnings) = build_file_map(&sources, &settings).unwrap();
            assert!(map.contains_key("modinfo.json"));
            assert!(map.contains_key("data/global/dataversionbuild.txt"));

            for (path, bytes) in &map {
                // Guarantee pure -mod (no -txt excel files ever emitted)
                assert!(
                    !path.starts_with("data/global/excel/"),
                    "Excel file must never be emitted: {}",
                    path
                );
                // Guarantee every emitted .json file is valid JSON/JSONC (and strict JSON for strings & modinfo)
                if path.ends_with(".json") {
                    let s = std::str::from_utf8(bytes)
                        .unwrap_or_else(|e| panic!("{} ({}) invalid utf8: {}", preset, path, e))
                        .trim_start_matches('\u{feff}');
                    if path.starts_with("data/local/lng/strings/") || path == "modinfo.json" {
                        serde_json::from_str::<Value>(s).unwrap_or_else(|e| {
                            panic!("preset={} file={} invalid strict JSON: {}", preset, path, e)
                        });
                    } else {
                        parse_jsonc(s).unwrap_or_else(|e| {
                            panic!("preset={} file={} invalid JSONC: {}", preset, path, e)
                        });
                    }
                }
            }
        }
    }

    #[test]
    fn test_zero_false_positive_jewel_and_string_toggles() {
        let sources = real_sources_root();
        let mut s = KqModSettings::preset_recommended();
        s.beam_jewel = true;
        s.jcy_item_commentary = true;
        s.mzmod_english_names = true;
        s.will_cn_uncensor_text = true;
        let (map, _) = build_file_map(&sources, &s).unwrap();

        // Jewel uses mzmod_jewel, NEVER overwrites perfect_diamond.json!
        assert!(map.contains_key("data/hd/items/misc/gem/mzmod_jewel.json"));
        assert!(!map.contains_key("data/hd/items/misc/gem/perfect_diamond.json"));

        // Verify Harlequin Crest has Will MAX, MzMod English name, AND JCY commentary!
        let item_names_str = std::str::from_utf8(&map["data/local/lng/strings/item-names.json"])
            .unwrap()
            .trim_start_matches('\u{feff}');
        let arr: Vec<Value> = serde_json::from_str(item_names_str).unwrap();
        let shako = arr.iter().find(|x| x["Key"] == "Harlequin Crest").unwrap();
        let shako_cn = shako["zhCN"].as_str().unwrap();
        assert!(shako_cn.contains("谐角之冠"), "missing CN name: {}", shako_cn);
        assert!(shako_cn.contains("Harlequin Crest"), "missing EN name: {}", shako_cn);
        assert!(shako_cn.contains("[MAX:防御141]"), "missing MAX: {}", shako_cn);
        assert!(shako_cn.contains("俗称军帽"), "missing JCY commentary: {}", shako_cn);

        // Toggle commentary & English names OFF and verify clean removal!
        s.jcy_item_commentary = false;
        s.mzmod_english_names = false;
        let (map2, _) = build_file_map(&sources, &s).unwrap();
        let arr2: Vec<Value> = serde_json::from_str(
            std::str::from_utf8(&map2["data/local/lng/strings/item-names.json"])
                .unwrap()
                .trim_start_matches('\u{feff}'),
        )
        .unwrap();
        let shako2 = arr2.iter().find(|x| x["Key"] == "Harlequin Crest").unwrap();
        let shako2_cn = shako2["zhCN"].as_str().unwrap();
        assert!(!shako2_cn.contains("Harlequin Crest"));
        assert!(!shako2_cn.contains("俗称军帽"));
        assert!(shako2_cn.contains("[MAX:防御141]"));
    }

    #[test]
    fn test_manifest_pruning_on_toggle_off() {
        let tmp = tempdir().unwrap();
        let sources = real_sources_root();

        let full = KqModSettings::preset_full_power();
        let r1 = apply_settings_with_sources(tmp.path(), &sources, &full).unwrap();
        assert!(r1.written > 500);
        assert!(tmp.path().join("KQMod.mpq/data/hd/ui/fonts/arfangxinshuh7c95b5_eb_t.ttf").exists());

        let min = KqModSettings::preset_minimal_uncensor();
        let r2 = apply_settings_with_sources(tmp.path(), &sources, &min).unwrap();
        assert!(r2.removed > 400);
        assert!(!tmp.path().join("KQMod.mpq/data/hd/ui/fonts/arfangxinshuh7c95b5_eb_t.ttf").exists());
    }

    #[test]
    fn test_enum_serde_matches_typescript_contract() {
        use crate::config::SuperiorStyle;
        assert_eq!(serde_json::to_value(SuperiorStyle::WillPurplePostfix).unwrap(), "will_purple_postfix");
        assert_eq!(serde_json::to_value(SuperiorStyle::MzModBracket).unwrap(), "mz_mod_bracket");
        assert_eq!(serde_json::to_value(EntrancesMode::MzMod54).unwrap(), "mz_mod54");
        assert_eq!(serde_json::to_value(EntrancesMode::MergedFull).unwrap(), "merged_full");
        assert_eq!(serde_json::to_value(WaypointsMode::MzMod15).unwrap(), "mz_mod15");
        assert_eq!(serde_json::to_value(AssassinEyeCareMode::MzModSoft).unwrap(), "mz_mod_soft");
        assert_eq!(serde_json::to_value(MiniCubeMode::MzModAutoBottomRight).unwrap(), "mz_mod_auto_bottom_right");
        assert_eq!(serde_json::to_value(MonsterHealthBarMode::MzMod).unwrap(), "mz_mod");
    }

    #[test]
    fn test_default_has_no_cn_uncensor_and_matches_local_client_build() {
        let mod_root = resolve_mod_root().unwrap();
        if let Ok(build) = detect_d2r_build_version(&mod_root) {
            assert!(!build.is_empty() && build.chars().all(|c| c.is_ascii_digit()));
        }

        let s = KqModSettings::preset_recommended();
        assert!(!s.will_cn_uncensor_text);
        assert!(!s.will_cn_uncensor_icons);
        assert_eq!(s.data_version_build, "95032");

        let (map, _) = build_file_map(&real_sources_root(), &s).unwrap();
        assert!(!map.contains_key("data/local/lng/strings/chinese-overlay.json"));
        assert!(!map.contains_key("data/local/lng/strings/objects.json"));
        assert!(!map.contains_key("data/local/lng/strings/skills.json"));
        assert!(!map.contains_key("data/hd/global/ui/items/armor/helmet/bone_helm.sprite"));
        assert_eq!(
            std::str::from_utf8(&map["data/global/dataversionbuild.txt"]).unwrap(),
            "95032"
        );
    }

    #[test]
    fn test_ui_bugfixes_stash_minicube_esc_and_title_logo() {
        let s = KqModSettings::preset_recommended();
        let (map, _) = build_file_map(&real_sources_root(), &s).unwrap();

        // 1. Stash uses native D2R 3.4 layout by default (no misaligned bankexpansionlayouthd)
        assert!(!map.contains_key("data/global/ui/layouts/bankexpansionlayouthd.json"));

        // 1b. In MzModAutoBottomRight mode, inventory uses clean vanilla background (no empty cube hole!)
        //     with JCY's 6 formula buttons neatly docked in 1 row to the RIGHT of the gold bar
        let inv: Value = serde_json::from_slice(&map["data/global/ui/layouts/playerinventoryexpansionlayouthd.json"]).unwrap();
        let inv_children = inv["children"].as_array().unwrap();
        let bg = inv_children.iter().find(|c| c["name"] == "background").unwrap();
        assert_eq!(bg["fields"]["filename"], "PANEL\\Inventory\\Background");
        let tip = inv_children.iter().find(|c| c["name"] == "tooltip").unwrap();
        assert_eq!(tip["fields"]["rect"]["x"], 774);
        assert_eq!(tip["fields"]["rect"]["y"], 1356);
        assert_eq!(tip["children"].as_array().unwrap().len(), 6);

        // 1c. Up-stairs highlights are OFF by default; all remaining JCY presets have zero Porory contour rings
        assert!(map.keys().all(|k| !k.contains("porory")));
        assert!(map.keys().all(|k| !is_upstairs_roomtile(k)));
        assert!(!map.contains_key("data/hd/roomtiles/act_3_mephisto_up_l.json"));
        assert!(!map.contains_key("data/hd/roomtiles/act_1_cave_up.json"));
        assert!(map.contains_key("data/hd/roomtiles/act_3_mephisto_down_l.json"));
        let border_p = std::str::from_utf8(&map["data/hd/env/preset/act1/outdoors/bord1o.json"]).unwrap();
        assert!(!border_p.contains("porory"));
        assert!(border_p.contains("fx_horadric_light.particles"));
        // Redundant Canyon of the Magi WP compass (kingwarp) is deduplicated when MzMod's waypoint_desert_valley is active
        assert!(!map.contains_key("data/hd/env/preset/act2/outdoors/kingwarp.json"));
        assert!(map.contains_key("data/hd/objects/waypoint_portals/waypoint_desert_valley.json"));
        // Redundant Baal downstairs preset beacons are deduplicated when MzMod roomtiles are active
        assert!(!map.contains_key("data/hd/env/preset/expansion/baallair/baaledown01.json"));
        assert!(map.contains_key("data/hd/roomtiles/act_5_baal_temple_down_l.json"));
        // Graveyard crypt floor hatch was unified from FX_light_beams_missiles cross -> 28-ray MzMod horadric starlight
        let crypt1 = std::str::from_utf8(&map["data/hd/roomtiles/act_1_graveyard_to_crypt_1.json"]).unwrap();
        assert!(crypt1.contains("kqmod_unified_guide_0"));
        assert!(crypt1.contains("fx_horadric_light.particles"));
        assert!(!crypt1.contains("FX_light_beams_missiles"));
        // All JCY preset & MzMod roomtile guide VFX are 100% unified to MzMod's clean fx_horadric_light.particles
        for (rel, bytes) in &map {
            if rel.starts_with("data/hd/roomtiles/") || rel.starts_with("data/hd/env/preset/") {
                let low = std::str::from_utf8(bytes).unwrap().to_ascii_lowercase();
                assert!(!low.contains("fx_horadric_light_wp.particles"), "legacy WP particle left in {}", rel);
                assert!(!low.contains("light_thin.particles"), "legacy light_thin left in {}", rel);
                assert!(!low.contains("fx_light_beams_missiles.particles"), "mismatched beam left in {}", rel);
            }
        }
        let shrine_ov = std::str::from_utf8(&map["data/hd/overlays/common/shrine_experience.json"]).unwrap();
        assert!(!shrine_ov.contains("porory"));
        assert!(shrine_ov.contains("fx_horadric_light.particles"));
        assert!(!map.contains_key("data/hd/overlays/common/shrine_stamina.json"));
        assert!(map.contains_key("data/hd/character/npc/cain1.json"));

        // When highlight_upstairs_entrances is turned ON, up-stairs use MzMod's clean Horadric starlight guides
        let mut s_up = s.clone();
        s_up.highlight_upstairs_entrances = true;
        let (map_up, _) = build_file_map(&real_sources_root(), &s_up).unwrap();
        let up_rt = std::str::from_utf8(&map_up["data/hd/roomtiles/act_3_mephisto_up_l.json"]).unwrap();
        assert!(!up_rt.contains("porory"));
        assert!(up_rt.contains("fx_horadric_light.particles"));

        // 2. Mini Cube is permanently docked bottom-right: no close (X) button, no floating 4-button bar,
        //    and Knowledge Scroll button sits right above the Transmute button
        let cube: Value = serde_json::from_slice(&map["data/global/ui/layouts/horadriccubeminilayouthd.json"]).unwrap();
        assert_eq!(cube["fields"]["priority"], 10);
        let cube_children = cube["children"].as_array().unwrap();
        assert!(cube_children.iter().all(|c| c["name"] != "close"));
        let know = cube_children.iter().find(|c| c["name"] == "KQModKnowledgeButton").unwrap();
        assert_eq!(know["fields"]["onClickMessage"], "PanelManager:TogglePanel:messagePanel");
        assert_eq!(know["fields"]["rect"]["y"], 155);
        let prof: Value = serde_json::from_slice(&map["data/global/ui/layouts/_profilehd.json"]).unwrap();
        assert_eq!(prof["StandardToolTipStyle"]["backgroundColor"][3], 0.96);
        assert_eq!(prof["StandardLeftToolTipStyle"]["backgroundColor"][3], 0.96);
        assert!(inv_children.iter().all(|c| c["name"] != "MzModMiniCubeInventoryButton"));
        assert!(!map.contains_key("data/global/ui/layouts/jcyminibuttonshd.json"));

        // 2b. Bottom-left Eye (closed base + open overlay sprites) & WeaponSwap (I/II) are ON by default
        assert!(map.contains_key("data/global/ui/layouts/kqmodalteyebasehd.json"));
        let eye_open = &map["data/hd/global/ui/jcy/swap/kqmod_eye_open.sprite"];
        let eye_closed = &map["data/hd/global/ui/jcy/swap/kqmod_eye_closed.sprite"];
        assert_eq!(&eye_open[0..4], b"SpA1");
        assert_eq!(eye_open.len(), 40 + 41 * 40 * 4);
        assert_eq!(&eye_closed[0..4], b"SpA1");
        assert_eq!(eye_closed.len(), 40 + 41 * 40 * 4);
        let alt: Value = serde_json::from_slice(&map["data/global/ui/layouts/showitemspanelhd.json"]).unwrap();
        assert_eq!(alt["fields"]["anchor"]["x"], 0);
        assert_eq!(alt["fields"]["anchor"]["y"], 1);
        let ws: Value = serde_json::from_slice(&map["data/global/ui/layouts/jcyweaponswaphd.json"]).unwrap();
        assert_eq!(ws["fields"]["anchor"]["x"], 0);
        assert_eq!(ws["fields"]["anchor"]["y"], 1);

        // 3. ESC Pause Menu NEVER has an auto-exit TimerWidget
        let pause: Value = serde_json::from_slice(&map["data/global/ui/layouts/pauselayoutgardenhd.json"]).unwrap();
        let has_exit_timer = pause["children"].as_array().unwrap().iter().any(|c| {
            c["type"] == "TimerWidget"
                && c["fields"]["message"].as_str().unwrap_or("").contains("ExitGame")
        });
        assert!(!has_exit_timer, "Pause menu must not auto-exit on ESC");

        // 4. Title screen D2R logo animations are preserved when skip_intro_videos is ON
        assert!(!map.contains_key("data/hd/global/video/logoanim.webm"));
        assert!(!map.contains_key("data/hd/global/video/logoloop.webm"));
        assert!(!map.contains_key("data/hd/local/video/logoanim.flac"));
        assert!(map.contains_key("data/hd/global/video/blizzardlogos.webm"));

        // 5. All Sorceress/Assassin/Necro/Druid/Warlock Buff indicator textures are sharp 512x512 BC3 D2R .texture files
        //    and their overlay 3D positions are aligned above the character's head (y=103.0 matching BO/BC/Shout)
        for rel in [
            "data/hd/vfx2/textures/sorceress/frozen_armor.texture",
            "data/hd/vfx2/textures/sorceress/shiver_armor.texture",
            "data/hd/vfx2/textures/sorceress/chilling_armor.texture",
            "data/hd/vfx2/textures/sorceress/energy_shield.texture",
            "data/hd/vfx2/textures/sorceress/enchant.texture",
            "data/hd/vfx2/textures/sorceress/thunder_storm.texture",
            "data/hd/vfx2/textures/assassin/fade.texture",
            "data/hd/vfx2/textures/necro/bone_armor.texture",
            "data/hd/vfx2/textures/druid/cyclone_armor.texture",
            "data/hd/vfx2/textures/warlock/psychic_ward.texture",
        ] {
            let tex = map.get(rel).unwrap_or_else(|| panic!("Missing buff texture: {}", rel));
            assert_eq!(&tex[0..4], &0x2845_443Cu32.to_le_bytes());
            assert_eq!(u16::from_le_bytes([tex[4], tex[5]]), 61);
            // 512x512 with 8 mips: 36 + 8*8 + (262144+65536+16384+4096+1024+256+64+16) = 349620 bytes
            assert_eq!(tex.len(), 349620);
        }
        let fa_ov: Value = serde_json::from_slice(&map["data/hd/overlays/sorceress/frozenarmor.json"]).unwrap();
        let fa_vfx_ent = fa_ov["entities"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e.to_string().contains("frozen_armor.particles"))
            .unwrap();
        let fa_tr = fa_vfx_ent["components"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["type"] == "TransformDefinitionComponent")
            .unwrap();
        assert_eq!(fa_tr["position"]["y"], 103.0);
        assert_eq!(fa_tr["position"]["x"], 123.75);
        assert_eq!(fa_tr["position"]["z"], 128.25);
    }
}

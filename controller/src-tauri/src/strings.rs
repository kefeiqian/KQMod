use crate::config::{KqModSettings, SuperiorStyle};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

fn read_json_value(path: &Path) -> Result<Value, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("读取 {} 失败: {}", path.display(), e))?;
    let trimmed = raw.trim_start_matches('\u{feff}');
    serde_json::from_str(trimmed)
        .map_err(|e| format!("解析 JSON {} 失败: {}", path.display(), e))
}

fn load_string_array(path: &Path) -> Result<Vec<Value>, String> {
    match read_json_value(path)? {
        Value::Array(arr) => Ok(arr),
        _ => Err(format!("{} 不是字符串数组 JSON", path.display())),
    }
}

fn index_by_key(arr: &[Value]) -> HashMap<String, &Value> {
    let mut map = HashMap::with_capacity(arr.len());
    for item in arr {
        if let Some(k) = item.get("Key").and_then(|v| v.as_str()) {
            map.insert(k.to_string(), item);
        }
    }
    map
}

fn get_str<'a>(v: &'a Value, field: &str) -> &'a str {
    v.get(field).and_then(|x| x.as_str()).unwrap_or("")
}

fn set_str(v: &mut Value, field: &str, s: String) {
    if let Value::Object(map) = v {
        map.insert(field.to_string(), Value::String(s));
    }
}

fn serialize_string_array(arr: &[Value]) -> Result<Vec<u8>, String> {
    let mut out = vec![0xEF, 0xBB, 0xBF]; // UTF-8 BOM matching D2R string files
    let json = serde_json::to_string_pretty(arr).map_err(|e| format!("序列化字符串失败: {}", e))?;
    out.extend_from_slice(json.as_bytes());
    Ok(out)
}

/// Extract leading `[MAX:...]` line from Will's string (including optional color prefix)
fn extract_max_prefix(will_s: &str) -> Option<&str> {
    if !will_s.contains("[MAX:") {
        return None;
    }
    let idx = will_s.find('\n')?;
    Some(&will_s[..idx])
}

/// Parse Will's base item string into (base_name, has_star, tier, weight, sockets_def)
struct BaseParts {
    name: String,
    has_star: bool,
    tier: String,        // "普" | "扩" | "精" | "擴"
    weight: String,      // "轻" | "中" | "重" | "輕"
    sockets_def: String, // "[底34孔:524/E786]"
}

fn parse_will_base(s: &str) -> Option<BaseParts> {
    let pipe = s.find('|')?;
    let left = &s[..pipe];
    let right = &s[pipe + 1..];

    let (has_star, name) = if left.starts_with('★') && left.ends_with('★') && left.chars().count() >= 3 {
        let inner = left.trim_start_matches('★').trim_end_matches('★');
        (true, inner.to_string())
    } else {
        (false, left.to_string())
    };

    let (tw_part, sockets_def) = if let Some(b_idx) = right.find('[') {
        (&right[..b_idx], right[b_idx..].to_string())
    } else {
        (right, String::new())
    };

    let mut chars = tw_part.chars();
    let tier = chars.next().map(|c| c.to_string()).unwrap_or_default();
    let weight: String = chars.collect();

    Some(BaseParts {
        name,
        has_star,
        tier,
        weight,
        sockets_def,
    })
}

fn is_short_misc_key(k: &str) -> bool {
    matches!(
        k,
        "gpl"
            | "opl"
            | "gpm"
            | "opm"
            | "gps"
            | "ops"
            | "tsc"
            | "isc"
            | "vps"
            | "yps"
            | "rvs"
            | "rvl"
            | "wms"
            | "hp1"
            | "hp2"
            | "hp3"
            | "hp4"
            | "hp5"
            | "mp1"
            | "mp2"
            | "mp3"
            | "mp4"
            | "mp5"
    )
}

fn is_rune_key(k: &str) -> Option<(usize, bool)> {
    // Matches r01..r33 and r01L..r33L
    if !k.starts_with('r') {
        return None;
    }
    let rest = &k[1..];
    let (digits, is_short) = if let Some(d) = rest.strip_suffix('L') {
        (d, true)
    } else {
        (rest, false)
    };
    if digits.len() == 2 && digits.chars().all(|c| c.is_ascii_digit()) {
        let n: usize = digits.parse().ok()?;
        if (1..=33).contains(&n) {
            return Some((n, is_short));
        }
    }
    None
}

fn get_jcy_mark<'a>(meta: &'a Value, key: &str, lang: &str) -> Option<&'a str> {
    let s = meta.get(key)?.get(lang)?.get("mark")?.as_str()?;
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

/// Detect whether MzMod adds an English name line above this unique/set item, and return its color code (e.g. "ÿc4" or "ÿc2")
fn mzmod_english_color(mz_tw: &str, en_us: &str) -> Option<&'static str> {
    if en_us.is_empty() || !mz_tw.contains(en_us) {
        return None;
    }
    // MzMod uses ÿc2 for set items and ÿc4 for unique items
    if mz_tw.contains(&format!("ÿc2{}", en_us)) {
        Some("ÿc2")
    } else if mz_tw.contains(&format!("ÿc4{}", en_us)) {
        Some("ÿc4")
    } else {
        None
    }
}

pub fn synthesize_all_strings(
    sources_dir: &Path,
    settings: &KqModSettings,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    let s_van = sources_dir.join("strings").join("vanilla");
    let s_will = sources_dir.join("strings").join("will");
    let s_mz = sources_dir.join("strings").join("mzmod");
    let s_jcy = sources_dir.join("strings").join("jcy");
    let s_meta = sources_dir.join("strings").join("jcy_meta");

    // 1. item-names.json
    {
        let mut van_arr = load_string_array(&s_van.join("item-names.json"))?;
        let will_arr = load_string_array(&s_will.join("item-names.json"))?;
        let mz_arr = load_string_array(&s_mz.join("item-names.json"))?;
        let jcy_names_meta = read_json_value(&s_meta.join("item-names.data.json"))?;

        let will_map = index_by_key(&will_arr);
        let mz_map = index_by_key(&mz_arr);

        for entry in &mut van_arr {
            let key = get_str(entry, "Key").to_string();
            let Some(w) = will_map.get(&key) else {
                continue;
            };
            let m = mz_map.get(&key).copied();
            let van_cn = get_str(entry, "zhCN").to_string();
            let van_tw = get_str(entry, "zhTW").to_string();
            let van_en = get_str(entry, "enUS").to_string();
            let w_cn = get_str(w, "zhCN");
            let w_tw = get_str(w, "zhTW");
            let mz_tw = m.map(|x| get_str(x, "zhTW")).unwrap_or("");
            let mz_en = m.map(|x| get_str(x, "enUS")).unwrap_or("");

            // A) Base equipment with tier/weight/sockets/circlet star
            if let (Some(bp_cn), Some(bp_tw)) = (parse_will_base(w_cn), parse_will_base(w_tw)) {
                let build_base = |bp: &BaseParts| -> String {
                    let core_name = bp.name.as_str();
                    let mut res = if bp.has_star && settings.will_star_marks {
                        format!("★{}★", core_name)
                    } else {
                        core_name.to_string()
                    };
                    let mut suffix = String::new();
                    if settings.will_base_tier {
                        suffix.push_str(&bp.tier);
                    }
                    if settings.will_base_weight && !bp.weight.is_empty() {
                        suffix.push_str(&bp.weight);
                    }
                    if !suffix.is_empty() {
                        res.push('|');
                        res.push_str(&suffix);
                    }
                    if settings.will_base_sockets_def && !bp.sockets_def.is_empty() {
                        res.push_str(&bp.sockets_def);
                    }
                    res
                };
                set_str(entry, "zhCN", build_base(&bp_cn));
                set_str(entry, "zhTW", build_base(&bp_tw));
                if settings.mzmod_enus_annotations && !mz_en.is_empty() {
                    set_str(entry, "enUS", mz_en.to_string());
                }
                continue;
            }

            // B) Short misc (potions, scrolls)
            if is_short_misc_key(&key) {
                if settings.will_short_potions_misc {
                    set_str(entry, "zhCN", w_cn.to_string());
                    set_str(entry, "zhTW", w_tw.to_string());
                }
                continue;
            }

            // C) Ring / Amulet / Jewel stars
            if matches!(key.as_str(), "rin" | "amu" | "jew") {
                if settings.will_star_marks {
                    set_str(entry, "zhCN", w_cn.to_string());
                    set_str(entry, "zhTW", w_tw.to_string());
                }
                continue;
            }

            // D) Charms SC/LC/GC
            if matches!(key.as_str(), "cm1" | "cm2" | "cm3") {
                if settings.will_charm_tags {
                    set_str(entry, "zhCN", w_cn.to_string());
                    set_str(entry, "zhTW", w_tw.to_string());
                }
                continue;
            }

            // E) Gems (red color + optional low-gem rune recipe, always authentic uncensored gem names)
            if w_cn.contains("ÿc1") {
                let build_gem = |will_s: &str| -> String {
                    let (recipe_line, name_part) = if let Some(nl) = will_s.find('\n') {
                        (Some(&will_s[..nl]), &will_s[nl + 1..])
                    } else {
                        (None, will_s)
                    };
                    let clean_will_name = name_part
                        .trim_start_matches("ÿc1")
                        .trim_end_matches("ÿc0");
                    let colored = if settings.will_gem_red_color {
                        format!("ÿc1{}ÿc0", clean_will_name)
                    } else {
                        clean_will_name.to_string()
                    };
                    if let Some(rec) = recipe_line {
                        if settings.will_gem_rune_recipes {
                            return format!("{}\n{}", rec, colored);
                        }
                    }
                    colored
                };
                set_str(entry, "zhCN", build_gem(w_cn));
                set_str(entry, "zhTW", build_gem(w_tw));
                continue;
            }

            // F) Keys, Essences, Ancestral Statues (|A1..A5)
            if w_cn.contains("|A1")
                || w_cn.contains("|A2")
                || w_cn.contains("|A3")
                || w_cn.contains("|A4")
                || w_cn.contains("|A5")
            {
                if settings.will_key_essence_shard_tags {
                    set_str(entry, "zhCN", w_cn.to_string());
                    set_str(entry, "zhTW", w_tw.to_string());
                }
                continue;
            }

            // G) Uniques / Sets (MAX rolls + MzMod English names + JCY commentary + CN uncensor)
            let w_max_cn = extract_max_prefix(w_cn);
            let w_max_tw = extract_max_prefix(w_tw);
            let en_color = mzmod_english_color(mz_tw, &van_en);
            let jcy_mark_cn = if settings.jcy_item_commentary {
                get_jcy_mark(&jcy_names_meta, &key, "zhCN")
            } else {
                None
            };
            let jcy_mark_tw = if settings.jcy_item_commentary {
                get_jcy_mark(&jcy_names_meta, &key, "zhTW")
            } else {
                None
            };

            if w_max_cn.is_some()
                || en_color.is_some()
                || jcy_mark_cn.is_some()
                || (w_cn != van_cn && w_tw == van_tw)
            {
                let core_cn = w_cn.rsplit('\n').next().unwrap_or(w_cn);
                let core_tw = w_tw.rsplit('\n').next().unwrap_or(w_tw);

                // D2R renders item names bottom-to-top (newlineHandling: reversed):
                // [0] commentary (bottom) -> [1] MAX line -> [2] English name -> [3] Chinese name (top)
                let build_named = |core: &str, max_line: Option<&str>, mark: Option<&str>| -> String {
                    let mut lines: Vec<String> = Vec::new();
                    if let Some(mk) = mark {
                        lines.push(format!("ÿc5{}", mk));
                    }
                    if settings.will_unique_max_rolls {
                        if let Some(ml) = max_line {
                            if ml.starts_with("ÿc") {
                                lines.push(ml.to_string());
                            } else {
                                lines.push(format!("ÿc4{}", ml));
                            }
                        }
                    }
                    if settings.mzmod_english_names {
                        if let Some(col) = en_color {
                            lines.push(format!("{}{}", col, van_en));
                        }
                    }
                    lines.push(core.to_string());
                    lines.join("\n")
                };

                set_str(entry, "zhCN", build_named(core_cn, w_max_cn, jcy_mark_cn));
                set_str(entry, "zhTW", build_named(core_tw, w_max_tw, jcy_mark_tw));
                if settings.mzmod_enus_annotations && !mz_en.is_empty() {
                    set_str(entry, "enUS", mz_en.to_string());
                }
            }
        }
        out.insert(
            "data/local/lng/strings/item-names.json".to_string(),
            serialize_string_array(&van_arr)?,
        );
    }

    // 2. item-runes.json
    {
        let mut van_arr = load_string_array(&s_van.join("item-runes.json"))?;
        let will_arr = load_string_array(&s_will.join("item-runes.json"))?;
        let mz_arr = load_string_array(&s_mz.join("item-runes.json"))?;
        let jcy_runes_meta = read_json_value(&s_meta.join("item-runes.data.json"))?;

        let will_map = index_by_key(&will_arr);
        let mz_map = index_by_key(&mz_arr);

        for entry in &mut van_arr {
            let key = get_str(entry, "Key").to_string();
            let Some(w) = will_map.get(&key) else {
                continue;
            };
            let m = mz_map.get(&key).copied();
            let van_cn = get_str(entry, "zhCN").to_string();
            let van_tw = get_str(entry, "zhTW").to_string();
            let van_en = get_str(entry, "enUS").to_string();
            let w_cn = get_str(w, "zhCN");
            let w_tw = get_str(w, "zhTW");
            let mz_tw = m.map(|x| get_str(x, "zhTW")).unwrap_or("");
            let mz_en = m.map(|x| get_str(x, "enUS")).unwrap_or("");

            if let Some((rune_num, is_short)) = is_rune_key(&key) {
                // English rune token e.g. "Ber" from "Ber Rune" or "Ber"
                let en_short = van_en.strip_suffix(" Rune").unwrap_or(&van_en);
                let build_rune = |van_s: &str, will_s: &str| -> String {
                    let (recipe_line, _) = if let Some(nl) = will_s.find('\n') {
                        (Some(&will_s[..nl]), &will_s[nl + 1..])
                    } else {
                        (None, will_s)
                    };
                    let mut name = if settings.mzmod_english_names {
                        // Trim "符文：" or "符文" if appending English name to keep clean & compact
                        let clean = van_s
                            .trim_start_matches("符文：")
                            .trim_end_matches("符文");
                        format!("{} {}", clean, en_short)
                    } else {
                        van_s.to_string()
                    };
                    if settings.will_rune_numbers {
                        name.push_str(&format!("#{:02}", rune_num));
                    }
                    let mut core = if let Some(rec) = recipe_line {
                        if settings.will_rune_recipes {
                            format!("{}\nÿc8{}", rec, name)
                        } else {
                            name
                        }
                    } else {
                        name
                    };
                    if settings.jcy_high_rune_box && !is_short && rune_num >= 29 {
                        core = format!("ÿc8┗━━━━━━━━━┛\n\n{}\n\nÿc8┏━━━━━━━━━┓", core);
                    }
                    core
                };

                set_str(entry, "zhCN", build_rune(&van_cn, w_cn));
                set_str(entry, "zhTW", build_rune(&van_tw, w_tw));
                if settings.mzmod_enus_annotations && !mz_en.is_empty() {
                    set_str(entry, "enUS", mz_en.to_string());
                }
            } else if key.starts_with("Runeword") {
                let w_max_cn = extract_max_prefix(w_cn);
                let w_max_tw = extract_max_prefix(w_tw);
                let has_en = mzmod_english_color(mz_tw, &van_en).is_some();
                let jcy_mark_cn = if settings.jcy_runeword_commentary {
                    get_jcy_mark(&jcy_runes_meta, &key, "zhCN")
                } else {
                    None
                };
                let jcy_mark_tw = if settings.jcy_runeword_commentary {
                    get_jcy_mark(&jcy_runes_meta, &key, "zhTW")
                } else {
                    None
                };

                let build_rw = |van_s: &str, max_line: Option<&str>, mark: Option<&str>| -> String {
                    let mut lines: Vec<String> = Vec::new();
                    if let Some(mk) = mark {
                        lines.push(format!("ÿc5{}", mk));
                    }
                    if settings.will_runeword_max_rolls {
                        if let Some(ml) = max_line {
                            lines.push(format!("ÿc4{}", ml.trim_start_matches("ÿc4")));
                        }
                    }
                    if settings.mzmod_english_names && has_en {
                        lines.push(format!("ÿc4{}", van_en));
                    }
                    lines.push(van_s.to_string());
                    lines.join("\n")
                };

                set_str(entry, "zhCN", build_rw(&van_cn, w_max_cn, jcy_mark_cn));
                set_str(entry, "zhTW", build_rw(&van_tw, w_max_tw, jcy_mark_tw));
                if settings.mzmod_enus_annotations && !mz_en.is_empty() {
                    set_str(entry, "enUS", mz_en.to_string());
                }
            }
        }
        out.insert(
            "data/local/lng/strings/item-runes.json".to_string(),
            serialize_string_array(&van_arr)?,
        );
    }

    // 3. item-modifiers.json
    {
        let mut van_arr = load_string_array(&s_van.join("item-modifiers.json"))?;
        let will_arr = load_string_array(&s_will.join("item-modifiers.json"))?;
        let will_map = index_by_key(&will_arr);

        for entry in &mut van_arr {
            let key = get_str(entry, "Key").to_string();
            let Some(w) = will_map.get(&key) else {
                continue;
            };
            let van_cn = get_str(entry, "zhCN");
            let van_tw = get_str(entry, "zhTW");
            let w_cn = get_str(w, "zhCN");
            let w_tw = get_str(w, "zhTW");

            if matches!(key.as_str(), "xa1" | "xa2" | "xa3" | "xa4" | "xa5") {
                if settings.will_key_essence_shard_tags {
                    set_str(entry, "zhCN", w_cn.to_string());
                    set_str(entry, "zhTW", w_tw.to_string());
                }
            } else if w_tw != van_tw {
                if settings.will_stat_abbreviations {
                    set_str(entry, "zhCN", w_cn.to_string());
                    set_str(entry, "zhTW", w_tw.to_string());
                }
            } else if w_cn != van_cn {
                // Keep authentic uncensored INT zhCN base names
                set_str(entry, "zhCN", w_cn.to_string());
            }
        }
        out.insert(
            "data/local/lng/strings/item-modifiers.json".to_string(),
            serialize_string_array(&van_arr)?,
        );
    }

    // 4. item-nameaffixes.json
    {
        let mut van_arr = load_string_array(&s_van.join("item-nameaffixes.json"))?;
        let will_arr = load_string_array(&s_will.join("item-nameaffixes.json"))?;
        let will_map = index_by_key(&will_arr);

        for entry in &mut van_arr {
            let key = get_str(entry, "Key").to_string();
            let Some(w) = will_map.get(&key) else {
                continue;
            };
            match key.as_str() {
                "Hiquality" => match settings.superior_style {
                    SuperiorStyle::Vanilla => {}
                    SuperiorStyle::WillPurplePostfix => {
                        set_str(entry, "zhCN", get_str(w, "zhCN").to_string());
                        set_str(entry, "zhTW", get_str(w, "zhTW").to_string());
                    }
                    SuperiorStyle::MzModBracket => {
                        set_str(entry, "zhCN", "[精良]".to_string());
                        set_str(entry, "zhTW", "[特等]".to_string());
                        set_str(entry, "enUS", "[Superior]".to_string());
                    }
                },
                "gld" => {
                    if settings.will_short_potions_misc {
                        set_str(entry, "zhCN", get_str(w, "zhCN").to_string());
                        set_str(entry, "zhTW", get_str(w, "zhTW").to_string());
                        if settings.mzmod_enus_annotations {
                            set_str(entry, "enUS", "G".to_string());
                        }
                    }
                }
                "gsb" | "gsg" | "gsr" | "gsw" => {
                    if settings.will_gem_red_color {
                        set_str(entry, "zhCN", get_str(w, "zhCN").to_string());
                        set_str(entry, "zhTW", get_str(w, "zhTW").to_string());
                    }
                }
                _ => {
                    if get_str(w, "zhCN") != get_str(entry, "zhCN") {
                        set_str(entry, "zhCN", get_str(w, "zhCN").to_string());
                    }
                }
            }
        }
        out.insert(
            "data/local/lng/strings/item-nameaffixes.json".to_string(),
            serialize_string_array(&van_arr)?,
        );
    }

    // 5. levels.json
    if settings.will_map_levels || settings.will_cn_uncensor_text {
        let mut van_arr = load_string_array(&s_van.join("levels.json"))?;
        let will_arr = load_string_array(&s_will.join("levels.json"))?;
        let will_map = index_by_key(&will_arr);

        for entry in &mut van_arr {
            let key = get_str(entry, "Key").to_string();
            let Some(w) = will_map.get(&key) else {
                continue;
            };
            let w_cn = get_str(w, "zhCN");
            let w_tw = get_str(w, "zhTW");
            // Keep authentic uncensored INT zhCN base names whenever levels/monsters/affixes are emitted
            if let Some(b_cn) = w_cn.rfind('[') {
                let will_name_cn = &w_cn[..b_cn];
                let tag_cn = &w_cn[b_cn..];
                if settings.will_map_levels {
                    set_str(entry, "zhCN", format!("{}{}", will_name_cn, tag_cn));
                    set_str(entry, "zhTW", w_tw.to_string());
                } else {
                    set_str(entry, "zhCN", will_name_cn.to_string());
                }
            } else if key == "To The Ruined Temple" || key == "MooMooFarmGroup" {
                if settings.will_map_levels {
                    set_str(entry, "zhCN", w_cn.to_string());
                    set_str(entry, "zhTW", w_tw.to_string());
                }
            } else if w_cn != get_str(entry, "zhCN") && w_tw == get_str(entry, "zhTW") {
                set_str(entry, "zhCN", w_cn.to_string());
            }
        }
        out.insert(
            "data/local/lng/strings/levels.json".to_string(),
            serialize_string_array(&van_arr)?,
        );
    }

    // 6. monsters.json
    if settings.will_cn_uncensor_text || settings.jcy_elite_curse_aura_highlight {
        let mut van_arr = load_string_array(&s_van.join("monsters.json"))?;
        let will_arr = load_string_array(&s_will.join("monsters.json"))?;
        let will_map = index_by_key(&will_arr);

        for entry in &mut van_arr {
            let key = get_str(entry, "Key").to_string();
            if let Some(w) = will_map.get(&key) {
                let w_cn = get_str(w, "zhCN");
                if w_cn != get_str(entry, "zhCN") {
                    set_str(entry, "zhCN", w_cn.to_string());
                }
            }
            if settings.jcy_elite_curse_aura_highlight {
                if key == "uniquecursed" || key == "monsteruniqueprop9" {
                    let cur_cn = get_str(entry, "zhCN").to_string();
                    let cur_tw = get_str(entry, "zhTW").to_string();
                    let cur_en = get_str(entry, "enUS").to_string();
                    if !cur_cn.starts_with("ÿc;") {
                        set_str(entry, "zhCN", format!("ÿc;{}", cur_cn));
                    }
                    if !cur_tw.starts_with("ÿc;") {
                        set_str(entry, "zhTW", format!("ÿc;{}", cur_tw));
                    }
                    if !cur_en.starts_with("ÿc;") {
                        set_str(entry, "enUS", format!("ÿc;{}", cur_en));
                    }
                }
            }
        }
        out.insert(
            "data/local/lng/strings/monsters.json".to_string(),
            serialize_string_array(&van_arr)?,
        );
    }

    // 7. objects.json & skills.json (Will CN uncensor only)
    if settings.will_cn_uncensor_text {
        out.insert(
            "data/local/lng/strings/objects.json".to_string(),
            fs::read(s_will.join("objects.json")).map_err(|e| format!("读取 objects.json 失败: {}", e))?,
        );
        out.insert(
            "data/local/lng/strings/skills.json".to_string(),
            fs::read(s_will.join("skills.json")).map_err(|e| format!("读取 skills.json 失败: {}", e))?,
        );
    }

    // 8. chinese-overlay.json (Will CN uncensor + optional map levels on Blood Moor / Bloody Foothills)
    if settings.will_cn_uncensor_text {
        let mut co_arr = load_string_array(&s_will.join("chinese-overlay.json"))?;
        if !settings.will_map_levels {
            for entry in &mut co_arr {
                let k = get_str(entry, "Key");
                if k == "Blood Moor" || k == "Bloody Foothills" {
                    let cn = get_str(entry, "zhCN");
                    if let Some(b) = cn.rfind('[') {
                        set_str(entry, "zhCN", cn[..b].to_string());
                    }
                }
            }
        }
        out.insert(
            "data/local/lng/strings/chinese-overlay.json".to_string(),
            serialize_string_array(&co_arr)?,
        );
    }

    // 9. ui.json (DClone progress, Herald highlight, Superior postfix format, Chronicle TW fix, version mismatch note)
    {
        let mut ui_arr = load_string_array(&s_will.join("ui.json"))?;
        for entry in &mut ui_arr {
            let key = get_str(entry, "Key").to_string();
            match key.as_str() {
                "DiabloCloneMessageTierOne"
                | "DiabloCloneMessageTierTwo"
                | "DiabloCloneMessageTierThree"
                | "DiabloCloneMessageTierFour"
                | "DiabloCloneMessageTierFive"
                | "DiabloCloneSpawnMessage" => {
                    if !settings.will_dclone_progress {
                        for lang in ["zhCN", "zhTW"] {
                            let s = get_str(entry, lang).to_string();
                            if s.starts_with('[') {
                                if let Some(rb) = s.find(']') {
                                    set_str(entry, lang, s[rb + 1..].to_string());
                                }
                            }
                        }
                    }
                }
                "HeraldName1" | "HeraldName2" | "HeraldName3" | "HeraldName4" | "HeraldName5" => {
                    if !settings.will_herald_highlight {
                        for lang in ["zhCN", "zhTW"] {
                            let s = get_str(entry, lang).to_string();
                            if let Some(p) = s.rfind("|T") {
                                set_str(entry, lang, s[..p].to_string());
                            }
                        }
                    }
                }
                "DesecratedZoneUniqueSpawned"
                | "DesecratedZoneUniqueSpawnedLevel"
                | "DesecratedZoneUniqueTokenGained" => {
                    if !settings.will_herald_highlight {
                        for lang in ["zhCN", "zhTW"] {
                            let s = get_str(entry, lang).replace("ÿc;", "").replace("ÿc0", "");
                            set_str(entry, lang, s);
                        }
                    }
                }
                "HiqualityFormat" => {
                    let fmt = if settings.superior_style == SuperiorStyle::WillPurplePostfix {
                        "%1%0"
                    } else {
                        "%0%1"
                    };
                    set_str(entry, "zhCN", fmt.to_string());
                    set_str(entry, "zhTW", fmt.to_string());
                }
                "ChronicleEntryFoundTimestampFormat" => {
                    if !settings.will_chronicle_tw_fix {
                        set_str(entry, "zhTW", "%Y/%m/%d，%H:%M".to_string());
                    }
                }
                "strDataVersionMismatch" => {
                    set_str(
                        entry,
                        "zhCN",
                        "检测到数据版本不符。点击'继续'即可，或在 KQMod 控制器里将版本号(dataversionbuild)改为最新。\n当前资料版本：%s。检测到的资料版本：%s。".to_string(),
                    );
                    set_str(
                        entry,
                        "zhTW",
                        "偵測到資料版本不符。點擊'繼續'即可，或在 KQMod 控制器中將版本號(dataversionbuild)更新至最新。\n目前資料版本：%s。偵測到的資料版本：%s。".to_string(),
                    );
                }
                _ => {}
            }
        }
        out.insert(
            "data/local/lng/strings/ui.json".to_string(),
            serialize_string_array(&ui_arr)?,
        );
    }

    // 10. bnet.json (MzMod MiniCube tooltip key @Mzz2blib)
    if settings.mini_cube_mode == crate::config::MiniCubeMode::MzModAutoBottomRight {
        let mut bnet_arr = load_string_array(&s_van.join("bnet.json"))?;
        bnet_arr.push(serde_json::json!({
            "id": 28139,
            "Key": "Mzz2blib",
            "enUS": "Mini Cube",
            "zhTW": "迷你魔盒",
            "zhCN": "迷你方块"
        }));
        out.insert(
            "data/local/lng/strings/bnet.json".to_string(),
            serialize_string_array(&bnet_arr)?,
        );
    }

    // 11. npcs.json (JCY UI buttons, encyclopedia, merc table, stash tab keys)
    if settings.needs_jcy_ui_strings() {
        out.insert(
            "data/local/lng/strings/npcs.json".to_string(),
            fs::read(s_jcy.join("npcs.json"))
                .map_err(|e| format!("读取 jcy npcs.json 失败: {}", e))?,
        );
    }

    Ok(())
}

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SuperiorStyle {
    Vanilla,
    WillPurplePostfix,
    MzModBracket,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BeamStyle {
    Horadric,
    JcyThunder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntrancesMode {
    Off,
    Will37,
    MzMod54,
    MergedFull,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaypointsMode {
    Off,
    Will13,
    MzMod15,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssassinEyeCareMode {
    Off,
    MzModSoft,
    JcyExtreme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MiniCubeMode {
    Off,
    MzModAutoBottomRight,
    WillRightManual,
    JcyLinkedInventory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MonsterHealthBarMode {
    Vanilla,
    MzMod,
    Jcy1,
    Jcy2,
    Jcy3,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KqModSettings {
    // === 1. 文字与装备标注 (Will + MzMod + JCY) ===
    pub will_rune_numbers: bool,
    pub will_rune_recipes: bool,
    pub will_unique_max_rolls: bool,
    pub will_runeword_max_rolls: bool,
    pub will_stat_abbreviations: bool,
    pub superior_style: SuperiorStyle,
    pub will_base_tier: bool,
    pub will_base_weight: bool,
    pub will_base_sockets_def: bool,
    pub will_star_marks: bool,
    pub will_charm_tags: bool,
    pub will_gem_red_color: bool,
    pub will_gem_rune_recipes: bool,
    pub will_key_essence_shard_tags: bool,
    pub will_short_potions_misc: bool,
    pub will_map_levels: bool,
    pub will_dclone_progress: bool,
    pub will_herald_highlight: bool,
    pub will_chronicle_tw_fix: bool,
    pub mzmod_english_names: bool,
    pub mzmod_enus_annotations: bool,
    pub jcy_high_rune_box: bool,
    pub jcy_elite_curse_aura_highlight: bool,
    pub jcy_item_commentary: bool,
    pub jcy_runeword_commentary: bool,
    pub ground_socket_eth_colors: bool,

    // === 2. 国服反和谐与图标贴图 (Will) ===
    pub will_cn_uncensor_text: bool,
    pub will_cn_uncensor_icons: bool,
    pub rune_numbered_icons: bool,

    // === 3. 掉落光柱 (MzMod 零误伤架构 + Will + JCY) ===
    pub rune_beams: Vec<bool>,
    pub beam_style: BeamStyle,
    pub beam_small_charm: bool,
    pub beam_large_charm: bool,
    pub beam_grand_charm: bool,
    pub beam_jewel: bool,
    pub beam_annihilus: bool,
    pub beam_hellfire_torch: bool,
    pub beam_sunder_jewels_30: bool,
    pub beam_worldstone_shards: bool,
    pub beam_uber_keys: bool,

    // === 4. 寻路、传送点与任务指引 ===
    pub entrances_mode: EntrancesMode,
    pub highlight_upstairs_entrances: bool,
    pub waypoints_mode: WaypointsMode,
    pub mzmod_tomb_symbols: bool,
    pub mzmod_nihlathak_guide: bool,
    pub horazon_journal_guide: bool,
    pub mzmod_quest_book_glow: bool,
    pub jcy_preset_act1: bool,
    pub jcy_preset_act2: bool,
    pub jcy_preset_act3: bool,
    pub jcy_preset_act4: bool,
    pub jcy_preset_act5: bool,
    pub jcy_cain_aura: bool,

    // === 5. 环境照明、翻箱子与怪物提示 ===
    pub will_player_light: bool,
    pub jcy_env_daylight_nofog: bool,
    pub jcy_remove_vignette: bool,
    pub jcy_act4_remove_lava: bool,
    pub will_clickable_chests: bool,
    pub will_clickable_racks: bool,
    pub will_clickable_caskets_corpses: bool,
    pub will_clickable_destructibles_misc: bool,
    pub jcy_monster_danger_mark: bool,
    pub jcy_monster_light: bool,

    // === 6. 护眼减闪与技能特效 ===
    pub assassin_eyecare: AssassinEyeCareMode,
    pub eyecare_sorc_thunderstorm: bool,
    pub eyecare_sorc_blizzard_nova: bool,
    pub jcy_warlock_skill_vfx: bool,
    pub jcy_paladin_hammer_vfx: bool,
    pub jcy_missile_projectiles: bool,

    // === 7. 角色 Buff 视觉状态监控 (无需 -txt 替代方案) ===
    pub buff_barb_warcries: bool,
    pub buff_sorc_armors_es: bool,
    pub buff_sin_fade_bos: bool,
    pub buff_sin_ma_charges: bool,
    pub buff_necro_bone_armor: bool,
    pub buff_druid_forms_armor: bool,
    pub buff_warlock_native: bool,
    pub buff_shrines_exp_stamina: bool,

    // === 8. 界面、迷你方块、HUD 与实用工具 ===
    pub mini_cube_mode: MiniCubeMode,
    pub mzmod_exp_bar_ticks: bool,
    pub mzmod_dark_health_orb: bool,
    pub monster_health_bar: MonsterHealthBarMode,
    pub mzmod_hireables_panel: bool,
    pub mzmod_custom_font: bool,
    pub jcy_stash_9pages: bool,
    pub jcy_mini_buttons: bool,
    pub jcy_mini_stash_button: bool,
    pub jcy_inventory_formulas: bool,
    pub jcy_merc_gear_table: bool,
    pub jcy_encyclopedia_panel: bool,
    pub jcy_persistent_res_bar: bool,
    pub jcy_weapon_swap_indicator: bool,
    pub jcy_alt_show_items_indicator: bool,
    pub jcy_party_extra: bool,
    pub jcy_quick_remake_difficulty: bool,
    pub jcy_skip_intro_videos: bool,
    pub kqmod_main_menu_badge: bool,

    // === 9. 系统与版本 ===
    pub data_version_build: String,
}

pub fn rune_beams_from(min_rune_1_based: usize) -> Vec<bool> {
    (1..=33).map(|n| n >= min_rune_1_based).collect()
}

impl Default for KqModSettings {
    /// Default preset: "推荐全能" (Will full + MzMod best QoL/eye-care/guides/zero-false-positive beams + JCY non-intrusive tools & buff overlays)
    fn default() -> Self {
        Self::preset_recommended()
    }
}

impl KqModSettings {
    pub fn preset_recommended() -> Self {
        Self {
            // 1. Strings
            will_rune_numbers: true,
            will_rune_recipes: true,
            will_unique_max_rolls: true,
            will_runeword_max_rolls: true,
            will_stat_abbreviations: true,
            superior_style: SuperiorStyle::WillPurplePostfix,
            will_base_tier: true,
            will_base_weight: true,
            will_base_sockets_def: true,
            will_star_marks: true,
            will_charm_tags: true,
            will_gem_red_color: true,
            will_gem_rune_recipes: true,
            will_key_essence_shard_tags: true,
            will_short_potions_misc: true,
            will_map_levels: true,
            will_dclone_progress: true,
            will_herald_highlight: true,
            will_chronicle_tw_fix: true,
            mzmod_english_names: true,
            mzmod_enus_annotations: true,
            jcy_high_rune_box: true,
            jcy_elite_curse_aura_highlight: true,
            jcy_item_commentary: true,
            jcy_runeword_commentary: true,
            ground_socket_eth_colors: true,

            // 2. CN Uncensor & icons (off by default for INT/Asia server)
            will_cn_uncensor_text: false,
            will_cn_uncensor_icons: false,
            rune_numbered_icons: true,

            // 3. Drop beams (20#+ runes + all high value zero-false-positive beams)
            rune_beams: rune_beams_from(20),
            beam_style: BeamStyle::Horadric,
            beam_small_charm: true,
            beam_large_charm: false,
            beam_grand_charm: true,
            beam_jewel: true,
            beam_annihilus: true,
            beam_hellfire_torch: true,
            beam_sunder_jewels_30: true,
            beam_worldstone_shards: true,
            beam_uber_keys: true,

            // 4. Guides (down-stairs only by default; up-stairs highlights off)
            entrances_mode: EntrancesMode::MzMod54,
            highlight_upstairs_entrances: false,
            waypoints_mode: WaypointsMode::MzMod15,
            mzmod_tomb_symbols: true,
            mzmod_nihlathak_guide: true,
            horazon_journal_guide: true,
            mzmod_quest_book_glow: true,
            jcy_preset_act1: true,
            jcy_preset_act2: true,
            jcy_preset_act3: true,
            jcy_preset_act4: true,
            jcy_preset_act5: true,
            jcy_cain_aura: false,

            // 5. Env & Monsters
            will_player_light: true,
            jcy_env_daylight_nofog: false,
            jcy_remove_vignette: true,
            jcy_act4_remove_lava: true,
            will_clickable_chests: true,
            will_clickable_racks: true,
            will_clickable_caskets_corpses: false,
            will_clickable_destructibles_misc: false,
            jcy_monster_danger_mark: true,
            jcy_monster_light: false,

            // 6. Eye care & skill VFX
            assassin_eyecare: AssassinEyeCareMode::MzModSoft,
            eyecare_sorc_thunderstorm: true,
            eyecare_sorc_blizzard_nova: true,
            jcy_warlock_skill_vfx: true,
            jcy_paladin_hammer_vfx: false,
            jcy_missile_projectiles: false,

            // 7. Native Buff Visual Monitors (no -txt)
            buff_barb_warcries: true,
            buff_sorc_armors_es: true,
            buff_sin_fade_bos: true,
            buff_sin_ma_charges: true,
            buff_necro_bone_armor: true,
            buff_druid_forms_armor: true,
            buff_warlock_native: true,
            buff_shrines_exp_stamina: true,

            // 8. UI & Tools
            mini_cube_mode: MiniCubeMode::MzModAutoBottomRight,
            mzmod_exp_bar_ticks: true,
            mzmod_dark_health_orb: false,
            monster_health_bar: MonsterHealthBarMode::MzMod,
            mzmod_hireables_panel: true,
            mzmod_custom_font: true,
            jcy_stash_9pages: false,
            jcy_mini_buttons: false,
            jcy_mini_stash_button: false,
            jcy_inventory_formulas: true,
            jcy_merc_gear_table: true,
            jcy_encyclopedia_panel: true,
            jcy_persistent_res_bar: false,
            jcy_weapon_swap_indicator: true,
            jcy_alt_show_items_indicator: true,
            jcy_party_extra: false,
            jcy_quick_remake_difficulty: true,
            jcy_skip_intro_videos: true,
            kqmod_main_menu_badge: true,

            // 9. Version (matches INT/Asia D2R 3.4.95032)
            data_version_build: "95032".to_string(),
        }
    }

    pub fn preset_full_power() -> Self {
        let mut s = Self::preset_recommended();
        s.rune_beams = rune_beams_from(1);
        s.beam_large_charm = true;
        s.beam_style = BeamStyle::JcyThunder;
        s.jcy_env_daylight_nofog = true;
        s.will_clickable_caskets_corpses = true;
        s.will_clickable_destructibles_misc = true;
        s.jcy_monster_light = true;
        s.assassin_eyecare = AssassinEyeCareMode::JcyExtreme;
        s.jcy_paladin_hammer_vfx = true;
        s.jcy_missile_projectiles = true;
        s.mzmod_dark_health_orb = true;
        s.jcy_persistent_res_bar = true;
        s.jcy_party_extra = true;
        s.jcy_stash_9pages = true;
        s.jcy_mini_buttons = true;
        s.jcy_mini_stash_button = true;
        s.jcy_weapon_swap_indicator = true;
        s.jcy_alt_show_items_indicator = true;
        s.entrances_mode = EntrancesMode::MergedFull;
        s.highlight_upstairs_entrances = true;
        s.jcy_cain_aura = true;
        s
    }

    pub fn preset_will_enhanced() -> Self {
        let mut s = Self::preset_recommended();
        s.mzmod_english_names = false;
        s.jcy_high_rune_box = false;
        s.jcy_item_commentary = false;
        s.jcy_runeword_commentary = false;
        s.jcy_preset_act1 = false;
        s.jcy_preset_act2 = false;
        s.jcy_preset_act3 = false;
        s.jcy_preset_act4 = false;
        s.jcy_preset_act5 = false;
        s.jcy_cain_aura = false;
        s.jcy_act4_remove_lava = false;
        s.will_clickable_caskets_corpses = true;
        s.will_clickable_destructibles_misc = true;
        s.jcy_monster_danger_mark = false;
        s.jcy_warlock_skill_vfx = false;
        s.buff_barb_warcries = false;
        s.buff_sorc_armors_es = false;
        s.buff_sin_fade_bos = false;
        s.buff_sin_ma_charges = false;
        s.buff_necro_bone_armor = false;
        s.buff_druid_forms_armor = false;
        s.buff_warlock_native = false;
        s.buff_shrines_exp_stamina = false;
        s.jcy_stash_9pages = false;
        s.jcy_mini_buttons = false;
        s.jcy_mini_stash_button = false;
        s.jcy_inventory_formulas = false;
        s.jcy_merc_gear_table = false;
        s.jcy_encyclopedia_panel = false;
        s.jcy_weapon_swap_indicator = false;
        s.jcy_alt_show_items_indicator = false;
        s.jcy_quick_remake_difficulty = false;
        s.mzmod_custom_font = false;
        s.monster_health_bar = MonsterHealthBarMode::Vanilla;
        s.mzmod_hireables_panel = false;
        s
    }

    pub fn preset_minimal_uncensor() -> Self {
        Self {
            will_rune_numbers: true,
            will_rune_recipes: true,
            will_unique_max_rolls: true,
            will_runeword_max_rolls: true,
            will_stat_abbreviations: true,
            superior_style: SuperiorStyle::WillPurplePostfix,
            will_base_tier: true,
            will_base_weight: true,
            will_base_sockets_def: true,
            will_star_marks: true,
            will_charm_tags: true,
            will_gem_red_color: false,
            will_gem_rune_recipes: false,
            will_key_essence_shard_tags: true,
            will_short_potions_misc: false,
            will_map_levels: true,
            will_dclone_progress: true,
            will_herald_highlight: true,
            will_chronicle_tw_fix: true,
            mzmod_english_names: false,
            mzmod_enus_annotations: false,
            jcy_high_rune_box: false,
            jcy_elite_curse_aura_highlight: false,
            jcy_item_commentary: false,
            jcy_runeword_commentary: false,
            ground_socket_eth_colors: true,

            will_cn_uncensor_text: false,
            will_cn_uncensor_icons: false,
            rune_numbered_icons: true,

            rune_beams: vec![false; 33],
            beam_style: BeamStyle::Horadric,
            beam_small_charm: false,
            beam_large_charm: false,
            beam_grand_charm: false,
            beam_jewel: false,
            beam_annihilus: false,
            beam_hellfire_torch: false,
            beam_sunder_jewels_30: false,
            beam_worldstone_shards: false,
            beam_uber_keys: false,

            entrances_mode: EntrancesMode::Off,
            highlight_upstairs_entrances: false,
            waypoints_mode: WaypointsMode::Off,
            mzmod_tomb_symbols: false,
            mzmod_nihlathak_guide: false,
            horazon_journal_guide: false,
            mzmod_quest_book_glow: false,
            jcy_preset_act1: false,
            jcy_preset_act2: false,
            jcy_preset_act3: false,
            jcy_preset_act4: false,
            jcy_preset_act5: false,
            jcy_cain_aura: false,

            will_player_light: false,
            jcy_env_daylight_nofog: false,
            jcy_remove_vignette: false,
            jcy_act4_remove_lava: false,
            will_clickable_chests: false,
            will_clickable_racks: false,
            will_clickable_caskets_corpses: false,
            will_clickable_destructibles_misc: false,
            jcy_monster_danger_mark: false,
            jcy_monster_light: false,

            assassin_eyecare: AssassinEyeCareMode::Off,
            eyecare_sorc_thunderstorm: false,
            eyecare_sorc_blizzard_nova: false,
            jcy_warlock_skill_vfx: false,
            jcy_paladin_hammer_vfx: false,
            jcy_missile_projectiles: false,

            buff_barb_warcries: false,
            buff_sorc_armors_es: false,
            buff_sin_fade_bos: false,
            buff_sin_ma_charges: false,
            buff_necro_bone_armor: false,
            buff_druid_forms_armor: false,
            buff_warlock_native: false,
            buff_shrines_exp_stamina: false,

            mini_cube_mode: MiniCubeMode::Off,
            mzmod_exp_bar_ticks: false,
            mzmod_dark_health_orb: false,
            monster_health_bar: MonsterHealthBarMode::Vanilla,
            mzmod_hireables_panel: false,
            mzmod_custom_font: false,
            jcy_stash_9pages: false,
            jcy_mini_buttons: false,
            jcy_mini_stash_button: false,
            jcy_inventory_formulas: false,
            jcy_merc_gear_table: false,
            jcy_encyclopedia_panel: false,
            jcy_persistent_res_bar: false,
            jcy_weapon_swap_indicator: false,
            jcy_alt_show_items_indicator: false,
            jcy_party_extra: false,
            jcy_quick_remake_difficulty: false,
            jcy_skip_intro_videos: true,
            kqmod_main_menu_badge: true,

            data_version_build: "95032".to_string(),
        }
    }

    pub fn by_preset_name(name: &str) -> Option<Self> {
        match name {
            "recommended" => Some(Self::preset_recommended()),
            "full_power" => Some(Self::preset_full_power()),
            "will_enhanced" => Some(Self::preset_will_enhanced()),
            "minimal" | "minimal_uncensor" => Some(Self::preset_minimal_uncensor()),
            _ => None,
        }
    }

    pub fn needs_jcy_ui_strings(&self) -> bool {
        self.jcy_stash_9pages
            || self.jcy_mini_buttons
            || self.jcy_inventory_formulas
            || self.jcy_merc_gear_table
            || self.jcy_encyclopedia_panel
            || self.jcy_persistent_res_bar
            || self.jcy_party_extra
            || self.mini_cube_mode == MiniCubeMode::JcyLinkedInventory
    }

    pub fn needs_jcy_profile_vars(&self) -> bool {
        self.needs_jcy_ui_strings()
            || self.jcy_weapon_swap_indicator
            || self.jcy_alt_show_items_indicator
            || matches!(
                self.monster_health_bar,
                MonsterHealthBarMode::Jcy1 | MonsterHealthBarMode::Jcy2 | MonsterHealthBarMode::Jcy3
            )
    }

    pub fn needs_jcy_hudwarnings(&self) -> bool {
        self.jcy_mini_buttons
            || self.jcy_persistent_res_bar
            || self.jcy_party_extra
            || self.jcy_weapon_swap_indicator
            || self.jcy_alt_show_items_indicator
            || self.mini_cube_mode == MiniCubeMode::JcyLinkedInventory
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedConfig {
    pub format: u32,
    pub settings: KqModSettings,
    #[serde(default)]
    pub managed_files: BTreeMap<String, String>,
}

impl Default for PersistedConfig {
    fn default() -> Self {
        Self {
            format: 1,
            settings: KqModSettings::default(),
            managed_files: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyReport {
    pub written: usize,
    pub unchanged: usize,
    pub removed: usize,
    pub total_managed: usize,
    pub duration_ms: u64,
    pub mpq_path: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppStateResponse {
    pub mod_root: String,
    pub mpq_path: String,
    pub mpq_exists: bool,
    pub managed_file_count: usize,
    pub settings: KqModSettings,
}

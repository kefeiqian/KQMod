export type SuperiorStyle = "vanilla" | "will_purple_postfix" | "mz_mod_bracket";
export type BeamStyle = "horadric" | "jcy_thunder";
export type EntrancesMode = "off" | "will37" | "mz_mod54" | "merged_full";
export type WaypointsMode = "off" | "will13" | "mz_mod15";
export type AssassinEyeCareMode = "off" | "mz_mod_soft" | "jcy_extreme";
export type MiniCubeMode =
  | "off"
  | "mz_mod_auto_bottom_right"
  | "will_right_manual"
  | "jcy_linked_inventory";
export type MonsterHealthBarMode = "vanilla" | "mz_mod" | "jcy1" | "jcy2" | "jcy3";

export interface KqModSettings {
  // 1. Strings & annotations
  will_rune_numbers: boolean;
  will_rune_recipes: boolean;
  will_unique_max_rolls: boolean;
  will_runeword_max_rolls: boolean;
  will_stat_abbreviations: boolean;
  superior_style: SuperiorStyle;
  will_base_tier: boolean;
  will_base_weight: boolean;
  will_base_sockets_def: boolean;
  will_star_marks: boolean;
  will_charm_tags: boolean;
  will_gem_red_color: boolean;
  will_gem_rune_recipes: boolean;
  will_key_essence_shard_tags: boolean;
  will_short_potions_misc: boolean;
  will_map_levels: boolean;
  will_dclone_progress: boolean;
  will_herald_highlight: boolean;
  will_chronicle_tw_fix: boolean;
  mzmod_english_names: boolean;
  mzmod_enus_annotations: boolean;
  jcy_high_rune_box: boolean;
  jcy_elite_curse_aura_highlight: boolean;
  jcy_item_commentary: boolean;
  jcy_runeword_commentary: boolean;
  ground_socket_eth_colors: boolean;

  // 2. CN Uncensor & icons
  will_cn_uncensor_text: boolean;
  will_cn_uncensor_icons: boolean;
  rune_numbered_icons: boolean;

  // 3. Drop beams
  rune_beams: boolean[];
  beam_style: BeamStyle;
  beam_small_charm: boolean;
  beam_large_charm: boolean;
  beam_grand_charm: boolean;
  beam_jewel: boolean;
  beam_annihilus: boolean;
  beam_hellfire_torch: boolean;
  beam_sunder_jewels_30: boolean;
  beam_worldstone_shards: boolean;
  beam_uber_keys: boolean;

  // 4. Guides
  entrances_mode: EntrancesMode;
  highlight_upstairs_entrances: boolean;
  waypoints_mode: WaypointsMode;
  mzmod_tomb_symbols: boolean;
  mzmod_nihlathak_guide: boolean;
  horazon_journal_guide: boolean;
  mzmod_quest_book_glow: boolean;
  jcy_preset_act1: boolean;
  jcy_preset_act2: boolean;
  jcy_preset_act3: boolean;
  jcy_preset_act4: boolean;
  jcy_preset_act5: boolean;
  jcy_cain_aura: boolean;

  // 5. Env & Monsters
  will_player_light: boolean;
  jcy_env_daylight_nofog: boolean;
  jcy_remove_vignette: boolean;
  jcy_act4_remove_lava: boolean;
  will_clickable_chests: boolean;
  will_clickable_racks: boolean;
  will_clickable_caskets_corpses: boolean;
  will_clickable_destructibles_misc: boolean;
  jcy_monster_danger_mark: boolean;
  jcy_monster_light: boolean;

  // 6. Eye care & skill VFX
  assassin_eyecare: AssassinEyeCareMode;
  eyecare_sorc_thunderstorm: boolean;
  eyecare_sorc_blizzard_nova: boolean;
  jcy_warlock_skill_vfx: boolean;
  jcy_paladin_hammer_vfx: boolean;
  jcy_missile_projectiles: boolean;

  // 7. Native Buff Visual Monitors
  buff_barb_warcries: boolean;
  buff_sorc_armors_es: boolean;
  buff_sin_fade_bos: boolean;
  buff_sin_ma_charges: boolean;
  buff_necro_bone_armor: boolean;
  buff_druid_forms_armor: boolean;
  buff_warlock_native: boolean;
  buff_shrines_exp_stamina: boolean;

  // 8. UI & Tools
  mini_cube_mode: MiniCubeMode;
  mzmod_exp_bar_ticks: boolean;
  mzmod_dark_health_orb: boolean;
  monster_health_bar: MonsterHealthBarMode;
  mzmod_hireables_panel: boolean;
  mzmod_custom_font: boolean;
  jcy_stash_9pages: boolean;
  jcy_mini_buttons: boolean;
  jcy_mini_stash_button: boolean;
  jcy_inventory_formulas: boolean;
  jcy_merc_gear_table: boolean;
  jcy_encyclopedia_panel: boolean;
  jcy_persistent_res_bar: boolean;
  jcy_weapon_swap_indicator: boolean;
  jcy_alt_show_items_indicator: boolean;
  jcy_party_extra: boolean;
  jcy_quick_remake_difficulty: boolean;
  jcy_skip_intro_videos: boolean;
  kqmod_main_menu_badge: boolean;

  // 9. System
  data_version_build: string;
}

export interface ApplyReport {
  written: number;
  unchanged: number;
  removed: number;
  total_managed: number;
  duration_ms: number;
  mpq_path: string;
  warnings: string[];
}

export interface AppStateResponse {
  mod_root: string;
  mpq_path: string;
  mpq_exists: boolean;
  managed_file_count: number;
  settings: KqModSettings;
}

export interface PreviewReport {
  total_files: number;
  warnings: string[];
}

export type ModOrigin = "Will" | "MzMod" | "JCY" | "融合";

export type CategoryId =
  | "strings"
  | "uncensor"
  | "beams"
  | "guides"
  | "env"
  | "eyecare"
  | "buffs"
  | "ui"
  | "system";

export interface BoolToggleMeta {
  kind: "bool";
  key: keyof KqModSettings;
  category: CategoryId;
  title: string;
  desc: string;
  origin: ModOrigin;
  badge?: string;
}

export interface SelectOption {
  value: string;
  label: string;
  desc: string;
}

export interface SelectToggleMeta {
  kind: "select";
  key: keyof KqModSettings;
  category: CategoryId;
  title: string;
  desc: string;
  origin: ModOrigin;
  options: SelectOption[];
}

export type FeatureMeta = BoolToggleMeta | SelectToggleMeta;

export const RUNE_LIST = [
  { num: 1, en: "El", cn: "艾尔" },
  { num: 2, en: "Eld", cn: "艾德" },
  { num: 3, en: "Tir", cn: "特尔" },
  { num: 4, en: "Nef", cn: "那夫" },
  { num: 5, en: "Eth", cn: "艾斯" },
  { num: 6, en: "Ith", cn: "伊司" },
  { num: 7, en: "Tal", cn: "塔尔" },
  { num: 8, en: "Ral", cn: "拉尔" },
  { num: 9, en: "Ort", cn: "欧特" },
  { num: 10, en: "Thul", cn: "图尔" },
  { num: 11, en: "Amn", cn: "安姆" },
  { num: 12, en: "Sol", cn: "索尔" },
  { num: 13, en: "Shael", cn: "夏" },
  { num: 14, en: "Dol", cn: "多尔" },
  { num: 15, en: "Hel", cn: "海尔" },
  { num: 16, en: "Io", cn: "艾欧" },
  { num: 17, en: "Lum", cn: "卢姆" },
  { num: 18, en: "Ko", cn: "科" },
  { num: 19, en: "Fal", cn: "法尔" },
  { num: 20, en: "Lem", cn: "兰姆" },
  { num: 21, en: "Pul", cn: "普尔" },
  { num: 22, en: "Um", cn: "乌姆" },
  { num: 23, en: "Mal", cn: "马尔" },
  { num: 24, en: "Ist", cn: "伊斯特" },
  { num: 25, en: "Gul", cn: "古尔" },
  { num: 26, en: "Vex", cn: "伐克斯" },
  { num: 27, en: "Ohm", cn: "欧姆" },
  { num: 28, en: "Lo", cn: "罗" },
  { num: 29, en: "Sur", cn: "瑟" },
  { num: 30, en: "Ber", cn: "贝" },
  { num: 31, en: "Jah", cn: "乔/扎哈" },
  { num: 32, en: "Cham", cn: "查姆" },
  { num: 33, en: "Zod", cn: "佐德" },
];

export const CATEGORIES: { id: CategoryId; label: string; subtitle: string }[] = [
  { id: "strings", label: "文字与装备标注", subtitle: "Will 精细词条 + MzMod 双语 + JCY 吐槽文案" },
  { id: "uncensor", label: "国服反和谐与图标", subtitle: "还原国服文本/图标与带编号符文贴图" },
  { id: "beams", label: "掉落光柱", subtitle: "零误伤独立拆分模型 + 33 符文自由矩阵" },
  { id: "guides", label: "寻路与任务指引", subtitle: "入口/小站/七墓符文/尼拉塞克/任务书/预设箭头" },
  { id: "env", label: "照明、箱子与怪物", subtitle: "角色光源/去雾提亮/去熔岩/翻箱火焰/危险怪提醒" },
  { id: "eyecare", label: "护眼与技能特效", subtitle: "马赛克刺客/法师护眼 + 3.0 术士与弹道特效" },
  { id: "buffs", label: "Buff 视觉监控", subtitle: "无需 -txt 的无声状态指示灯（Buff在=亮，断=灭）" },
  { id: "ui", label: "界面、方块与工具", subtitle: "自动迷你方块/经验刻度/仓库9页/公式表/百科/跳片头" },
  { id: "system", label: "版本与启动参数", subtitle: "dataversionbuild 管理、配置导入导出与启动指引" },
];

export const FEATURE_CATALOG: FeatureMeta[] = [
  // === 1. Strings ===
  {
    kind: "bool",
    key: "will_rune_numbers",
    category: "strings",
    title: "符文编号 (#01 ~ #33)",
    desc: "为全部 33 种符文添加数字序号标注，快速识别高低号。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_rune_recipes",
    category: "strings",
    title: "10#+ 符文升级合成公式",
    desc: "在 10# 及以上符文名称上方显示合成下一级所需宝石配方。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_unique_max_rolls",
    category: "strings",
    title: "暗金 / 套装 MAX 变量备注",
    desc: "覆盖 448 件有浮动属性的暗金与套装装备（同步 3.0/3.4.0 术士新暗金）。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_runeword_max_rolls",
    category: "strings",
    title: "符文之语 MAX 变量备注",
    desc: "全部浮动属性符文之语显示满变参考值（含权威/虚空/女巫团/警戒/仪式）。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_stat_abbreviations",
    category: "strings",
    title: "装备属性英文缩写 (STR / EDmg / FCR...)",
    desc: "在 155 条词缀后附加英文缩写，方便与 [MAX:...] 快速对照是否满变。",
    origin: "Will",
  },
  {
    kind: "select",
    key: "superior_style",
    category: "strings",
    title: "“精良 / 特等”底材词缀风格",
    desc: "控制超强底材名称的突出样式。",
    origin: "融合",
    options: [
      { value: "will_purple_postfix", label: "Will 紫色后置（推荐）", desc: "词缀改亮紫色并后置，如“统治者板甲 精良”" },
      { value: "mz_mod_bracket", label: "MzMod 括号前置", desc: "显示为 “[精良]” / “[特等]” / “[Superior]”" },
      { value: "vanilla", label: "保持原版", desc: "不做特殊高亮" },
    ],
  },
  {
    kind: "bool",
    key: "will_base_tier",
    category: "strings",
    title: "装备底材品阶备注 (|普 / |扩 / |精)",
    desc: "全部 510 种武器/防具/魔典底材显示普通、扩展、精华品阶。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_base_weight",
    category: "strings",
    title: "盔甲 / 盾牌 / 魔典负重备注 (轻/中/重)",
    desc: "紧跟品阶显示轻甲/中甲/重甲，一眼避开降移速的重甲底材。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_base_sockets_def",
    category: "strings",
    title: "热门底材有用孔数 & 满防备注",
    desc: "81 种常用底材标注实用孔数与有形/无形最高防御，如 [底34孔:524/E786]。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_star_marks",
    category: "strings",
    title: "项链 / 戒指 / 珠宝 / 4种头环 ★ 星标",
    desc: "给名字短小容易漏捡的戒指、护符、珠宝、头环/宝冠/头冠/权冠加 ★ 醒目标记。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_charm_tags",
    category: "strings",
    title: "护身符紫色 SC / LC / GC 标注",
    desc: "在小型/大型/特大护身符名称后追加紫色英文缩写。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_gem_red_color",
    category: "strings",
    title: "全品质宝石名称红色高亮",
    desc: "所有品质宝石及头骨宝石统一显示为醒目红色。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_gem_rune_recipes",
    category: "strings",
    title: "低级宝石标注对应符文升级配方",
    desc: "在碎裂/瑕疵/普通宝石上方标注 [+#11x3] 等对应符文，方便判断是否捡取。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_key_essence_shard_tags",
    category: "strings",
    title: "红门钥匙 / 洗点精华 / 3.0 碎片 A1~A5 产地备注",
    desc: "红门三钥匙、四精华、世界之石碎片、先祖雕像标注对应章节。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_short_potions_misc",
    category: "strings",
    title: "药水 / 卷轴 / 金币名称两字精简",
    desc: "全效活力药水改紫色“大紫”，其余药水/卷轴缩短为超红/超蓝/回城/鉴定/金，减少遮挡。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_map_levels",
    category: "strings",
    title: "全 119 张地图三难度等级 + 任务提示",
    desc: "地图名后显示 [普通/噩梦/地狱] 区域等级（如 [28/58/85]），并在荒废神殿提示蓝伊森之书。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_dclone_progress",
    category: "strings",
    title: "超级迪亚波罗（黑毛）[1/6]~[6/6] 进度提示",
    desc: "世界事件公告前直接标出当前阶段序号。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_herald_highlight",
    category: "strings",
    title: "3.0 恐怖使者紫色高亮 + |T1~T5 阶级标注",
    desc: "恐怖使者提示紫字醒目，名字显示 T1~T5 等级阶位。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_chronicle_tw_fix",
    category: "strings",
    title: "修复繁体中文编年史收集时间不显示 Bug",
    desc: "修正官方繁体时间戳全角逗号导致的显示异常。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "mzmod_english_names",
    category: "strings",
    title: "暗金 / 套装 / 符文之语 / 符文追加英文原名",
    desc: "在保留简体中文的同时附加英文原名（如 Harlequin Crest、Ber #30），方便查攻略与交易。",
    origin: "MzMod",
  },
  {
    kind: "bool",
    key: "mzmod_enus_annotations",
    category: "strings",
    title: "英文界面同步支持 MAX、底材品阶与符文配方",
    desc: "如果切换英文客户端游玩，也能看到完整的 MAX 与底材标注。",
    origin: "MzMod",
  },
  {
    kind: "bool",
    key: "jcy_item_commentary",
    category: "strings",
    title: "暗金 / 套装趣味点评与吐槽文案 (224 条)",
    desc: "整合 JCY 的装备外号、用途点评与经典吐槽（如军帽、格里芬、泰瑞尔、乔丹等，简繁双语）。",
    origin: "JCY",
    badge: "吐槽文案",
  },
  {
    kind: "bool",
    key: "jcy_runeword_commentary",
    category: "strings",
    title: "符文之语实用点评与吐槽文案 (72 条)",
    desc: "整合 JCY 对精神、眼光、谜团、马赛克、野兽等符文之语的点评与吐槽（简繁双语）。",
    origin: "JCY",
    badge: "吐槽文案",
  },
  {
    kind: "bool",
    key: "jcy_high_rune_box",
    category: "strings",
    title: "29#+ 高号符文超大边框 (┗━━━┛)",
    desc: "29# 瑟 ~ 33# 佐德在地面显示超大醒目橙色方框，绝不错过任何大号。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_elite_curse_aura_highlight",
    category: "strings",
    title: "精英怪“施加诅咒 / 灵气强化”紫字警示",
    desc: "遇到伤害加深/狂热/审判等危险精英词条时紫字醒目提示。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "ground_socket_eth_colors",
    category: "strings",
    title: "地面有孔（淡紫）/ 无形（淡青）装备颜色区分",
    desc: "刷图一眼区分普通灰装、有孔底材与无形装备（同时兼容标准字体与大字体模式）。",
    origin: "融合",
  },

  // === 2. Uncensor & icons ===
  {
    kind: "bool",
    key: "will_cn_uncensor_text",
    category: "uncensor",
    title: "还原国服和谐文本（仅国服需要，默认关闭）",
    desc: "写入 chinese-overlay / objects / skills 反和谐文件以还原国服和谐词；国际服/亚服客户端本身无和谐，保持关闭即可。",
    origin: "Will",
    badge: "仅国服",
  },
  {
    kind: "bool",
    key: "will_cn_uncensor_icons",
    category: "uncensor",
    title: "还原国服和谐物品 & 随从图标（仅国服需要，默认关闭）",
    desc: "还原国服被替换的骷髅/鲜血傀儡/白骨盾/头骨宝石等 46 个图标；国际服/亚服无需开启。",
    origin: "Will",
    badge: "仅国服",
  },
  {
    kind: "bool",
    key: "rune_numbered_icons",
    category: "uncensor",
    title: "全 33 种符文替换带编号贴图",
    desc: "背包与仓库中的符文图标直接带有清晰数字序号。",
    origin: "融合",
  },

  // === 3. Drop beams ===
  {
    kind: "select",
    key: "beam_style",
    category: "beams",
    title: "掉落光柱特效风格",
    desc: "控制已勾选的符文/暗金/护符/钥匙/碎片在地面的光柱样式。",
    origin: "融合",
    options: [
      { value: "horadric", label: "经典赫拉迪克光柱（清爽推荐）", desc: "Will / MzMod 同款清晰光柱，简洁不遮挡视野" },
      { value: "jcy_thunder", label: "JCY 超级落雷 + 女武神双光柱", desc: "通天光柱 + 落雷 + 女武神召唤特效，存在感拉满" },
    ],
  },
  {
    kind: "bool",
    key: "beam_small_charm",
    category: "beams",
    title: "小型护身符 (SC) 掉落光柱",
    desc: "所有 SC 掉落时显示光柱提醒。",
    origin: "融合",
  },
  {
    kind: "bool",
    key: "beam_large_charm",
    category: "beams",
    title: "中型护身符 (LC) 掉落光柱",
    desc: "所有 LC 掉落时显示光柱提醒。",
    origin: "MzMod",
  },
  {
    kind: "bool",
    key: "beam_grand_charm",
    category: "beams",
    title: "特大护身符 (GC) 掉落光柱",
    desc: "所有 GC（含技能板、破免板、基德）掉落时显示光柱。",
    origin: "融合",
  },
  {
    kind: "bool",
    key: "beam_jewel",
    category: "beams",
    title: "珠宝 / 彩虹刻面 独立光柱（零误伤完美钻石！）",
    desc: "采用 MzMod 拆分资产 mzmod_jewel，彻底解决 Will 会误让完美钻石发光柱的问题。",
    origin: "MzMod",
    badge: "零误伤",
  },
  {
    kind: "bool",
    key: "beam_annihilus",
    category: "beams",
    title: "毁灭小护身符 (Annihilus) 独立光柱",
    desc: "采用 MzMod 拆分资产，不会误伤墨菲斯托灵魂石。",
    origin: "MzMod",
    badge: "零误伤",
  },
  {
    kind: "bool",
    key: "beam_hellfire_torch",
    category: "beams",
    title: "地狱火炬 (Hellfire Torch) 独立光柱",
    desc: "刷红门掉落火炬时显示醒目光柱。",
    origin: "MzMod",
  },
  {
    kind: "bool",
    key: "beam_sunder_jewels_30",
    category: "beams",
    title: "3.0 六种新暗金碎片/珠宝 独立光柱",
    desc: "覆盖保卫者之霜/石、守护者之光/雷、防御者之火/毒全部 6 种新暗金珠宝。",
    origin: "MzMod",
    badge: "3.0 新增",
  },
  {
    kind: "bool",
    key: "beam_worldstone_shards",
    category: "beams",
    title: "3.0 五种世界之石碎片 掉落光柱",
    desc: "痛苦/毁灭/憎恨/苦痛/恐惧微粒掉落全部高亮光柱。",
    origin: "Will",
    badge: "3.0 新增",
  },
  {
    kind: "bool",
    key: "beam_uber_keys",
    category: "beams",
    title: "红门三钥匙 (A1/A2/A5) 独立光柱",
    desc: "恐惧/憎恨/毁灭之钥拆分独立模型，刷女伯爵/召唤者/尼拉塞克绝不漏捡。",
    origin: "JCY",
  },

  // === 4. Guides ===
  {
    kind: "select",
    key: "entrances_mode",
    category: "guides",
    title: "地下城下楼 / 全幕出入口统一指引光柱",
    desc: "已与全幕地图指引合并统一，全部使用 MzMod 赫拉迪克星光光柱风格（自动去重不叠加）。",
    origin: "融合",
    options: [
      { value: "mz_mod54", label: "MzMod 统一星光柱（默认推荐）", desc: "全部常用下楼入口 + A1~A5 野外/熔炉/传送点指引均统一为 MzMod 赫拉迪克星光柱" },
      { value: "merged_full", label: "全融合 63 处（含额外入口）", desc: "MzMod + JCY 全量扩展入口（均统一为 MzMod 光柱风格）" },
      { value: "will37", label: "Will 经典 37 处核心入口", desc: "仅标注最常用刷图下层入口" },
      { value: "off", label: "关闭入口指引", desc: "保持原版无指引" },
    ],
  },
  {
    kind: "bool",
    key: "highlight_upstairs_entrances",
    category: "guides",
    title: "同时高亮“上楼 / 返回上一层”出口（默认关闭）",
    desc: "默认关闭全部上楼/回城出口高亮，仅指引下楼前进方向；开启后将用 MzMod 光柱高亮所有上楼出口。",
    origin: "融合",
  },
  {
    kind: "select",
    key: "waypoints_mode",
    category: "guides",
    title: "传送小站长距指引光柱",
    desc: "方便开荒或跑图时隔屏发现小站位置。",
    origin: "融合",
    options: [
      { value: "mz_mod15", label: "MzMod 全 15 处小站（推荐）", desc: "比 Will 多地狱内部与沙漠山谷 2 处小站" },
      { value: "will13", label: "Will 13 处小站", desc: "Will 原版小站光柱样式" },
      { value: "off", label: "关闭小站指引", desc: "保持原版" },
    ],
  },
  {
    kind: "bool",
    key: "mzmod_tomb_symbols",
    category: "guides",
    title: "A2 塔拉夏七墓入口巨型发光符文",
    desc: "在术士峡谷 7 座古墓上方投影巨型符文，远距离一眼认出真古墓。",
    origin: "MzMod",
  },
  {
    kind: "bool",
    key: "mzmod_nihlathak_guide",
    category: "guides",
    title: "A5 尼拉塞克大厅（痛楚之厅）方向光柱指引",
    desc: "进痛楚之厅直接用光柱标明尼拉塞克所在象限，刷毁灭之钥效率翻倍。",
    origin: "MzMod",
  },
  {
    kind: "bool",
    key: "horazon_journal_guide",
    category: "guides",
    title: "A2 神秘避难所召唤者（赫拉森日记）方向光柱",
    desc: "在神秘避难所远距离指引召唤者平台位置。",
    origin: "融合",
  },
  {
    kind: "bool",
    key: "mzmod_quest_book_glow",
    category: "guides",
    title: "A3 蓝伊森之书 & A1 高塔发霉典籍 定制发光特效",
    desc: "给两个任务书架添加专属柔和发光光柱，进门瞬间定位。",
    origin: "MzMod",
  },
  {
    kind: "bool",
    key: "jcy_preset_act1",
    category: "guides",
    title: "A1 野外边界 / 墓穴入口额外指引（统一 MzMod 光柱）",
    desc: "为第一幕部分野外出口与墓穴入口添加与 MzMod 统一风格的赫拉迪克光柱指引。",
    origin: "融合",
  },
  {
    kind: "bool",
    key: "jcy_preset_act2",
    category: "guides",
    title: "A2 召唤者 / 古墓 / 虫洞额外指引（统一 MzMod 光柱）",
    desc: "为第二幕关键地图添加统一 MzMod 风格的赫拉迪克光柱指引。",
    origin: "融合",
  },
  {
    kind: "bool",
    key: "jcy_preset_act3",
    category: "guides",
    title: "A3 崔凡克 / 憎恨囚牢额外指引（统一 MzMod 光柱）",
    desc: "增强老墨三层入口与崔凡克区域方向提示，统一为 MzMod 光柱风格。",
    origin: "融合",
  },
  {
    kind: "bool",
    key: "jcy_preset_act4",
    category: "guides",
    title: "A4 混沌避难所 / 地狱熔炉额外指引（统一 MzMod 光柱）",
    desc: "为第四幕野外边界与地狱熔炉提供统一 MzMod 风格的赫拉迪克光柱指引。",
    origin: "融合",
  },
  {
    kind: "bool",
    key: "jcy_preset_act5",
    category: "guides",
    title: "A5 巴尔毁灭王座 / 野蛮人神殿额外指引（统一 MzMod 光柱）",
    desc: "为世界之石要塞下层与王座通道提供统一 MzMod 光柱指引（与尼拉塞克指引无冲突共存）。",
    origin: "融合",
  },
  {
    kind: "bool",
    key: "jcy_cain_aura",
    category: "guides",
    title: "城镇迪卡·凯恩脚下狂热光环（默认关闭）",
    desc: "默认还原原版无光环外观；开启后在凯恩脚下显示狂热光环以便快速定位。",
    origin: "JCY",
  },

  // === 5. Env & Monsters ===
  {
    kind: "bool",
    key: "will_player_light",
    category: "env",
    title: "全 8 职业角色自带大范围照明光源（含术士）",
    desc: "给亚马逊~术士全部 8 个职业挂载半径 150 柔和白光，照亮幽暗地牢。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "jcy_env_daylight_nofog",
    category: "env",
    title: "全 197 张地图去雾全局提亮",
    desc: "消除全部场景浓雾并拉高全局光照（若同时开 Will 角色光源会非常亮，可按喜好二选一）。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_remove_vignette",
    category: "env",
    title: "去除屏幕四周暗角黑边",
    desc: "替换透明 vignette 贴图，视野更通透。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_act4_remove_lava",
    category: "env",
    title: "A4 火焰之河移除熔岩流动模型",
    desc: "清空 320 个熔岩模型，刷混沌/火焰之河大幅护眼且提升帧率。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "will_clickable_chests",
    category: "env",
    title: "箱子 / 超级箱子火焰高亮 (48 种)",
    desc: "给各类普通箱子与 LK/TZ 超级箱子加紫色火焰特效，翻箱子绝不遗漏。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_clickable_racks",
    category: "env",
    title: "武器架 & 盔甲架火焰高亮 (8 种)",
    desc: "快速定位刷底材/暗金的武器架与盔甲架。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_clickable_caskets_corpses",
    category: "env",
    title: "石棺 / 坟墓 / 可翻找尸体火焰高亮 (53 种)",
    desc: "给石棺、木乃伊棺、死去的守卫等可交互物件加火焰高亮。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "will_clickable_destructibles_misc",
    category: "env",
    title: "罐子 / 木桶 / 篮子 / 书架 / 石堆等火焰高亮 (69 种)",
    desc: "开启后场景里所有可打碎/可翻找的小杂物都会冒火（嫌太花可关闭）。",
    origin: "Will",
  },
  {
    kind: "bool",
    key: "jcy_monster_danger_mark",
    category: "env",
    title: "高危怪物红标警示（电鬼 / 血王）",
    desc: "在灵魂电鬼（Willowisp）与狂暴血王（Blood Lord）头顶显示危险警示粒子。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_monster_light",
    category: "env",
    title: "怪物与 Boss 自带微照明光源 (118 种)",
    desc: "让暗处敌人与 Boss 轮廓更容易看清。",
    origin: "JCY",
  },

  // === 6. Eye care & skill VFX ===
  {
    kind: "select",
    key: "assassin_eyecare",
    category: "eyecare",
    title: "武学 / 马赛克刺客护眼强度",
    desc: "大幅缓解凤凰击、火拳、雷电爪、寒冰刃连发时的满屏闪光与掉帧。",
    origin: "融合",
    options: [
      { value: "mz_mod_soft", label: "MzMod 柔和护眼（推荐）", desc: "保留轻微打击轨迹反馈，不盲打且完全不刺眼" },
      { value: "jcy_extreme", label: "JCY 极致清空", desc: "彻底屏蔽马赛克所有爆炸/火墙/闪电/陨石特效，最省显卡" },
      { value: "off", label: "保持原版", desc: "不做任何削弱" },
    ],
  },
  {
    kind: "bool",
    key: "eyecare_sorc_thunderstorm",
    category: "eyecare",
    title: "法师雷云风暴去闪光护眼",
    desc: "移除雷云风暴施法瞬间的全屏刺眼闪光并精简雷击落雷宽度。",
    origin: "MzMod",
  },
  {
    kind: "bool",
    key: "eyecare_sorc_blizzard_nova",
    category: "eyecare",
    title: "法师暴风雪 / 新星杂乱粒子精简",
    desc: "隐藏暴风雪中心白雾与部分多余新星粒子，画面更清晰。",
    origin: "融合",
  },
  {
    kind: "bool",
    key: "jcy_warlock_skill_vfx",
    category: "eyecare",
    title: "3.0 术士技能视觉优化",
    desc: "优化术士启示录、火焰波、火焰环、滞缓封印等技能粒子，更清晰护眼。",
    origin: "JCY",
    badge: "3.0 新增",
  },
  {
    kind: "bool",
    key: "jcy_paladin_hammer_vfx",
    category: "eyecare",
    title: "圣骑士祝福之锤视觉增强",
    desc: "给祝锤增加清晰轨迹特效，方便走位判断命中圈。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_missile_projectiles",
    category: "eyecare",
    title: "弓箭 / 标枪 / 飞刀弹道醒目化",
    desc: "让敌我射出的箭矢、吹箭、标枪、骨刺更清晰易躲避。",
    origin: "JCY",
  },

  // === 7. Native Buff Visual Monitors (No -txt) ===
  {
    kind: "bool",
    key: "buff_barb_warcries",
    category: "buffs",
    title: "野蛮人：战斗体制(BO) / 战斗指挥(BC) / 大叫 / 狂乱",
    desc: "在角色身上显示清晰战吼专属图标粒子——BO/BC 在就亮，一断立刻消失，无需听音！",
    origin: "JCY",
    badge: "免 -txt 替代",
  },
  {
    kind: "bool",
    key: "buff_sorc_armors_es",
    category: "buffs",
    title: "法师：能量护盾(ES) / 三冰甲 / 附魔 / 雷云风暴",
    desc: "ES 或冰甲激活时显示高辨识度状态光环，盾破或到期一眼可见。",
    origin: "JCY",
    badge: "免 -txt 替代",
  },
  {
    kind: "bool",
    key: "buff_sin_fade_bos",
    category: "buffs",
    title: "刺客：影散 (Fade) / 速度爆发 (BoS)",
    desc: "清晰区分影散与速度爆发持续状态，断档瞬间察觉。",
    origin: "JCY",
    badge: "免 -txt 替代",
  },
  {
    kind: "bool",
    key: "buff_sin_ma_charges",
    category: "buffs",
    title: "刺客：6 种武学聚气 1~3 球独立可视化",
    desc: "凤凰/火拳/雷爪/冰刃/虎击/眼镜蛇 1/2/3 层聚气球清晰分层显示，马赛克连踢神器。",
    origin: "JCY",
    badge: "免 -txt 替代",
  },
  {
    kind: "bool",
    key: "buff_necro_bone_armor",
    category: "buffs",
    title: "死灵法师：白骨装甲 (Bone Armor)",
    desc: "骨甲存在时显示清晰护盾光环，被打碎一眼看到及时补甲。",
    origin: "JCY",
    badge: "免 -txt 替代",
  },
  {
    kind: "bool",
    key: "buff_druid_forms_armor",
    category: "buffs",
    title: "德鲁伊：旋风装甲 / 狂怒 (1~5层) / 熊印 / 狼印",
    desc: "元素德旋风甲与变身德印记层数可视化提示。",
    origin: "JCY",
    badge: "免 -txt 替代",
  },
  {
    kind: "bool",
    key: "buff_warlock_native",
    category: "buffs",
    title: "3.0 术士原生 Buff：吞噬 / 灵能护盾 / 魔能爆 / 饱食",
    desc: "基于 3.0 原生 overlay 槽位，无需 -txt 即可持续高亮术士核心防御与输出状态。",
    origin: "JCY",
    badge: "3.0 免 -txt",
  },
  {
    kind: "bool",
    key: "buff_shrines_exp_stamina",
    category: "buffs",
    title: "通用：经验祭坛高亮提示",
    desc: "高亮经验祭坛（含光柱与护盾圈），方便一眼识别；保持耐力祭坛完全原版（无音效与特效改动）。",
    origin: "JCY",
  },

  // === 8. UI & Tools ===
  {
    kind: "select",
    key: "mini_cube_mode",
    category: "ui",
    title: "迷你赫拉迪克方块模式",
    desc: "实时查看与快速存取方块内物品（不兼容大字体模式）。",
    origin: "融合",
    options: [
      { value: "mz_mod_auto_bottom_right", label: "MzMod 右下角 + 进图自动打开（推荐）", desc: "贴合右下角不挡视线，进房自动展开，手柄端也带切换键" },
      { value: "will_right_manual", label: "Will 右侧中部（手动点开）", desc: "需点击背包里的方块按钮打开，保持 Will 原位置" },
      { value: "jcy_linked_inventory", label: "JCY 随背包联动迷你方块", desc: "打开背包时自动同步弹出，关背包自动隐藏" },
      { value: "off", label: "关闭迷你方块", desc: "恢复原版背包" },
    ],
  },
  {
    kind: "bool",
    key: "mzmod_exp_bar_ticks",
    category: "ui",
    title: "底部经验条 10%~90% 百分比刻度数字",
    desc: "直接把每 10% 进度数字印在经验条上，95+ 冲级极实用。",
    origin: "MzMod",
  },
  {
    kind: "bool",
    key: "mzmod_dark_health_orb",
    category: "ui",
    title: "MzMod 护眼暗色血球风格",
    desc: "将鲜红血球调暗偏蓝黑护眼风；关闭则保持经典的红血蓝魔。",
    origin: "MzMod",
  },
  {
    kind: "select",
    key: "monster_health_bar",
    category: "ui",
    title: "顶部怪物血条样式",
    desc: "自定义屏幕顶部目标怪物血条外观。",
    origin: "融合",
    options: [
      { value: "mz_mod", label: "MzMod 加宽清爽血条（推荐，支持手柄）", desc: "暗红半透明大字居中，观感最干练" },
      { value: "jcy1", label: "JCY 样式 1（简约）", desc: "JCY 轻量精简怪物血条" },
      { value: "jcy2", label: "JCY 样式 2（带独立边框）", desc: "普通/暗金怪独立贴图边框" },
      { value: "jcy3", label: "JCY 样式 3（大号增强）", desc: "更宽更醒目的重度血条" },
      { value: "vanilla", label: "保持原版血条", desc: "不修改怪物血条" },
    ],
  },
  {
    kind: "bool",
    key: "mzmod_hireables_panel",
    category: "ui",
    title: "佣兵 & 召唤物头像半透明与间距优化",
    desc: "左上角佣兵与召唤物头像更紧凑不挡画面。",
    origin: "MzMod",
  },
  {
    kind: "bool",
    key: "mzmod_custom_font",
    category: "ui",
    title: "内嵌准圆体中文字体 (Dream-ZhunYuanGBT)",
    desc: "替换原版细锯齿中文字体，装备词条阅读体验显著提升。",
    origin: "MzMod",
  },
  {
    kind: "bool",
    key: "jcy_stash_9pages",
    category: "ui",
    title: "JCY 融合储物箱 & 共享 9 页直达（实验性，默认关闭）",
    desc: "将 3.4 原生储物箱替换为 JCY 4 页签融合仓库（个人/共享/符文之语/融合仓库）；保持关闭则使用 3.4 原生对齐的储物箱与材料页签。",
    origin: "JCY",
    badge: "覆盖原生仓库",
  },
  {
    kind: "bool",
    key: "jcy_mini_buttons",
    category: "ui",
    title: "悬浮快捷工具栏（好友/设置/百科/编年史，默认关闭）",
    desc: "在屏幕中右侧悬浮 4 个快捷图标（默认关闭保持清爽；知识卷轴已直接整合到右下角迷你方块上方）。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_mini_stash_button",
    category: "ui",
    title: "快捷工具栏额外显示“远程看储物箱”按钮（默认关闭）",
    desc: "仅在开启快捷工具栏时生效；默认关闭以避免误打开储物箱。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_inventory_formulas",
    category: "ui",
    title: "背包内置 6 套合成公式速查表（金额栏右侧）",
    desc: "悬停即查：符文升级、赌孔洗孔、装备升级、手工橙装、洗炼修复、3.0 破免板升级。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_merc_gear_table",
    category: "ui",
    title: "雇佣兵面板内置 Lv1~98 力敏抗与穿装表",
    desc: "打开佣兵面板即可查阅各等级力量/敏捷/全抗及常用武器防具穿戴等级。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_encyclopedia_panel",
    category: "ui",
    title: "游戏内暗黑百科全书（知识卷轴按钮位于迷你方块转化上方）",
    desc: "点击右下角迷你方块转化按钮上方的知识卷轴，随时查阅符文之语大全、蓝黄词缀表、各职业 FCR/FHR/IAS 档位表。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_persistent_res_bar",
    category: "ui",
    title: "屏幕常驻角色抗性 / 属性状态条",
    desc: "不用开人物面板就能实时看到当前四抗与属性（喜欢画面极简可关闭）。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_weapon_swap_indicator",
    category: "ui",
    title: "正副手武器状态指示标（罗马数字 I/II，只读，左下角）",
    desc: "左下角只读状态灯：按 W 切副手时显示 II、主手显示 I（不可点击，默认开启）。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_alt_show_items_indicator",
    category: "ui",
    title: "Alt 显物状态指示标（睁眼/闭眼双态，只读，左下角）",
    desc: "左下角只读状态灯：开启显示地面物品时为金色睁眼，关闭时切换为灰暗闭眼（不再消失，默认开启）。",
    origin: "融合",
  },
  {
    kind: "bool",
    key: "jcy_party_extra",
    category: "ui",
    title: "增强组队状态面板",
    desc: "扩展队友信息与快捷互动按钮。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_quick_remake_difficulty",
    category: "ui",
    title: "暂停菜单一键重开地狱 & 主界面三难度直选",
    desc: "离线/单机刷图神器，选人页面直接点普通/噩梦/地狱按钮进房。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "jcy_skip_intro_videos",
    category: "ui",
    title: "跳过全部开场动画与过场视频",
    desc: "0 字节静音视频覆盖，双击战网秒进选人界面。",
    origin: "JCY",
  },
  {
    kind: "bool",
    key: "kqmod_main_menu_badge",
    category: "ui",
    title: "主菜单显示 KQMod 版本信息按钮",
    desc: "在游戏主菜单左侧显示 KQMod 状态入口，方便确认 Mod 已正确加载。",
    origin: "融合",
  },
];

import React, { useEffect, useMemo, useRef, useState } from "react";
import {
  Check,
  Copy,
  Download,
  Flame,
  FolderOpen,
  Play,
  RefreshCw,
  Search,
  Sparkles,
  Upload,
} from "lucide-react";
import {
  applySettings,
  detectClientBuild,
  getAppState,
  getPreset,
  openModFolder,
} from "./api";
import {
  CATEGORIES,
  FEATURE_CATALOG,
  RUNE_LIST,
  type ApplyReport,
  type AppStateResponse,
  type CategoryId,
  type FeatureMeta,
  type KqModSettings,
} from "./types";

const PRESETS = [
  { id: "recommended", label: "推荐全能" },
  { id: "full_power", label: "极致全开" },
  { id: "will_enhanced", label: "Will 原味增强" },
  { id: "minimal", label: "极简清爽" },
];

export default function App() {
  const [appState, setAppState] = useState<AppStateResponse | null>(null);
  const [settings, setSettings] = useState<KqModSettings | null>(null);
  const [savedSnapshot, setSavedSnapshot] = useState<string>("");
  const [activeCategory, setActiveCategory] = useState<CategoryId>("strings");
  const [search, setSearch] = useState("");
  const [busy, setBusy] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [lastReport, setLastReport] = useState<ApplyReport | null>(null);
  const [copiedCmd, setCopiedCmd] = useState<string | null>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    (async () => {
      try {
        const st = await getAppState();
        setAppState(st);
        setSettings(st.settings);
        setSavedSnapshot(JSON.stringify(st.settings));
      } catch (err) {
        setErrorMsg(String(err));
      }
    })();
  }, []);

  const isDirty = useMemo(() => {
    if (!settings) return false;
    return JSON.stringify(settings) !== savedSnapshot;
  }, [settings, savedSnapshot]);

  const updateField = <K extends keyof KqModSettings>(key: K, value: KqModSettings[K]) => {
    setSettings((prev) => (prev ? { ...prev, [key]: value } : prev));
  };

  const toggleRune = (idx: number) => {
    setSettings((prev) => {
      if (!prev) return prev;
      const next = [...prev.rune_beams];
      next[idx] = !next[idx];
      return { ...prev, rune_beams: next };
    });
  };

  const setRuneRange = (minRune1Based: number) => {
    setSettings((prev) => {
      if (!prev) return prev;
      const next = RUNE_LIST.map((r) => r.num >= minRune1Based);
      return { ...prev, rune_beams: next };
    });
  };

  const setCategoryAllBools = (cat: CategoryId, value: boolean) => {
    setSettings((prev) => {
      if (!prev) return prev;
      const patch: Partial<KqModSettings> = {};
      for (const f of FEATURE_CATALOG) {
        if (f.category === cat && f.kind === "bool") {
          (patch as Record<string, boolean>)[f.key] = value;
        }
      }
      return { ...prev, ...patch };
    });
  };

  const handleApply = async () => {
    if (!settings) return;
    setBusy(true);
    setErrorMsg(null);
    try {
      const report = await applySettings(settings);
      setLastReport(report);
      setSavedSnapshot(JSON.stringify(settings));
      setAppState((prev) =>
        prev
          ? {
              ...prev,
              mpq_exists: true,
              managed_file_count: report.total_managed,
              settings,
            }
          : prev
      );
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleLoadPreset = async (presetId: string) => {
    setErrorMsg(null);
    try {
      const preset = await getPreset(presetId);
      setSettings(preset);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleCopy = async (cmd: string) => {
    try {
      await navigator.clipboard.writeText(cmd);
      setCopiedCmd(cmd);
      setTimeout(() => setCopiedCmd(null), 1600);
    } catch {
      // ignore clipboard errors
    }
  };

  const handleExportJson = () => {
    if (!settings) return;
    const blob = new Blob([JSON.stringify(settings, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "kqmod-settings-export.json";
    a.click();
    URL.revokeObjectURL(url);
  };

  const handleImportJson = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file || !settings) return;
    const reader = new FileReader();
    reader.onload = () => {
      try {
        const parsed = JSON.parse(String(reader.result));
        const incoming = parsed.settings ?? parsed;
        setSettings({ ...settings, ...incoming });
        setErrorMsg(null);
      } catch (err) {
        setErrorMsg(`导入配置失败: ${String(err)}`);
      }
    };
    reader.readAsText(file);
    e.target.value = "";
  };

  const categoryCounts = useMemo(() => {
    const map: Record<string, { on: number; total: number }> = {};
    for (const c of CATEGORIES) {
      map[c.id] = { on: 0, total: 0 };
    }
    if (!settings) return map;
    for (const f of FEATURE_CATALOG) {
      map[f.category].total += 1;
      const val = settings[f.key];
      const active =
        f.kind === "bool"
          ? Boolean(val)
          : val !== "off" && val !== "vanilla";
      if (active) map[f.category].on += 1;
    }
    // Count 33 runes as 1 composite indicator in beams
    map.beams.total += 1;
    if (settings.rune_beams.some(Boolean)) map.beams.on += 1;
    return map;
  }, [settings]);

  const normalizedQuery = search.trim().toLowerCase();

  const visibleFeatures = useMemo(() => {
    if (normalizedQuery) {
      return FEATURE_CATALOG.filter(
        (f) =>
          f.title.toLowerCase().includes(normalizedQuery) ||
          f.desc.toLowerCase().includes(normalizedQuery) ||
          f.origin.toLowerCase().includes(normalizedQuery) ||
          f.key.toLowerCase().includes(normalizedQuery) ||
          (f.kind === "bool" && f.badge?.toLowerCase().includes(normalizedQuery))
      );
    }
    return FEATURE_CATALOG.filter((f) => f.category === activeCategory);
  }, [activeCategory, normalizedQuery]);

  const currentCatMeta = CATEGORIES.find((c) => c.id === activeCategory)!;
  const activeRuneCount = settings ? settings.rune_beams.filter(Boolean).length : 0;

  if (!settings) {
    return (
      <div className="app-shell" style={{ alignItems: "center", justifyContent: "center", padding: 32 }}>
        <h2 style={{ color: "var(--gold-bright)" }}>KQMod 配置控制器</h2>
        {errorMsg ? (
          <p className="toast-err">{errorMsg}</p>
        ) : (
          <p style={{ color: "var(--text-muted)" }}>正在加载 KQMod 配置与素材清单...</p>
        )}
      </div>
    );
  }

  const renderFeature = (f: FeatureMeta) => {
    if (f.kind === "bool") {
      const checked = Boolean(settings[f.key]);
      return (
        <div key={f.key} className={`feature-card ${checked ? "enabled" : ""}`}>
          <div>
            <div className="feature-title-row">
              <span className="feature-title">{f.title}</span>
              <span className={`origin-tag origin-${f.origin}`}>{f.origin}</span>
              {f.badge && <span className="extra-badge">{f.badge}</span>}
            </div>
            <div className="feature-desc">{f.desc}</div>
          </div>
          <label className="switch">
            <input
              type="checkbox"
              checked={checked}
              onChange={(e) => updateField(f.key, e.target.checked as never)}
            />
            <span className="slider" />
          </label>
        </div>
      );
    }

    const currentVal = String(settings[f.key]);
    return (
      <div key={f.key} className="feature-card select-card enabled">
        <div>
          <div className="feature-title-row">
            <span className="feature-title">{f.title}</span>
            <span className={`origin-tag origin-${f.origin}`}>{f.origin}</span>
          </div>
          <div className="feature-desc">{f.desc}</div>
        </div>
        <div className="select-options">
          {f.options.map((opt) => (
            <button
              key={opt.value}
              type="button"
              className={`select-option ${currentVal === opt.value ? "selected" : ""}`}
              onClick={() => updateField(f.key, opt.value as never)}
            >
              <div className="select-option-label">{opt.label}</div>
              <div className="select-option-desc">{opt.desc}</div>
            </button>
          ))}
        </div>
      </div>
    );
  };

  return (
    <div className="app-shell">
      {/* Top Bar */}
      <header className="topbar">
        <div className="brand">
          <div className="brand-icon">
            <Flame size={20} />
          </div>
          <div>
            <h1>KQMod 配置控制器</h1>
            <div className="brand-sub">
              基于 Will v3.4.0.1 · 整合 MzMod + JCY 纯前端全功能（免 -txt）
            </div>
          </div>
        </div>

        <div className="topbar-actions">
          <button
            type="button"
            className="btn"
            onClick={() => handleCopy("-mod KQMod")}
            title="复制战网启动参数"
          >
            {copiedCmd === "-mod KQMod" ? <Check size={14} /> : <Copy size={14} />}
            复制启动参数 (-mod KQMod)
          </button>
          <button type="button" className="btn" onClick={() => openModFolder()}>
            <FolderOpen size={14} />
            打开 Mod 目录
          </button>
          <button
            type="button"
            className="btn btn-primary"
            disabled={busy}
            onClick={handleApply}
          >
            {busy ? <RefreshCw size={15} /> : <Play size={15} />}
            {busy ? "正在生成..." : "应用并生成 KQMod.mpq"}
            {isDirty && <span className="dirty-dot" title="有未保存改动" />}
          </button>
        </div>
      </header>

      {/* Preset Bar */}
      <div className="preset-bar">
        <div className="preset-group">
          <span className="preset-label">
            <Sparkles size={12} style={{ verticalAlign: "-2px", marginRight: 4 }} />
            快捷预设：
          </span>
          {PRESETS.map((p) => (
            <button
              key={p.id}
              type="button"
              className="preset-pill"
              onClick={() => handleLoadPreset(p.id)}
            >
              {p.label}
            </button>
          ))}
          <button type="button" className="preset-pill" onClick={handleExportJson}>
            <Download size={11} style={{ verticalAlign: "-1px", marginRight: 3 }} />
            导出 JSON
          </button>
          <button
            type="button"
            className="preset-pill"
            onClick={() => fileInputRef.current?.click()}
          >
            <Upload size={11} style={{ verticalAlign: "-1px", marginRight: 3 }} />
            导入 JSON
          </button>
          <input
            ref={fileInputRef}
            type="file"
            accept=".json"
            style={{ display: "none" }}
            onChange={handleImportJson}
          />
        </div>

        <div className="status-pills">
          <span className="status-chip">
            Build <strong>{settings.data_version_build}</strong>
          </span>
          <span className="status-chip">
            托管文件 <strong>{appState?.managed_file_count ?? 0}</strong>
          </span>
          <span className="status-chip">
            {isDirty ? "● 有未应用改动" : "✓ 已同步"}
          </span>
        </div>
      </div>

      {/* Main Workspace */}
      <div className="workspace">
        <aside className="sidebar">
          <div className="search-box">
            <Search size={14} className="search-icon" />
            <input
              className="search-input"
              placeholder="搜索开关（如：护眼、吐槽、符文）"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
            />
          </div>
          <nav className="nav-list">
            {CATEGORIES.map((cat) => {
              const c = categoryCounts[cat.id];
              const isAct = !normalizedQuery && activeCategory === cat.id;
              return (
                <button
                  key={cat.id}
                  type="button"
                  className={`nav-item ${isAct ? "active" : ""}`}
                  onClick={() => {
                    setSearch("");
                    setActiveCategory(cat.id);
                  }}
                >
                  <span>{cat.label}</span>
                  {cat.id !== "system" && (
                    <span className="nav-count">
                      {c.on}/{c.total}
                    </span>
                  )}
                </button>
              );
            })}
          </nav>
        </aside>

        <main className="content">
          {normalizedQuery ? (
            <>
              <div className="section-header">
                <div>
                  <h2>搜索结果：“{search}”</h2>
                  <p>共找到 {visibleFeatures.length} 个匹配的功能开关</p>
                </div>
                <button type="button" className="btn btn-sm" onClick={() => setSearch("")}>
                  清除搜索
                </button>
              </div>
              <div className="feature-grid">
                {visibleFeatures.map(renderFeature)}
                {visibleFeatures.length === 0 && (
                  <p style={{ color: "var(--text-muted)" }}>没有匹配的功能项，请换个关键词试试。</p>
                )}
              </div>
            </>
          ) : activeCategory === "system" ? (
            <>
              <div className="section-header">
                <div>
                  <h2>{currentCatMeta.label}</h2>
                  <p>{currentCatMeta.subtitle}</p>
                </div>
              </div>

              <div className="system-box">
                <h3>游戏数据版本号 (dataversionbuild.txt)</h3>
                <p className="feature-desc" style={{ marginBottom: 10 }}>
                  暴雪更新客户端时，可点“自动检测客户端版本”直接从本地 .build.info 读取最新版本号再点应用。
                </p>
                <div style={{ display: "flex", gap: 10, alignItems: "center", flexWrap: "wrap" }}>
                  <input
                    className="text-input"
                    value={settings.data_version_build}
                    onChange={(e) => updateField("data_version_build", e.target.value)}
                  />
                  <button
                    type="button"
                    className="btn"
                    onClick={async () => {
                      try {
                        const ver = await detectClientBuild();
                        updateField("data_version_build", ver);
                        setErrorMsg(null);
                      } catch (err) {
                        setErrorMsg(String(err));
                      }
                    }}
                  >
                    <RefreshCw size={14} />
                    自动检测客户端版本
                  </button>
                </div>
              </div>

              <div className="system-box">
                <h3>战网启动参数（纯 -mod，无需 -txt）</h3>
                <p className="feature-desc">
                  在战网客户端点击“开始游戏”右侧齿轮 → 游戏设定 → 勾选“额外命令行参数”，填入：
                </p>
                <div className="code-line">
                  <span>-mod KQMod</span>
                  <button
                    type="button"
                    className="btn btn-sm"
                    onClick={() => handleCopy("-mod KQMod")}
                  >
                    {copiedCmd === "-mod KQMod" ? "已复制" : "复制（亚服/国际服推荐）"}
                  </button>
                </div>
                <div className="code-line">
                  <span>-mod KQMod -assettestmode 1</span>
                  <button
                    type="button"
                    className="btn btn-sm"
                    onClick={() => handleCopy("-mod KQMod -assettestmode 1")}
                  >
                    {copiedCmd === "-mod KQMod -assettestmode 1" ? "已复制" : "复制（仅国服需要）"}
                  </button>
                </div>
              </div>

              <div className="system-box">
                <h3>当前路径信息</h3>
                <div className="feature-desc">
                  <div>Mod 根目录：{appState?.mod_root}</div>
                  <div>生成目标：{appState?.mpq_path}</div>
                  <div>已托管生成文件：{appState?.managed_file_count} 个（关闭任意开关后会自动清理残留文件）</div>
                </div>
              </div>
            </>
          ) : (
            <>
              <div className="section-header">
                <div>
                  <h2>{currentCatMeta.label}</h2>
                  <p>{currentCatMeta.subtitle}</p>
                </div>
                <div style={{ display: "flex", gap: 8 }}>
                  <button
                    type="button"
                    className="btn btn-sm"
                    onClick={() => setCategoryAllBools(activeCategory, true)}
                  >
                    本页全开
                  </button>
                  <button
                    type="button"
                    className="btn btn-sm"
                    onClick={() => setCategoryAllBools(activeCategory, false)}
                  >
                    本页全关
                  </button>
                </div>
              </div>

              {activeCategory === "beams" && (
                <div className="rune-panel">
                  <div className="rune-panel-header">
                    <div>
                      <div className="feature-title-row">
                        <span className="feature-title">
                          33 种符文独立掉落光柱矩阵 ({activeRuneCount}/33)
                        </span>
                        <span className="origin-tag origin-MzMod">MzMod</span>
                      </div>
                      <div className="feature-desc">
                        点击任意符文单独开关光柱，或使用右侧快捷档位一键设定。
                      </div>
                    </div>
                    <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                      <button type="button" className="btn btn-sm" onClick={() => setRuneRange(1)}>
                        全开 1~33#
                      </button>
                      <button type="button" className="btn btn-sm" onClick={() => setRuneRange(20)}>
                        20#+ (Will)
                      </button>
                      <button type="button" className="btn btn-sm" onClick={() => setRuneRange(23)}>
                        23#+ (JCY)
                      </button>
                      <button type="button" className="btn btn-sm" onClick={() => setRuneRange(28)}>
                        28#+ 大号
                      </button>
                      <button type="button" className="btn btn-sm" onClick={() => setRuneRange(99)}>
                        全关
                      </button>
                    </div>
                  </div>
                  <div className="rune-grid">
                    {RUNE_LIST.map((r, i) => {
                      const on = Boolean(settings.rune_beams[i]);
                      return (
                        <button
                          key={r.num}
                          type="button"
                          className={`rune-cell ${on ? "on" : ""}`}
                          onClick={() => toggleRune(i)}
                        >
                          <div className="rune-cell-top">
                            <span>#{String(r.num).padStart(2, "0")}</span>
                            <span>{r.en}</span>
                          </div>
                          <div className="rune-cell-cn">{r.cn}</div>
                        </button>
                      );
                    })}
                  </div>
                </div>
              )}

              <div className="feature-grid">{visibleFeatures.map(renderFeature)}</div>
            </>
          )}
        </main>
      </div>

      {/* Footer Status Bar */}
      <footer className="footer-bar">
        <div>
          {errorMsg ? (
            <span className="toast-err">错误：{errorMsg}</span>
          ) : lastReport ? (
            <span className="toast-ok">
              ✓ 已生成 KQMod.mpq：写入 {lastReport.written} · 未变 {lastReport.unchanged} · 清理{" "}
              {lastReport.removed} · 总计 {lastReport.total_managed} 个文件（耗时{" "}
              {lastReport.duration_ms}ms）
            </span>
          ) : (
            <span style={{ color: "var(--text-muted)" }}>
              调整开关后点击右上角“应用并生成 KQMod.mpq”，重启游戏生效。
            </span>
          )}
        </div>
        {lastReport && lastReport.warnings.length > 0 && (
          <div className="toast-warn">⚠ {lastReport.warnings[0]}</div>
        )}
      </footer>
    </div>
  );
}

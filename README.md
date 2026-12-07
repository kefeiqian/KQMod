# KQMod（Will + MzMod + JCY 细粒度整合 Mod + Tauri 控制器）

## 简介
`KQMod` 以 **Will Mod v3.4.0.1** 为基底，无冲突整合了 **MzMod** 与 **JCY** 的全部纯前端精选功能（**无需 `-txt` 参数**，保留简繁双语与国服反和谐，兼容 3.4.0 术士君临版本），并内置一个 **Tauri v2 + React + Rust 细粒度配置控制器**，支持对超过 75 项功能（含 Will 原生功能、33 符文独立光柱矩阵、JCY 装备/符文之语吐槽文案、免 `-txt` 原生 Buff 视觉指示灯）进行自由开关。

---

## 游戏启动方式
在战网客户端点击“开始游戏”右侧齿轮 → **游戏设定** → 勾选 **额外命令行参数**，输入：

- 亚服 / 国际服（默认推荐）：
  ```
  -mod KQMod
  ```
- 若未来用于国服（可在控制器开启“国服反和谐”并加上参数）：
  ```
  -mod KQMod -assettestmode 1
  ```

> 无需 `-txt`，不修改任何游戏 Excel 数据表，战网联机与版本更新更省心。

---

## 首次准备（从源码克隆时）
本仓库不包含受版权保护的游戏原始素材及第三方 Mod 二进制文件（`sources/`、`KQMod.mpq/` 与编译产物均已加入 `.gitignore`）。

将本仓库放到 `<D2R安装目录>\mods\KQMod`，并确保同级目录存在 `Will`、`MzMod`、`jcy` 三个参考 Mod 后，运行一次素材整理脚本即可生成本地 `sources/`：

```powershell
cd "<D2R安装目录>\mods\KQMod"
python scripts/stage_sources.py
```

---

## 使用 Tauri 配置控制器

### 方式一：开发模式启动 Tauri 窗口
```powershell
cd "<D2R安装目录>\mods\KQMod\controller"
pnpm install
pnpm tauri dev
```

### 方式二：打包独立桌面程序
```powershell
cd "<D2R安装目录>\mods\KQMod\controller"
pnpm tauri build --no-bundle
```
编译后的可执行文件位于 `controller\src-tauri\target\release\kqmod-controller.exe`，可复制到 `KQMod\` 根目录直接双击打开。

### 方式三：命令行一键应用预设
```powershell
cd "<D2R安装目录>\mods\KQMod\controller\src-tauri"
cargo run --bin kqmod_cli -- preset recommended
# 可选预设: recommended | full_power | will_enhanced | minimal
```

---

## 目录结构
- `KQMod.mpq/`：自动生成的游戏 Mod 目录（受 `kqmod-settings.json` 清单托管，关闭开关会自动清理残留文件）
- `kqmod-settings.json`：当前开关配置与已生成文件 SHA256 清单
- `sources/`：自包含模块化素材库（已完整提取 Will / MzMod / JCY 素材，独立可移植）
- `controller/`：Tauri v2 桌面配置控制器源码（React + TypeScript + Rust）

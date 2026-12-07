pub mod buff_textures;
pub mod builder;
pub mod config;
pub mod strings;

use builder::{
    apply_settings_to_disk, build_file_map, detect_d2r_build_version, load_persisted_config,
    resolve_mod_root,
};
use config::{AppStateResponse, ApplyReport, KqModSettings};
use serde::Serialize;
use std::process::Command;

#[derive(Debug, Serialize)]
pub struct PreviewReport {
    pub total_files: usize,
    pub warnings: Vec<String>,
}

#[tauri::command]
fn get_app_state() -> Result<AppStateResponse, String> {
    let mod_root = resolve_mod_root()?;
    let mpq_path = mod_root.join("KQMod.mpq");
    let persisted = load_persisted_config(&mod_root);
    Ok(AppStateResponse {
        mod_root: mod_root.to_string_lossy().to_string(),
        mpq_path: mpq_path.to_string_lossy().to_string(),
        mpq_exists: mpq_path.exists(),
        managed_file_count: persisted.managed_files.len(),
        settings: persisted.settings,
    })
}

#[tauri::command]
fn apply_settings(settings: KqModSettings) -> Result<ApplyReport, String> {
    let mod_root = resolve_mod_root()?;
    apply_settings_to_disk(&mod_root, &settings)
}

#[tauri::command]
fn preview_settings(settings: KqModSettings) -> Result<PreviewReport, String> {
    let mod_root = resolve_mod_root()?;
    let (map, warnings) = build_file_map(&mod_root.join("sources"), &settings)?;
    Ok(PreviewReport {
        total_files: map.len(),
        warnings,
    })
}

#[tauri::command]
fn get_preset(name: String) -> Result<KqModSettings, String> {
    KqModSettings::by_preset_name(&name).ok_or_else(|| format!("未知预设: {}", name))
}

#[tauri::command]
fn open_mod_folder() -> Result<(), String> {
    let mod_root = resolve_mod_root()?;
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(mod_root)
            .spawn()
            .map_err(|e| format!("打开文件夹失败: {}", e))?;
    }
    Ok(())
}

#[tauri::command]
fn detect_client_build() -> Result<String, String> {
    let mod_root = resolve_mod_root()?;
    detect_d2r_build_version(&mod_root)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_app_state,
            apply_settings,
            preview_settings,
            get_preset,
            open_mod_folder,
            detect_client_build
        ])
        .run(tauri::generate_context!())
        .expect("启动 KQMod Controller 失败");
}

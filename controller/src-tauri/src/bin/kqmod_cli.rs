use kqmod_controller_lib::builder::{
    apply_settings_to_disk, load_persisted_config, resolve_mod_root,
};
use kqmod_controller_lib::config::KqModSettings;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mod_root = match resolve_mod_root() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("错误: {}", e);
            std::process::exit(1);
        }
    };

    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("apply");
    let settings = match cmd {
        "preset" => {
            let name = args.get(2).map(|s| s.as_str()).unwrap_or("recommended");
            match KqModSettings::by_preset_name(name) {
                Some(s) => s,
                None => {
                    eprintln!(
                        "未知预设 '{}'，可选: recommended | full_power | will_enhanced | minimal_uncensor",
                        name
                    );
                    std::process::exit(1);
                }
            }
        }
        "apply" => {
            let persisted = load_persisted_config(&mod_root);
            persisted.settings
        }
        _ => {
            eprintln!("用法: kqmod_cli [apply | preset <recommended|full_power|will_enhanced|minimal_uncensor>]");
            std::process::exit(1);
        }
    };

    match apply_settings_to_disk(&mod_root, &settings) {
        Ok(report) => {
            println!("KQMod 生成完成!");
            println!("  路径: {}", report.mpq_path);
            println!(
                "  文件: 写入 {}, 未变 {}, 清理 {}, 总计 {} (耗时 {}ms)",
                report.written, report.unchanged, report.removed, report.total_managed, report.duration_ms
            );
            for w in &report.warnings {
                println!("  提示: {}", w);
            }
        }
        Err(e) => {
            eprintln!("生成失败: {}", e);
            std::process::exit(1);
        }
    }
}

import { invoke } from "@tauri-apps/api/core";
import type { AppStateResponse, ApplyReport, KqModSettings, PreviewReport } from "./types";

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function getAppState(): Promise<AppStateResponse> {
  if (!isTauriRuntime()) {
    throw new Error("请在 Tauri 桌面应用中运行 KQMod 控制器（pnpm tauri dev 或运行编译后的 exe）");
  }
  return invoke<AppStateResponse>("get_app_state");
}

export async function applySettings(settings: KqModSettings): Promise<ApplyReport> {
  return invoke<ApplyReport>("apply_settings", { settings });
}

export async function previewSettings(settings: KqModSettings): Promise<PreviewReport> {
  return invoke<PreviewReport>("preview_settings", { settings });
}

export async function getPreset(name: string): Promise<KqModSettings> {
  return invoke<KqModSettings>("get_preset", { name });
}

export async function openModFolder(): Promise<void> {
  return invoke<void>("open_mod_folder");
}

export async function detectClientBuild(): Promise<string> {
  return invoke<string>("detect_client_build");
}

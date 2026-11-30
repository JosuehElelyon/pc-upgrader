#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod manual_pdf;
mod market;
mod scanner;
mod updater;

use hardware_core::{HardwareProfile, MarketListing, ParsedManualExcerpt};
use std::process::Command;
use tauri::{AppHandle, Manager};

#[tauri::command]
async fn scan_hardware(app: AppHandle) -> Result<HardwareProfile, String> {
    scanner::scan_machine(app).await
}

#[tauri::command]
async fn search_market(query: String) -> Result<Vec<MarketListing>, String> {
    market::search_live_listings(&query).await
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("URL inválida.".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", &url])
            .spawn()
            .map_err(|e| format!("Erro ao abrir navegador: {}", e))?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = Command::new("xdg-open").arg(&url).spawn();
    }
    Ok(())
}

#[tauri::command]
fn get_ai_config() -> ai::AiConfigStatus {
    ai::get_config()
}

#[tauri::command]
fn save_ai_config(provider: String, api_key: String) -> Result<ai::AiConfigStatus, String> {
    ai::save_config(&provider, &api_key)
}

#[tauri::command]
async fn ask_ai_advisor(profile: HardwareProfile, question: String) -> Result<String, String> {
    ai::ask_advisor(&profile, &question).await
}

#[tauri::command]
async fn parse_manual_pdf(file_name: String, bytes: Vec<u8>) -> Result<ParsedManualExcerpt, String> {
    tokio::task::spawn_blocking(move || manual_pdf::extract_from_pdf_bytes(&file_name, &bytes))
        .await
        .map_err(|e| format!("Erro interno ao ler PDF: {}", e))?
}

#[tauri::command]
fn get_app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
        }))
        .invoke_handler(tauri::generate_handler![
            scan_hardware,
            search_market,
            open_external_url,
            get_ai_config,
            save_ai_config,
            ask_ai_advisor,
            parse_manual_pdf,
            updater::check_update,
            updater::install_update,
            get_app_version
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar PC Upgrader");
}

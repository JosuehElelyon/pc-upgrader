use serde::{Deserialize, Serialize};
use std::io::Write;
use std::process::Command;
use tauri::{AppHandle, Emitter};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const GITHUB_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/JosuehElelyon/pc-upgrader/releases/latest";

#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub available: bool,
    pub version: String,
    pub current: String,
    pub notes: String,
    pub download_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateProgressEvent {
    pub stage: String,
    pub percent: u8,
    pub detail: String,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    #[serde(default)]
    name: String,
    #[serde(default)]
    browser_download_url: String,
}

fn parse_semver(raw: &str) -> (u32, u32, u32) {
    let clean = raw.trim().trim_start_matches('v').trim_start_matches('V');
    let base = clean.split('-').next().unwrap_or(clean);
    let mut parts = base.split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

fn emit_update_progress(app: &AppHandle, stage: &str, percent: u8, detail: &str) {
    let _ = app.emit(
        "update-progress",
        UpdateProgressEvent {
            stage: stage.to_string(),
            percent,
            detail: detail.to_string(),
        },
    );
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<UpdateInfo, String> {
    let current = app.package_info().version.to_string();
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .user_agent("PCUpgrader-Updater/1.0")
        .build()
        .map_err(|e| format!("Erro ao inicializar verificador: {}", e))?;

    let resp = client
        .get(GITHUB_LATEST_RELEASE_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Falha ao consultar atualizações no GitHub: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!(
            "GitHub Releases retornou HTTP {}",
            resp.status().as_u16()
        ));
    }

    let release: GithubRelease = resp
        .json()
        .await
        .map_err(|e| format!("Resposta inválida do GitHub Releases: {}", e))?;

    let latest_version = release
        .tag_name
        .trim()
        .trim_start_matches('v')
        .trim_start_matches('V')
        .to_string();

    let asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("PC-Upgrader-Setup-x64.exe"))
        .or_else(|| {
            release
                .assets
                .iter()
                .find(|a| a.name.to_lowercase().ends_with("-setup.exe"))
        })
        .or_else(|| {
            release
                .assets
                .iter()
                .find(|a| a.name.to_lowercase().ends_with(".exe"))
        });

    let download_url = asset
        .map(|a| a.browser_download_url.clone())
        .unwrap_or_default();

    let available = !download_url.is_empty() && is_newer_version(&current, &latest_version);

    Ok(UpdateInfo {
        available,
        version: latest_version,
        current,
        notes: release.body.unwrap_or_default(),
        download_url,
    })
}

#[tauri::command]
pub async fn install_update(app: AppHandle, download_url: String) -> Result<(), String> {
    if !download_url.starts_with("https://github.com/")
        && !download_url.starts_with("https://objects.githubusercontent.com/")
    {
        return Err("URL de atualização não confiável.".to_string());
    }

    emit_update_progress(&app, "downloading", 5, "Conectando ao GitHub Releases...");

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(180))
        .user_agent("PCUpgrader-Updater/1.0")
        .build()
        .map_err(|e| format!("Erro HTTP: {}", e))?;

    let mut resp = client
        .get(&download_url)
        .send()
        .await
        .map_err(|e| format!("Falha ao baixar instalador: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Download falhou com HTTP {}", resp.status().as_u16()));
    }

    let total_size = resp.content_length().unwrap_or(0);
    let temp_path = std::env::temp_dir().join("PC-Upgrader-Update-Setup.exe");
    let mut file = std::fs::File::create(&temp_path)
        .map_err(|e| format!("Não foi possível criar arquivo temporário: {}", e))?;

    let mut downloaded: u64 = 0;
    let mut last_pct: u8 = 5;

    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("Erro durante o download: {}", e))?
    {
        file.write_all(&chunk)
            .map_err(|e| format!("Erro ao gravar instalador: {}", e))?;
        downloaded += chunk.len() as u64;
        if total_size > 0 {
            let pct = ((downloaded * 90) / total_size).min(95) as u8;
            if pct >= last_pct + 3 || pct == 95 {
                last_pct = pct;
                emit_update_progress(
                    &app,
                    "downloading",
                    pct,
                    &format!(
                        "Baixando atualização ({:.1} MB / {:.1} MB)...",
                        downloaded as f64 / 1_048_576.0,
                        total_size as f64 / 1_048_576.0
                    ),
                );
            }
        }
    }
    drop(file);

    emit_update_progress(
        &app,
        "installing",
        98,
        "Instalando nova versão e reiniciando o PC Upgrader...",
    );

    #[cfg(target_os = "windows")]
    {
        let current_exe = std::env::current_exe()
            .ok()
            .and_then(|p| p.to_str().map(|s| s.to_string()))
            .unwrap_or_default();
        let installer_str = temp_path.to_string_lossy().replace('\'', "''");
        let exe_str = current_exe.replace('\'', "''");
        let ps_script = format!(
            "Start-Sleep -Milliseconds 900; Start-Process -FilePath '{}' -ArgumentList '/S' -Wait; if (Test-Path '{}') {{ Start-Process -FilePath '{}' }}",
            installer_str, exe_str, exe_str
        );

        Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &ps_script,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Falha ao iniciar instalador automático: {}", e))?;

        app.exit(0);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::is_newer_version;

    #[test]
    fn compares_semver_versions_correctly() {
        assert!(is_newer_version("1.1.0", "1.2.0"));
        assert!(is_newer_version("1.1.0", "v1.1.1"));
        assert!(is_newer_version("1.9.9", "2.0.0"));
        assert!(!is_newer_version("1.1.0", "1.1.0"));
        assert!(!is_newer_version("1.2.0", "1.1.9"));
    }
}

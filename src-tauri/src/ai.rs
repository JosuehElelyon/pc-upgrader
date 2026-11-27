use hardware_core::HardwareProfile;
use serde::{Deserialize, Serialize};
use serde_json::json;

const SERVICE_NAME: &str = "com.josueh.pcupgrader";
const KEY_USER_GEMINI: &str = "gemini_api_key";
const KEY_USER_OPENAI: &str = "openai_api_key";
const KEY_PROVIDER: &str = "ai_provider";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfigStatus {
    pub provider: String,
    pub has_key: bool,
}

fn keyring_entry(account: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICE_NAME, account).map_err(|e| format!("Keyring erro: {}", e))
}

pub fn save_config(provider: &str, api_key: &str) -> Result<AiConfigStatus, String> {
    let normalized = match provider.to_lowercase().as_str() {
        "openai" => "openai",
        _ => "gemini",
    };
    keyring_entry(KEY_PROVIDER)?
        .set_password(normalized)
        .map_err(|e| format!("Erro ao salvar provedor: {}", e))?;

    let account = if normalized == "openai" {
        KEY_USER_OPENAI
    } else {
        KEY_USER_GEMINI
    };

    if api_key.trim().is_empty() {
        let _ = keyring_entry(account)?.delete_credential();
        return Ok(AiConfigStatus {
            provider: normalized.to_string(),
            has_key: false,
        });
    }

    keyring_entry(account)?
        .set_password(api_key.trim())
        .map_err(|e| format!("Erro ao salvar chave API: {}", e))?;

    Ok(AiConfigStatus {
        provider: normalized.to_string(),
        has_key: true,
    })
}

pub fn get_config() -> AiConfigStatus {
    let provider = keyring_entry(KEY_PROVIDER)
        .and_then(|e| e.get_password().map_err(|err| err.to_string()))
        .unwrap_or_else(|_| "gemini".to_string());
    let account = if provider == "openai" {
        KEY_USER_OPENAI
    } else {
        KEY_USER_GEMINI
    };
    let has_key = keyring_entry(account)
        .and_then(|e| e.get_password().map_err(|err| err.to_string()))
        .map(|k| !k.trim().is_empty())
        .unwrap_or(false);

    AiConfigStatus { provider, has_key }
}

pub async fn ask_advisor(profile: &HardwareProfile, question: &str) -> Result<String, String> {
    let status = get_config();
    if !status.has_key {
        return Err("Configure sua chave API (Gemini ou OpenAI) primeiro para usar o Consultor IA.".to_string());
    }
    let account = if status.provider == "openai" {
        KEY_USER_OPENAI
    } else {
        KEY_USER_GEMINI
    };
    let api_key = keyring_entry(account)?
        .get_password()
        .map_err(|_| "Chave API não encontrada no cofre do Windows.".to_string())?;

    let hw_json = serde_json::to_string(profile).unwrap_or_default();
    let system_prompt = "Você é um especialista brasileiro em hardware de PCs e notebooks. Responda em português do Brasil, em tópicos curtos, diretos e práticos. Sempre verifique compatibilidade física (socket, DDR, DIMM vs SO-DIMM, fonte, gabinete) com base no JSON do PC do usuário.";
    let user_prompt = format!(
        "Hardware detectado do usuário:\n{}\n\nPergunta do usuário:\n{}",
        hw_json, question
    );

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Erro HTTP: {}", e))?;

    if status.provider == "openai" {
        let resp = client
            .post("https://api.openai.com/v1/chat/completions")
            .bearer_auth(&api_key)
            .json(&json!({
                "model": "gpt-4o-mini",
                "messages": [
                    { "role": "system", "content": system_prompt },
                    { "role": "user", "content": user_prompt }
                ],
                "temperature": 0.4
            }))
            .send()
            .await
            .map_err(|e| format!("Falha ao conectar OpenAI: {}", e))?;

        let val: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| format!("Resposta inválida OpenAI: {}", e))?;

        val["choices"][0]["message"]["content"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| format!("OpenAI retornou erro: {}", val))
    } else {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent?key={}",
            api_key
        );
        let resp = client
            .post(&url)
            .json(&json!({
                "system_instruction": { "parts": [{ "text": system_prompt }] },
                "contents": [{ "parts": [{ "text": user_prompt }] }]
            }))
            .send()
            .await
            .map_err(|e| format!("Falha ao conectar Gemini: {}", e))?;

        let val: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| format!("Resposta inválida Gemini: {}", e))?;

        val["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| format!("Gemini retornou erro: {}", val))
    }
}

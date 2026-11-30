use hardware_core::{parse_manual_text, ParsedManualExcerpt};

pub fn extract_from_pdf_bytes(file_name: &str, bytes: &[u8]) -> Result<ParsedManualExcerpt, String> {
    if bytes.is_empty() {
        return Err("Arquivo PDF vazio.".to_string());
    }
    let text = pdf_extract::extract_text_from_mem(bytes)
        .map_err(|e| format!("Não foi possível ler o texto do PDF ({}). Verifique se o manual não é apenas imagem escaneada.", e))?;
    Ok(parse_manual_text(file_name, &text))
}

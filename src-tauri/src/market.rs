use hardware_core::MarketListing;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct MlSearchResponse {
    #[serde(default)]
    results: Vec<MlItem>,
}

#[derive(Debug, Deserialize)]
struct MlItem {
    #[serde(default)]
    title: String,
    #[serde(default)]
    price: f64,
    #[serde(default)]
    permalink: String,
    #[serde(default)]
    thumbnail: String,
    #[serde(default)]
    condition: String,
    #[serde(default)]
    shipping: Option<MlShipping>,
}

#[derive(Debug, Deserialize)]
struct MlShipping {
    #[serde(default)]
    free_shipping: bool,
}

pub async fn search_live_listings(query: &str) -> Result<Vec<MarketListing>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .user_agent("PCUpgrader/1.0 (+https://github.com/JosuehElelyon/pc-upgrader)")
        .build()
        .map_err(|e| format!("Erro ao criar cliente HTTP: {}", e))?;

    let resp = client
        .get("https://api.mercadolibre.com/sites/MLB/search")
        .query(&[("q", query), ("limit", "8"), ("condition", "new")])
        .send()
        .await
        .map_err(|e| format!("Falha ao consultar ofertas online: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Busca online retornou HTTP {}", resp.status().as_u16()));
    }

    let body: MlSearchResponse = resp
        .json()
        .await
        .map_err(|e| format!("Falha ao decodificar ofertas: {}", e))?;

    let listings = body
        .results
        .into_iter()
        .filter(|i| i.price > 0.0 && !i.permalink.is_empty())
        .map(|i| MarketListing {
            title: i.title,
            price_brl: i.price,
            permalink: i.permalink,
            thumbnail: i.thumbnail.replace("http://", "https://"),
            store: "Mercado Livre".to_string(),
            condition: if i.condition == "new" {
                "Novo".to_string()
            } else {
                "Usado".to_string()
            },
            free_shipping: i.shipping.map(|s| s.free_shipping).unwrap_or(false),
        })
        .collect();

    Ok(listings)
}

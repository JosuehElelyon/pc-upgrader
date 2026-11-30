use hardware_core::MarketListing;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct KabumResponse {
    #[serde(default)]
    data: Vec<KabumProduct>,
}

#[derive(Debug, Deserialize)]
struct KabumProduct {
    #[serde(default)]
    id: u64,
    #[serde(default)]
    attributes: KabumAttributes,
}

#[derive(Debug, Default, Deserialize)]
struct KabumAttributes {
    #[serde(default)]
    title: String,
    #[serde(default)]
    price: f64,
    #[serde(default)]
    price_with_discount: f64,
    #[serde(default)]
    available: bool,
    #[serde(default)]
    has_free_shipping: bool,
    #[serde(default)]
    is_openbox: bool,
    #[serde(default)]
    product_link: String,
    #[serde(default)]
    images: Vec<String>,
    #[serde(default)]
    photos: Option<KabumPhotos>,
    #[serde(default)]
    marketplace: Option<KabumMarketplace>,
}

#[derive(Debug, Default, Deserialize)]
struct KabumPhotos {
    #[serde(default)]
    m: Vec<String>,
    #[serde(default)]
    p: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
struct KabumMarketplace {
    #[serde(default)]
    seller_name: String,
}

async fn query_kabum(
    client: &reqwest::Client,
    query: &str,
    wants_desktop_dimm: bool,
    wants_notebook_sodimm: bool,
) -> Result<Vec<MarketListing>, String> {
    let resp = client
        .get("https://servicespub.prod.api.aws.grupokabum.com.br/catalog/v2/products")
        .query(&[
            ("query", query),
            ("page_number", "1"),
            ("page_size", "24"),
            ("facet_filters", ""),
            ("sort", "most_searched"),
        ])
        .send()
        .await
        .map_err(|e| format!("Falha ao consultar catálogo KaBuM!: {}", e))?;

    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(Vec::new());
    }

    if !resp.status().is_success() {
        return Err(format!("Catálogo online retornou HTTP {}", resp.status().as_u16()));
    }

    let body: KabumResponse = resp
        .json()
        .await
        .map_err(|e| format!("Falha ao interpretar catálogo: {}", e))?;

    let mut listings: Vec<MarketListing> = body
        .data
        .into_iter()
        .filter(|p| p.attributes.available && !p.attributes.title.trim().is_empty())
        .filter(|p| {
            let t = p.attributes.title.to_uppercase();
            if wants_desktop_dimm && (t.contains("NOTEBOOK") || t.contains("SO-DIMM") || t.contains("SODIMM")) {
                return false;
            }
            if wants_notebook_sodimm && !t.contains("NOTEBOOK") && !t.contains("SO-DIMM") && !t.contains("SODIMM") {
                return false;
            }
            true
        })
        .filter_map(|p| {
            let price = if p.attributes.price_with_discount > 0.0 {
                p.attributes.price_with_discount
            } else {
                p.attributes.price
            };
            if price <= 0.0 {
                return None;
            }
            let permalink = if !p.attributes.product_link.is_empty() && p.id > 0 {
                format!("https://www.kabum.com.br/produto/{}/{}", p.id, p.attributes.product_link)
            } else if p.id > 0 {
                format!("https://www.kabum.com.br/produto/{}", p.id)
            } else {
                return None;
            };
            let thumbnail = p
                .attributes
                .photos
                .as_ref()
                .and_then(|ph| ph.m.first().or_else(|| ph.p.first()))
                .or_else(|| p.attributes.images.first())
                .cloned()
                .unwrap_or_default();
            let store = match p.attributes.marketplace.as_ref().map(|m| m.seller_name.trim()) {
                Some(seller) if !seller.is_empty() => format!("KaBuM! · {}", seller),
                _ => "KaBuM!".to_string(),
            };
            Some(MarketListing {
                title: p.attributes.title.trim().to_string(),
                price_brl: price,
                permalink,
                thumbnail,
                store,
                condition: if p.attributes.is_openbox {
                    "Open Box".to_string()
                } else {
                    "Novo".to_string()
                },
                free_shipping: p.attributes.has_free_shipping,
            })
        })
        .collect();

    listings.sort_by(|a, b| a.price_brl.partial_cmp(&b.price_brl).unwrap_or(std::cmp::Ordering::Equal));
    listings.truncate(8);
    Ok(listings)
}

pub async fn search_live_listings(query: &str) -> Result<Vec<MarketListing>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36")
        .build()
        .map_err(|e| format!("Erro ao criar cliente HTTP: {}", e))?;

    let query_upper = query.to_uppercase();
    let wants_desktop_dimm = query_upper.contains("DIMM")
        && !query_upper.contains("SO-DIMM")
        && !query_upper.contains("SODIMM");
    let wants_notebook_sodimm =
        query_upper.contains("SO-DIMM") || query_upper.contains("SODIMM");

    let primary = query_kabum(&client, query, wants_desktop_dimm, wants_notebook_sodimm).await?;
    if !primary.is_empty() {
        return Ok(primary);
    }

    let simplified: String = query
        .split_whitespace()
        .filter(|w| !w.eq_ignore_ascii_case("DIMM") && !w.eq_ignore_ascii_case("Memoria"))
        .take(4)
        .collect::<Vec<_>>()
        .join(" ");

    if !simplified.is_empty() && simplified != query {
        return query_kabum(&client, &simplified, wants_desktop_dimm, wants_notebook_sodimm).await;
    }

    Ok(Vec::new())
}

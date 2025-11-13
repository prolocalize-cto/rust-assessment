use tracing::debug;
use anyhow::{anyhow, Context, Result};
use rust_decimal::Decimal;
use serde::Deserialize;

#[derive(Deserialize)]
struct CoinGeckoPriceResponse {
    #[serde(flatten)]
    prices: std::collections::HashMap<String, PriceData>,
}

#[derive(Deserialize)]
struct PriceData {
    usd: Option<f64>,
    eth: Option<f64>,
}

pub struct PriceInfo {
    pub token_name: String,
    pub price: Decimal,
    pub quote_currency: String,
    pub last_updated: String,
}

pub async fn get_token_price(
    token_address: Option<&str>,
    token_symbol: Option<&str>,
    quote_currency: &str,
) -> Result<PriceInfo> {
    // Use CoinGecko API for price data
    // If token_symbol is provided, use it directly
    // Otherwise, we'd need to map token address to CoinGecko ID (simplified here)

    let coin_id = if let Some(symbol) = token_symbol {
        symbol.to_lowercase()
    } else if let Some(addr) = token_address {
        // Map common token addresses to CoinGecko IDs
        // In production, you'd use CoinGecko's token address mapping API
        let mapped = match addr.to_lowercase().as_str() {
            "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48" => "usd-coin",
            "0xdac17f958d2ee523a2206206994597c13d831ec7" => "tether",
            "0x6b175474e89094c44da98b954eedeac495271d0f" => "dai",
            _ => {
                anyhow::bail!(
                    "Token address not recognized. Please provide token_symbol parameter."
                )
            }
        };
        mapped.to_string()
    } else {
        anyhow::bail!("Either token_address or token_symbol must be provided")
    };

    debug!("Fetching price for coin: {} in {}", coin_id, quote_currency);

    let url = if quote_currency.to_lowercase() == "eth" {
        format!(
            "https://api.coingecko.com/api/v3/simple/price?ids={}&vs_currencies=eth",
            coin_id
        )
    } else {
        format!(
            "https://api.coingecko.com/api/v3/simple/price?ids={}&vs_currencies=usd",
            coin_id
        )
    };

    // Use reqwest for HTTP requests
    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .context("Failed to fetch price from CoinGecko")?;

    if !response.status().is_success() {
        anyhow::bail!("CoinGecko API returned error: {}", response.status());
    }

    let response_str = response
        .text()
        .await
        .context("Failed to read response")?;

    let price_data: CoinGeckoPriceResponse =
        serde_json::from_str(&response_str).context("Failed to parse CoinGecko response")?;

    let price_value = price_data
        .prices
        .get(&coin_id)
        .and_then(|data| {
            if quote_currency.to_lowercase() == "eth" {
                data.eth
            } else {
                data.usd
            }
        })
        .context("Price data not found for token")?;

    Ok(PriceInfo {
        token_name: coin_id,
        price: Decimal::from_f64_retain(price_value).unwrap_or_else(|| Decimal::ZERO),
        quote_currency: quote_currency.to_string(),
        last_updated: format!(
            "{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
        ),
    })
}

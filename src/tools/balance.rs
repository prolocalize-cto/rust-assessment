use tracing::debug;
use anyhow::{Context, Result};
use ethers::types::Address;
use rust_decimal::Decimal;

use crate::ethereum::erc20::{get_token_info, TokenInfo};
use crate::ethereum::provider::EthereumProvider;

pub struct BalanceInfo {
    pub address: String,
    pub balance: Decimal,
    pub symbol: String,
    pub is_eth: bool,
    pub token_address: Option<String>,
}

pub async fn get_balance(
    provider: &EthereumProvider,
    address: &str,
    token_address: Option<&str>,
) -> Result<BalanceInfo> {
    // Normalize address format
    let address = if address.starts_with("0x") {
        address.to_lowercase()
    } else {
        format!("0x{}", address.to_lowercase())
    };

    if let Some(token_addr_str) = token_address {
        // ERC20 token balance
        let token_address = if token_addr_str.starts_with("0x") {
            token_addr_str.to_lowercase()
        } else {
            format!("0x{}", token_addr_str.to_lowercase())
        };

        debug!("Fetching ERC20 token balance for token: {}", token_address);

        let token_addr: Address = token_address.parse()
            .context("Invalid token address")?;
        let holder_addr: Address = address.parse()
            .context("Invalid holder address")?;

        let balance_raw = provider
            .get_token_balance(token_addr, holder_addr)
            .await
            .context("Failed to get token balance")?;

        // Get token info (symbol, decimals)
        let token_info = get_token_info(provider, &token_address)
            .await
            .unwrap_or_else(|_| TokenInfo {
                symbol: "TOKEN".to_string(),
                decimals: 18,
                name: "Unknown Token".to_string(),
            });

        // Convert to decimal with proper decimals
        let divisor = Decimal::from(10u64.pow(token_info.decimals as u32));
        let balance_decimal = Decimal::from(balance_raw.as_u128()) / divisor;

        Ok(BalanceInfo {
            address: address.clone(),
            balance: balance_decimal,
            symbol: token_info.symbol,
            is_eth: false,
            token_address: Some(token_address),
        })
    } else {
        // ETH balance
        debug!("Fetching ETH balance for address: {}", address);

        let addr: Address = address.parse()
            .context("Invalid address")?;

        let balance_raw = provider
            .get_eth_balance(addr)
            .await
            .context("Failed to get ETH balance")?;

        // Convert wei to ETH (18 decimals)
        let divisor = Decimal::from(10u64.pow(18));
        let balance_decimal = Decimal::from(balance_raw.as_u128()) / divisor;

        Ok(BalanceInfo {
            address: address.clone(),
            balance: balance_decimal,
            symbol: "ETH".to_string(),
            is_eth: true,
            token_address: None,
        })
    }
}

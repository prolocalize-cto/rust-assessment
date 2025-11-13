use tracing::debug;
use anyhow::{Context, Result};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

use crate::ethereum::erc20::get_token_info;
use crate::ethereum::provider::{hex_to_u256, EthereumProvider};
use crate::ethereum::uniswap::{estimate_gas, simulate_uniswap_v2_swap, SwapParams};

pub struct SwapResult {
    pub from_token: String,
    pub to_token: String,
    pub input_amount: String,
    pub estimated_output: String,
    pub estimated_gas: String,
    pub price_impact: String,
    pub minimum_output: String,
}

pub async fn swap_tokens(
    provider: &EthereumProvider,
    from_token: &str,
    to_token: &str,
    amount: &str,
    slippage: f64,
    version: &str,
) -> Result<SwapResult> {
    // Normalize addresses
    let from_addr = if from_token.starts_with("0x") {
        from_token.to_lowercase()
    } else {
        format!("0x{}", from_token.to_lowercase())
    };

    let to_addr = if to_token.starts_with("0x") {
        to_token.to_lowercase()
    } else {
        format!("0x{}", to_token.to_lowercase())
    };

    // Parse amount (can be hex or decimal)
    let amount_in = if amount.starts_with("0x") {
        amount.to_string()
    } else {
        let amount_u128 = amount.parse::<u128>().context("Invalid amount format")?;
        format!("0x{:x}", amount_u128)
    };

    debug!(
        "Simulating swap: {} -> {}, amount: {}",
        from_addr, to_addr, amount_in
    );

    // Get token info for decimals
    let from_token_info = get_token_info(provider, &from_addr)
        .await
        .unwrap_or_else(|_| crate::ethereum::erc20::TokenInfo {
            symbol: "FROM".to_string(),
            decimals: 18,
            name: "Unknown".to_string(),
        });

    let to_token_info = get_token_info(provider, &to_addr)
        .await
        .unwrap_or_else(|_| crate::ethereum::erc20::TokenInfo {
            symbol: "TO".to_string(),
            decimals: 18,
            name: "Unknown".to_string(),
        });

    // Build swap path (direct swap for simplicity)
    let path = vec![from_addr.clone(), to_addr.clone()];

    // Use a dummy address for 'to' (the recipient)
    // In a real scenario, this would be the wallet address
    let recipient = "0x0000000000000000000000000000000000000000".to_string();

    // Set deadline to max (for simulation)
    let deadline = format!("0x{:x}", u64::MAX);

    // Calculate minimum output with slippage (will be calculated after simulation)
    let amount_out_min = "0x0".to_string();

    let swap_params = SwapParams {
        from_token: from_addr.clone(),
        to_token: to_addr.clone(),
        amount_in: amount_in.clone(),
        amount_out_min,
        path,
        to: recipient,
        deadline,
    };

    // Simulate the swap
    let estimated_output_hex = if version == "v3" {
        // For V3, we'd need different logic. For now, simulate V2
        simulate_uniswap_v2_swap(provider, swap_params)
            .await
            .context("Failed to simulate Uniswap swap")?
    } else {
        simulate_uniswap_v2_swap(provider, swap_params)
            .await
            .context("Failed to simulate Uniswap swap")?
    };

    // Decode the result (returns uint256[] amounts)
    // The result is an array, we need the last element (output amount)
    let estimated_output_raw = if estimated_output_hex.len() >= 66 {
        // Skip the offset and length, get the last 32 bytes (64 hex chars)
        let hex_clean = estimated_output_hex.trim_start_matches("0x");
        if hex_clean.len() >= 192 {
            // offset (64) + length (64) + at least one amount (64)
            let offset_hex = &hex_clean[0..64];
            let offset = u64::from_str_radix(offset_hex, 16)? as usize * 2;
            if hex_clean.len() >= offset + 64 {
                let length_hex = &hex_clean[offset..offset + 64];
                let length = u64::from_str_radix(length_hex, 16)?;
                if length > 0 && hex_clean.len() >= offset + 64 + (length as usize * 64) {
                    let last_amount_hex = &hex_clean[offset + 64 + ((length - 1) as usize * 64)
                        ..offset + 64 + (length as usize * 64)];
                    format!("0x{}", last_amount_hex)
                } else {
                    estimated_output_hex.clone()
                }
            } else {
                estimated_output_hex.clone()
            }
        } else {
            estimated_output_hex.clone()
        }
    } else {
        estimated_output_hex.clone()
    };

    let estimated_output_u128 = hex_to_u256(&estimated_output_raw).unwrap_or(0);

    // Calculate minimum output with slippage
    let slippage_multiplier = Decimal::ONE
        - Decimal::from_f64_retain(slippage)
            .unwrap_or_else(|| Decimal::from(1) / Decimal::from(100));
    let min_output_decimal = Decimal::from(estimated_output_u128) * slippage_multiplier;
    let amount_out_min_u128 = min_output_decimal.to_u128().unwrap_or(0);

    // Estimate gas
    let gas_estimate_hex = estimate_gas(provider, &from_addr, &amount_in).await?;
    let gas_estimate = hex_to_u256(&gas_estimate_hex).unwrap_or(180_000);
    let gas_price = 20_000_000_000u128; // 20 gwei (estimate)
    let gas_cost = gas_estimate as u128 * gas_price;

    // Convert to ETH
    let gas_cost_eth = Decimal::from(gas_cost) / Decimal::from(10u64.pow(18));

    // Calculate price impact (simplified - would need pool reserves in real implementation)
    let price_impact = Decimal::ZERO; // Placeholder

    // Format amounts with proper decimals
    let amount_in_u128 = hex_to_u256(&amount_in).unwrap_or(0);
    let input_decimal =
        Decimal::from(amount_in_u128) / Decimal::from(10u64.pow(from_token_info.decimals as u32));
    let output_decimal = Decimal::from(estimated_output_u128)
        / Decimal::from(10u64.pow(to_token_info.decimals as u32));
    let min_output_decimal = Decimal::from(amount_out_min_u128)
        / Decimal::from(10u64.pow(to_token_info.decimals as u32));

    Ok(SwapResult {
        from_token: format!("{} ({})", from_addr, from_token_info.symbol),
        to_token: format!("{} ({})", to_addr, to_token_info.symbol),
        input_amount: format!("{} {}", input_decimal, from_token_info.symbol),
        estimated_output: format!("{} {}", output_decimal, to_token_info.symbol),
        estimated_gas: format!("{} ETH", gas_cost_eth),
        price_impact: format!("{:.2}%", price_impact),
        minimum_output: format!("{} {}", min_output_decimal, to_token_info.symbol),
    })
}

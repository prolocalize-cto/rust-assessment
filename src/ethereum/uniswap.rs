use crate::ethereum::provider::EthereumProvider;
use anyhow::{Context, Result};
use hex;

// Uniswap V2 Router02 address on mainnet
const UNISWAP_V2_ROUTER: &str = "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D";

pub struct SwapParams {
    pub from_token: String,
    pub to_token: String,
    pub amount_in: String,
    pub amount_out_min: String,
    pub path: Vec<String>,
    pub to: String,
    pub deadline: String,
}

pub async fn simulate_uniswap_v2_swap(
    provider: &EthereumProvider,
    params: SwapParams,
) -> Result<String> {
    // Uniswap V2 Router02 swapExactTokensForTokens
    // selector: 0x38ed1739
    // Parameters: (uint256 amountIn, uint256 amountOutMin, address[] path, address to, uint256 deadline)

    let selector = "0x38ed1739";

    // Encode parameters manually (simplified ABI encoding)
    // For a full implementation, you'd use proper ABI encoding
    // This is a simplified version for demonstration

    // Encode amountIn (uint256) - pad to 64 hex chars
    let amount_in_padded = format!("{:0>64}", params.amount_in.trim_start_matches("0x"));

    // Encode amountOutMin (uint256)
    let amount_out_min_padded = format!("{:0>64}", params.amount_out_min.trim_start_matches("0x"));

    // Encode path array offset (uint256) - offset to where array data starts
    let array_offset = "00000000000000000000000000000000000000000000000000000000000000a0"; // 160 in hex

    // Encode to (address) - pad to 64 hex chars
    let to_padded = format!("{:0>64}", params.to.trim_start_matches("0x"));

    // Encode deadline (uint256)
    let deadline_padded = format!("{:0>64}", params.deadline.trim_start_matches("0x"));

    // Encode array length (uint256)
    let array_length = format!("{:0>64}", format!("{:x}", params.path.len()));

    // Encode array elements (addresses, each padded to 64 hex chars)
    let mut array_data = String::new();
    for addr in &params.path {
        let addr_clean = addr.trim_start_matches("0x");
        array_data.push_str(&format!("{:0>64}", addr_clean));
    }

    // Combine all encoded data
    let encoded_data = format!(
        "{}{}{}{}{}{}{}{}",
        selector.trim_start_matches("0x"),
        amount_in_padded,
        amount_out_min_padded,
        array_offset,
        to_padded,
        deadline_padded,
        array_length,
        array_data
    );

    let call_data = format!("0x{}", encoded_data);
    
    use ethers::types::{Address, Bytes};
    let router_addr: Address = UNISWAP_V2_ROUTER.parse()
        .context("Invalid Uniswap router address")?;
    let data_bytes = hex::decode(call_data.trim_start_matches("0x"))
        .context("Failed to decode call data")?;

    // Simulate the call
    let result = provider
        .call(router_addr, Bytes::from(data_bytes))
        .await
        .context("Failed to simulate Uniswap V2 swap")?;

    // Convert Bytes to hex string
    Ok(format!("0x{}", hex::encode(&result)))
}

pub async fn estimate_gas(_provider: &EthereumProvider, _to: &str, _data: &str) -> Result<String> {
    // Estimate gas using eth_estimateGas
    // For simulation purposes, we'll use a standard estimate
    // In a real implementation, you'd call provider.estimate_gas()

    // Standard Uniswap swap gas estimate: ~150k-200k gas
    // Return as hex
    Ok(format!("0x{:x}", 180_000u64))
}

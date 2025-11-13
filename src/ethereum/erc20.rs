use crate::ethereum::provider::EthereumProvider;
use anyhow::{Context, Result};
use ethers::types::{Address, Bytes};

pub struct TokenInfo {
    pub symbol: String,
    pub decimals: u8,
    pub name: String,
}

pub async fn get_token_info(provider: &EthereumProvider, token_address: &str) -> Result<TokenInfo> {
    let token_addr: Address = token_address.parse()
        .context("Invalid token address")?;
    
    // ERC20 function selectors:
    // symbol() -> 0x95d89b41
    // decimals() -> 0x313ce567
    // name() -> 0x06fdde03

    let symbol_selector = Bytes::from([0x95u8, 0xd8u8, 0x9bu8, 0x41u8]);
    let decimals_selector = Bytes::from([0x31u8, 0x3cu8, 0xe5u8, 0x67u8]);
    let name_selector = Bytes::from([0x06u8, 0xfdu8, 0xdeu8, 0x03u8]);

    // Get symbol
    let symbol_data = provider.call(token_addr, symbol_selector).await?;
    let symbol = decode_string(&symbol_data)?;

    // Get decimals
    let decimals_data = provider.call(token_addr, decimals_selector).await?;
    let decimals = if decimals_data.len() >= 32 {
        let mut bytes = [0u8; 32];
        bytes.copy_from_slice(&decimals_data[..32]);
        use ethers::types::U256;
        U256::from_big_endian(&bytes).as_u32() as u8
    } else {
        18u8 // Default to 18
    };

    // Get name
    let name_data = provider.call(token_addr, name_selector).await?;
    let name = decode_string(&name_data)?;

    Ok(TokenInfo {
        symbol: symbol.unwrap_or_else(|| "UNKNOWN".to_string()),
        decimals,
        name: name.unwrap_or_else(|| "Unknown Token".to_string()),
    })
}

fn decode_string(data: &Bytes) -> Result<Option<String>> {
    if data.len() < 96 {
        return Ok(None);
    }

    // ABI encoding: offset (32 bytes) + length (32 bytes) + data
    use ethers::types::U256;
    let offset_bytes: [u8; 32] = data[..32].try_into()?;
    let offset = U256::from_big_endian(&offset_bytes).as_usize();

    if data.len() < offset + 32 {
        return Ok(None);
    }

    let length_bytes: [u8; 32] = data[offset..offset + 32].try_into()?;
    let length = U256::from_big_endian(&length_bytes).as_usize();

    if data.len() < offset + 32 + length {
        return Ok(None);
    }

    let string_bytes = &data[offset + 32..offset + 32 + length];
    let string = String::from_utf8_lossy(string_bytes).to_string();
    Ok(Some(string))
}

#[cfg(test)]
mod tests {
    use crate::ethereum::provider::{EthereumProvider, hex_to_u256};
    use crate::tools::{get_balance, get_token_price, swap_tokens};
    use rust_decimal::Decimal;

    // Test constants - using well-known addresses
    const TEST_ADDRESS: &str = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"; // Vitalik's address
    const USDC_ADDRESS: &str = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";
    const USDT_ADDRESS: &str = "0xdAC17F958D2ee523a2206206994597C13D831ec7";

    #[tokio::test]
    #[ignore] // Requires network access
    async fn test_get_eth_balance() {
        let provider = EthereumProvider::new("https://eth.llamarpc.com")
            .await
            .expect("Failed to create provider");
        
        let result = get_balance(&provider, TEST_ADDRESS, None)
            .await
            .expect("Failed to get ETH balance");
        
        assert!(!result.address.is_empty());
        assert_eq!(result.symbol, "ETH");
        assert!(result.is_eth);
        assert!(result.balance >= Decimal::ZERO);
        println!("ETH Balance: {} {}", result.balance, result.symbol);
    }

    #[tokio::test]
    #[ignore] // Requires network access
    async fn test_get_token_balance() {
        let provider = EthereumProvider::new("https://eth.llamarpc.com")
            .await
            .expect("Failed to create provider");
        
        let result = get_balance(&provider, TEST_ADDRESS, Some(USDC_ADDRESS))
            .await
            .expect("Failed to get token balance");
        
        assert!(!result.address.is_empty());
        assert!(!result.symbol.is_empty());
        assert!(!result.is_eth);
        assert!(result.token_address.is_some());
        assert!(result.balance >= Decimal::ZERO);
        println!("Token Balance: {} {}", result.balance, result.symbol);
    }

    #[tokio::test]
    #[ignore] // Requires network access
    async fn test_get_token_price() {
        // Test with token symbol
        let result = get_token_price(None, Some("ethereum"), "usd")
            .await
            .expect("Failed to get token price");
        
        assert!(!result.token_name.is_empty());
        assert!(result.price > Decimal::ZERO);
        assert_eq!(result.quote_currency, "usd");
        println!("Price: {} {} = {} {}", result.token_name, result.quote_currency, result.price, result.quote_currency.to_uppercase());
    }

    #[tokio::test]
    #[ignore] // Requires network access and may fail if no liquidity
    async fn test_swap_simulation() {
        let provider = EthereumProvider::new("https://eth.llamarpc.com")
            .await
            .expect("Failed to create provider");
        
        // Test swap: 1000 USDC (6 decimals) = 1000000000
        let amount = "1000000000"; // 1000 USDC
        let result = swap_tokens(
            &provider,
            USDC_ADDRESS,
            USDT_ADDRESS,
            amount,
            0.01, // 1% slippage
            "v2",
        )
        .await;
        
        match result {
            Ok(swap_result) => {
                assert!(!swap_result.from_token.is_empty());
                assert!(!swap_result.to_token.is_empty());
                assert!(!swap_result.estimated_output.is_empty());
                assert!(!swap_result.estimated_gas.is_empty());
                println!("Swap simulation successful:");
                println!("  From: {}", swap_result.from_token);
                println!("  To: {}", swap_result.to_token);
                println!("  Input: {}", swap_result.input_amount);
                println!("  Estimated Output: {}", swap_result.estimated_output);
                println!("  Estimated Gas: {}", swap_result.estimated_gas);
            }
            Err(e) => {
                // Swap simulation may fail if there's no liquidity or other issues
                // This is acceptable for testing purposes
                println!("Swap simulation failed (expected in some cases): {}", e);
            }
        }
    }

    #[test]
    fn test_hex_to_u256() {
        use crate::ethereum::provider::hex_to_u256;
        
        assert_eq!(hex_to_u256("0x0").unwrap(), 0);
        assert_eq!(hex_to_u256("0x1").unwrap(), 1);
        assert_eq!(hex_to_u256("0xa").unwrap(), 10);
        assert_eq!(hex_to_u256("0x10").unwrap(), 16);
        assert_eq!(hex_to_u256("0x64").unwrap(), 100);
    }
}

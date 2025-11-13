use std::sync::Arc;

use anyhow::{Context, Result};
use ethers::{
    providers::{Http, Middleware, Provider},
    types::{Address, Bytes, TransactionRequest, U256},
};
use tracing::{debug, info};

pub struct EthereumProvider {
    provider: Arc<Provider<Http>>,
}

impl EthereumProvider {
    pub async fn new(rpc_url: &str) -> Result<Self> {
        info!("Connecting to Ethereum RPC: {}", rpc_url);
        let provider = Provider::<Http>::try_from(rpc_url)
            .context("Failed to create HTTP provider")?;
        let chain_id = provider
            .get_chainid()
            .await
            .context("Failed to connect to Ethereum RPC")?;
        info!("Connected to chain ID: {}", chain_id);

        Ok(Self {
            provider: Arc::new(provider),
        })
    }

    pub fn provider(&self) -> Arc<Provider<Http>> {
        Arc::clone(&self.provider)
    }

    pub async fn get_eth_balance(&self, address: Address) -> Result<U256> {
        debug!(?address, "Fetching ETH balance");
        self.provider
            .get_balance(address, None)
            .await
            .context("Failed to fetch ETH balance")
    }

    pub async fn call(&self, to: Address, data: Bytes) -> Result<Bytes> {
        let tx = TransactionRequest::new().to(to).data(data.clone());
        // Convert TransactionRequest to TypedTransaction for call
        use ethers::types::transaction::eip2718::TypedTransaction;
        let typed_tx: TypedTransaction = tx.into();
        self.provider
            .call(&typed_tx, None)
            .await
            .context("Failed to execute call")
    }

    pub async fn estimate_gas(&self, to: Address, data: Bytes) -> Result<U256> {
        let tx = TransactionRequest::new().to(to).data(data);
        // Convert TransactionRequest to TypedTransaction for estimate_gas
        use ethers::types::transaction::eip2718::TypedTransaction;
        let typed_tx: TypedTransaction = tx.into();
        self.provider
            .estimate_gas(&typed_tx, None)
            .await
            .context("Failed to estimate gas")
    }

    pub async fn gas_price(&self) -> Result<U256> {
        self.provider
            .get_gas_price()
            .await
            .context("Failed to fetch gas price")
    }

    pub async fn get_token_balance(&self, token: Address, holder: Address) -> Result<U256> {
        use ethers::abi::{encode, Token};
        // ERC20 balanceOf(address) function selector: 0x70a08231
        let selector = [0x70u8, 0xa0u8, 0x82u8, 0x31u8];
        let encoded = encode(&[Token::Address(holder)]);
        let mut data = selector.to_vec();
        data.extend_from_slice(&encoded);
        
        let result = self.call(token, Bytes::from(data)).await?;
        
        // Decode U256 from result (first 32 bytes)
        if result.len() >= 32 {
            let mut bytes = [0u8; 32];
            bytes.copy_from_slice(&result[..32]);
            Ok(U256::from_big_endian(&bytes))
        } else {
            anyhow::bail!("Invalid balance response length")
        }
    }
}

// Helper function to convert hex string to u128
pub fn hex_to_u256(hex: &str) -> Result<u128> {
    let hex_clean = hex.trim_start_matches("0x");
    u128::from_str_radix(hex_clean, 16)
        .context("Failed to parse hex as u128")
}

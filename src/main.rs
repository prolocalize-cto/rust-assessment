mod ethereum;
mod mcp;
mod tools;
mod wallet;

#[cfg(test)]
mod tests;

use anyhow::Result;
use ethers::utils::to_checksum;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

use crate::ethereum::provider::EthereumProvider;
use crate::mcp::server::McpServer;
use crate::wallet::Wallet;

#[tokio::main]
async fn main() -> Result<()> {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(false)
        .init();

    info!("Starting Ethereum MCP Server...");

    match Wallet::from_env() {
        Ok(wallet) => {
            let address = to_checksum(&wallet.address(), None);
            info!("Loaded signing wallet for address {}", address);
        }
        Err(err) => {
            info!("Wallet not loaded from environment: {}", err);
        }
    }

    let rpc_url =
        std::env::var("ETH_RPC_URL").unwrap_or_else(|_| "https://eth.llamarpc.com".to_string());

    let provider = EthereumProvider::new(&rpc_url).await?;
    info!("Connected to Ethereum RPC: {}", rpc_url);

    let mut server = McpServer::new(provider);

    info!("MCP Server ready. Listening for requests on stdin/stdout...");

    if let Err(e) = server.run().await {
        error!("Server error: {}", e);
        return Err(e);
    }

    Ok(())
}

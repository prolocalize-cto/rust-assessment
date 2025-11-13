use anyhow::{Context, Result};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tracing::{debug, error, info};

use crate::ethereum::provider::EthereumProvider;
use crate::mcp::handler::McpHandler;
use crate::mcp::protocol::{JsonRpcRequest, JsonRpcResponse};

pub struct McpServer {
    handler: McpHandler,
}

impl McpServer {
    pub fn new(provider: EthereumProvider) -> Self {
        let handler = McpHandler::new(provider);
        Self { handler }
    }

    pub async fn run(&mut self) -> Result<()> {
        let stdin = tokio::io::stdin();
        let stdout = tokio::io::stdout();

        let reader = BufReader::new(stdin);
        let mut lines = reader.lines();
        let mut stdout_lock = stdout;

        info!("MCP Server running. Waiting for requests...");

        while let Some(line) = lines.next_line().await? {
            if line.trim().is_empty() {
                continue;
            }

            debug!("Received line: {}", line);

            // Parse JSON-RPC request
            let request: JsonRpcRequest = match serde_json::from_str(&line) {
                Ok(req) => req,
                Err(e) => {
                    error!("Failed to parse request: {}", e);
                    let error_response = serde_json::json!({
                        "jsonrpc": "2.0",
                        "error": {
                            "code": -32700,
                            "message": "Parse error"
                        },
                        "id": null
                    });
                    stdout_lock
                        .write_all(
                            format!("{}\n", serde_json::to_string(&error_response)?).as_bytes(),
                        )
                        .await?;
                    stdout_lock.flush().await?;
                    continue;
                }
            };

            // Handle request
            let request_id = request.id.clone();
            let response = match self.handler.handle_request(request).await {
                Ok(resp) => resp,
                Err(e) => {
                    error!("Error handling request: {}", e);
                    JsonRpcResponse::error(
                        request_id,
                        -32603,
                        format!("Internal error: {}", e),
                        None,
                    )
                }
            };

            // Send response
            let response_json =
                serde_json::to_string(&response).context("Failed to serialize response")?;

            debug!("Sending response: {}", response_json);
            stdout_lock.write_all(response_json.as_bytes()).await?;
            stdout_lock.write_all(b"\n").await?;
            stdout_lock.flush().await?;
        }

        Ok(())
    }
}

use anyhow::{Context, Result};
use serde_json::{json, Value};
use tracing::{debug, error, info};

use crate::ethereum::provider::EthereumProvider;
use crate::mcp::protocol::{
    JsonRpcRequest, JsonRpcResponse, McpContent, McpTool, McpToolCall, McpToolResult,
};
use crate::tools::{get_balance, get_token_price, swap_tokens};

pub struct McpHandler {
    provider: EthereumProvider,
}

impl McpHandler {
    pub fn new(provider: EthereumProvider) -> Self {
        Self { provider }
    }

    pub async fn handle_request(&self, request: JsonRpcRequest) -> Result<JsonRpcResponse> {
        debug!(
            "Handling request: method={}, id={:?}",
            request.method, request.id
        );

        match request.method.as_str() {
            "initialize" => self.handle_initialize(request.id),
            "tools/list" => self.handle_tools_list(request.id).await,
            "tools/call" => self.handle_tools_call(request.id, request.params).await,
            _ => Ok(JsonRpcResponse::error(
                request.id,
                -32601,
                format!("Method not found: {}", request.method),
                None,
            )),
        }
    }

    fn handle_initialize(&self, id: Option<Value>) -> Result<JsonRpcResponse> {
        info!("Received initialize request");
        Ok(JsonRpcResponse::success(
            id,
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": {}
                },
                "serverInfo": {
                    "name": "ethereum-mcp-server",
                    "version": "0.1.0"
                }
            }),
        ))
    }

    async fn handle_tools_list(&self, id: Option<Value>) -> Result<JsonRpcResponse> {
        info!("Listing available tools");

        let tools = vec![
            McpTool {
                name: "get_balance".to_string(),
                description: "Query ETH or ERC20 token balance for a wallet address".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "address": {
                            "type": "string",
                            "description": "Ethereum wallet address (0x...)"
                        },
                        "token_address": {
                            "type": "string",
                            "description": "Optional ERC20 token contract address. If not provided, returns ETH balance."
                        }
                    },
                    "required": ["address"]
                }),
            },
            McpTool {
                name: "get_token_price".to_string(),
                description: "Get current token price in USD or ETH".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "token_address": {
                            "type": "string",
                            "description": "Token contract address (0x...)"
                        },
                        "token_symbol": {
                            "type": "string",
                            "description": "Token symbol (e.g., 'ethereum', 'usd-coin') for CoinGecko API"
                        },
                        "quote_currency": {
                            "type": "string",
                            "description": "Quote currency: 'usd' or 'eth'",
                            "default": "usd"
                        }
                    },
                    "required": []
                }),
            },
            McpTool {
                name: "swap_tokens".to_string(),
                description: "Simulate a token swap on Uniswap V2 or V3. Returns estimated output and gas costs without executing on-chain.".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "from_token": {
                            "type": "string",
                            "description": "Source token contract address (0x...)"
                        },
                        "to_token": {
                            "type": "string",
                            "description": "Destination token contract address (0x...)"
                        },
                        "amount": {
                            "type": "string",
                            "description": "Amount to swap (in token's smallest unit, e.g., wei)"
                        },
                        "slippage_tolerance": {
                            "type": "number",
                            "description": "Slippage tolerance as decimal (e.g., 0.01 for 1%)",
                            "default": 0.01
                        },
                        "uniswap_version": {
                            "type": "string",
                            "description": "Uniswap version: 'v2' or 'v3'",
                            "default": "v2"
                        }
                    },
                    "required": ["from_token", "to_token", "amount"]
                }),
            },
        ];

        Ok(JsonRpcResponse::success(id, json!({ "tools": tools })))
    }

    async fn handle_tools_call(
        &self,
        id: Option<Value>,
        params: Option<Value>,
    ) -> Result<JsonRpcResponse> {
        let params = params.context("Missing params")?;
        let tool_call: McpToolCall =
            serde_json::from_value(params.clone()).context("Failed to parse tool call")?;

        info!("Tool call: name={}", tool_call.name);

        let result = match tool_call.name.as_str() {
            "get_balance" => {
                let address = tool_call
                    .arguments
                    .get("address")
                    .and_then(|v| v.as_str())
                    .context("Missing 'address' parameter")?;
                let token_address = tool_call
                    .arguments
                    .get("token_address")
                    .and_then(|v| v.as_str());

                match get_balance(&self.provider, address, token_address).await {
                    Ok(balance_info) => {
                        let token_display = if balance_info.is_eth {
                            "ETH".to_string()
                        } else {
                            balance_info
                                .token_address
                                .clone()
                                .unwrap_or_else(|| balance_info.symbol.clone())
                        };

                        let content = format!(
                            "Balance: {} {}\nAddress: {}\nToken: {}",
                            balance_info.balance,
                            balance_info.symbol,
                            balance_info.address,
                            token_display
                        );
                        McpToolResult {
                            content: vec![McpContent {
                                content_type: "text".to_string(),
                                text: content,
                            }],
                            is_error: None,
                        }
                    }
                    Err(e) => {
                        error!("get_balance error: {}", e);
                        McpToolResult {
                            content: vec![McpContent {
                                content_type: "text".to_string(),
                                text: format!("Error: {}", e),
                            }],
                            is_error: Some(true),
                        }
                    }
                }
            }
            "get_token_price" => {
                let token_address = tool_call
                    .arguments
                    .get("token_address")
                    .and_then(|v| v.as_str());
                let token_symbol = tool_call
                    .arguments
                    .get("token_symbol")
                    .and_then(|v| v.as_str());
                let quote_currency = tool_call
                    .arguments
                    .get("quote_currency")
                    .and_then(|v| v.as_str())
                    .unwrap_or("usd");

                match get_token_price(token_address, token_symbol, quote_currency).await {
                    Ok(price_info) => {
                        let content = format!(
                            "Token: {}\nPrice: {} {}\nLast Updated: {}",
                            price_info.token_name,
                            price_info.price,
                            price_info.quote_currency.to_uppercase(),
                            price_info.last_updated
                        );
                        McpToolResult {
                            content: vec![McpContent {
                                content_type: "text".to_string(),
                                text: content,
                            }],
                            is_error: None,
                        }
                    }
                    Err(e) => {
                        error!("get_token_price error: {}", e);
                        McpToolResult {
                            content: vec![McpContent {
                                content_type: "text".to_string(),
                                text: format!("Error: {}", e),
                            }],
                            is_error: Some(true),
                        }
                    }
                }
            }
            "swap_tokens" => {
                let from_token = tool_call
                    .arguments
                    .get("from_token")
                    .and_then(|v| v.as_str())
                    .context("Missing 'from_token' parameter")?;
                let to_token = tool_call
                    .arguments
                    .get("to_token")
                    .and_then(|v| v.as_str())
                    .context("Missing 'to_token' parameter")?;
                let amount = tool_call
                    .arguments
                    .get("amount")
                    .and_then(|v| v.as_str())
                    .context("Missing 'amount' parameter")?;
                let slippage = tool_call
                    .arguments
                    .get("slippage_tolerance")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.01);
                let version = tool_call
                    .arguments
                    .get("uniswap_version")
                    .and_then(|v| v.as_str())
                    .unwrap_or("v2");

                match swap_tokens(
                    &self.provider,
                    from_token,
                    to_token,
                    amount,
                    slippage,
                    version,
                )
                .await
                {
                    Ok(swap_result) => {
                        let content = format!(
                            "Swap Simulation Result:\n\
                            From Token: {}\n\
                            To Token: {}\n\
                            Input Amount: {}\n\
                            Estimated Output: {}\n\
                            Estimated Gas: {} ETH\n\
                            Price Impact: {}%\n\
                            Minimum Output (with slippage): {}",
                            swap_result.from_token,
                            swap_result.to_token,
                            swap_result.input_amount,
                            swap_result.estimated_output,
                            swap_result.estimated_gas,
                            swap_result.price_impact,
                            swap_result.minimum_output
                        );
                        McpToolResult {
                            content: vec![McpContent {
                                content_type: "text".to_string(),
                                text: content,
                            }],
                            is_error: None,
                        }
                    }
                    Err(e) => {
                        error!("swap_tokens error: {}", e);
                        McpToolResult {
                            content: vec![McpContent {
                                content_type: "text".to_string(),
                                text: format!("Error: {}", e),
                            }],
                            is_error: Some(true),
                        }
                    }
                }
            }
            _ => {
                return Ok(JsonRpcResponse::error(
                    id,
                    -32601,
                    format!("Unknown tool: {}", tool_call.name),
                    None,
                ));
            }
        };

        Ok(JsonRpcResponse::success(id, json!(result)))
    }
}

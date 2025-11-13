# Ethereum Trading MCP Server

A Model Context Protocol (MCP) server in Rust that enables AI agents to query Ethereum balances and simulate token swaps on Uniswap.

## Features

- **get_balance**: Query ETH and ERC20 token balances for any wallet address
- **get_token_price**: Get current token prices in USD or ETH using CoinGecko API
- **swap_tokens**: Simulate Uniswap V2/V3 token swaps (returns estimated output and gas costs without executing on-chain)

## Prerequisites

- **Rust 1.83+** (Required - some dependencies require this version. Upgrade using `rustup update stable`)
- Access to an Ethereum RPC endpoint (public endpoints work, or use Infura/Alchemy)

## Setup

1. **Clone the repository**:
   ```bash
   git clone <repository-url>
   cd RustMcp
   ```

2. **Set environment variables** (optional):
   ```bash
   export ETH_RPC_URL="https://eth.llamarpc.com"  # or your Infura/Alchemy URL
   ```

3. **Build the project**:
   ```bash
   cargo build --release
   ```

4. **Run the server**:
   ```bash
   cargo run --release
   ```

   The server listens for JSON-RPC 2.0 requests on stdin and responds on stdout, following the MCP protocol.

## Usage

### Example MCP Tool Call

#### Get ETH Balance

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "params": {
    "name": "get_balance",
    "arguments": {
      "address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"
    }
  },
  "id": 1
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "content": [
      {
        "type": "text",
        "text": "Balance: 0.5 ETH\nAddress: 0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045\nToken: ETH"
      }
    ],
    "isError": null
  },
  "id": 1
}
```

#### Get ERC20 Token Balance

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "params": {
    "name": "get_balance",
    "arguments": {
      "address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045",
      "token_address": "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"
    }
  },
  "id": 2
}
```

#### Get Token Price

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "params": {
    "name": "get_token_price",
    "arguments": {
      "token_symbol": "ethereum",
      "quote_currency": "usd"
    }
  },
  "id": 3
}
```

#### Simulate Token Swap

**Request**:
```json
{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "params": {
    "name": "swap_tokens",
    "arguments": {
      "from_token": "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48",
      "to_token": "0xdAC17F958D2ee523a2206206994597C13D831ec7",
      "amount": "1000000000",
      "slippage_tolerance": 0.01,
      "uniswap_version": "v2"
    }
  },
  "id": 4
}
```

**Response**:
```json
{
  "jsonrpc": "2.0",
  "result": {
    "content": [
      {
        "type": "text",
        "text": "Swap Simulation Result:\nFrom Token: 0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48 (USDC)\nTo Token: 0xdac17f958d2ee523a2206206994597c13d831ec7 (USDT)\nInput Amount: 1000 USDC\nEstimated Output: 999.5 USDT\nEstimated Gas: 0.0036 ETH\nPrice Impact: 0.00%\nMinimum Output (with slippage): 989.5 USDT"
      }
    ],
    "isError": null
  },
  "id": 4
}
```

## Design Decisions

1. **Direct RPC Implementation**: Instead of using heavy Ethereum libraries like `ethers-rs` or `alloy`, the server uses direct JSON-RPC calls to Ethereum nodes. This reduces dependencies and compilation complexity while maintaining full functionality.

2. **MCP Protocol Implementation**: The server implements the MCP protocol manually using JSON-RPC 2.0 over stdin/stdout, following the standard MCP specification. This allows it to work with any MCP-compatible client.

3. **Simulation-Only Swaps**: The `swap_tokens` tool constructs real Uniswap transactions and simulates them using `eth_call`, ensuring accurate estimates without executing on-chain. This is safe for AI agents to use without risk of accidental transactions.

4. **Structured Logging**: Uses the `tracing` crate for comprehensive logging, allowing debugging and monitoring of all operations.

5. **Financial Precision**: Uses `rust_decimal` for all balance and price calculations to avoid floating-point precision issues common in financial applications.

## Known Limitations

1. **Rust Version**: Some dependencies may require Rust 1.83+. If you encounter compilation errors related to ICU or other dependencies, please upgrade Rust using `rustup update stable`.

2. **Uniswap V3**: While the tool supports specifying "v3", the current implementation simulates V2 swaps. Full V3 support would require additional logic for concentrated liquidity pools.

3. **Price Impact Calculation**: The price impact calculation is currently a placeholder. A full implementation would require fetching pool reserves and calculating the actual impact.

4. **Token Address Mapping**: The `get_token_price` tool requires either a token symbol (for CoinGecko) or a known token address mapping. Unknown addresses will return an error asking for a symbol.

5. **Gas Estimation**: Gas estimates are simplified and use standard values. A production implementation would use `eth_estimateGas` for more accurate estimates.

6. **Error Handling**: While comprehensive error handling is implemented, some edge cases (like malformed RPC responses) may need additional handling.

## Testing

Run tests with:
```bash
cargo test
```

Note: Most tests are marked with `#[ignore]` as they require network access to Ethereum RPC endpoints. To run integration tests:
```bash
cargo test -- --ignored
```

## Project Structure

```
src/
├── main.rs              # Entry point and server initialization
├── mcp/                 # MCP protocol implementation
│   ├── server.rs        # JSON-RPC 2.0 server
│   ├── handler.rs       # Request handler and tool routing
│   └── protocol.rs      # MCP protocol types
├── ethereum/            # Ethereum interaction layer
│   ├── provider.rs      # RPC client and basic operations
│   ├── erc20.rs         # ERC20 token utilities
│   └── uniswap.rs       # Uniswap swap simulation
├── tools/               # MCP tool implementations
│   ├── balance.rs       # get_balance tool
│   ├── price.rs         # get_token_price tool
│   └── swap.rs          # swap_tokens tool
└── wallet/              # Wallet management (placeholder)
```

## License

This project is provided as-is for assessment purposes.


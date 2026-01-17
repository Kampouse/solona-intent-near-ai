# NEAR Contract for Solana ↔ NEAR AI Messaging System

This contract serves as a bridge between Solana and NEAR, enabling AI message intents to be processed securely through OutLayer's Trusted Execution Environments (TEEs).

## Features

- **Intent Management**: Creates, tracks, and updates AI message intents
- **OutLayer Integration**: Seamlessly integrates with OutLayer for secure AI execution
- **Cross-Chain Callbacks**: Facilitates communication back to Solana contracts
- **Role-Based Access Control**: Ensures only authorized participants can perform operations
- **Retry Mechanisms**: Automatic retry logic for failed executions

## Key Functions

### Core Intent Functions

#### `create_intent`
Creates a new intent for processing. This function is called when a user on Solana wants to send a message to AI.

```rust
pub fn create_intent(
    creator: String,
    solana_account: String,
    operation: String,
    parameters: String,
    max_gas: U128,
    deadline: u64,
) -> u64
```

#### `process_intent`
Internal function that processes the intent based on its operation type. For AI messages, it calls OutLayer.

```rust
#[private]
pub fn process_intent(&mut self, intent_id: u64) -> Promise
```

#### `execute_ai_intent`
Executes an AI request through OutLayer's TEE environment.

```rust
#[private]
pub fn execute_ai_intent(&self, intent_id: u64, ai_request: &AIRequest) -> Promise
```

#### `complete_intent`
Updates intent status after successful execution.

```rust
#[private]
pub fn complete_intent(&mut self, intent_id: u64, result_data: String, gas_used: U128)
```

### View Functions

#### `get_intent`
Retrieves details of a specific intent.

```rust
pub fn get_intent(&self, intent_id: u64) -> Intent
```

#### `get_all_intents`
Retrieves a paginated list of intents.

```rust
pub fn get_all_intents(&self, from_index: Option<u64>, limit: Option<u64>) -> Vec<Intent>
```

#### `get_intent_status`
Retrieves just the status of an intent.

```rust
pub fn get_intent_status(&self, intent_id: u64) -> IntentStatus
```

### Admin Functions

#### `update_config`
Updates configuration parameters for the contract.

```rust
pub fn update_config(
    max_retry: Option<u8>,
    timeout_seconds: Option<u64>,
    allowed_contracts: Option<Vec<String>>,
    outlayer_contract: Option<AccountId>,
    ai_repo: Option<String>,
    ai_commit: Option<String>,
    ai_profile: Option<String>,
)
```

## Data Structures

### Intent
Represents a cross-chain intent with all necessary metadata:

```rust
pub struct Intent {
    pub id: u64,
    pub creator: String,
    pub solana_account: String,  // For callbacks
    pub operation: String,         // "ai_message", "swap", etc.
    pub parameters: String,        // JSON-encoded parameters
    pub max_gas: U128,
    pub deadline: u64,
    pub status: IntentStatus,
    pub created_at: u64,
    pub updated_at: Option<u64>,
    pub result: Option<String>,
    pub gas_used: Option<U128>,
    pub retry_count: u8,
}
```

### AIRequest & AIResponse
Structures for AI message execution:

```rust
pub struct AIRequest {
    pub prompt: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
}

pub struct AIResponse {
    pub response: String,
    pub model: String,
    pub tokens_used: u32,
    pub finish_reason: String,
}
```

## AI Message Flow

1. **Intent Creation**: A user on Solana creates an AI message intent through the Solana program
2. **Intent Processing**: The NEAR contract receives the intent and identifies it as an AI request
3. **OutLayer Execution**: The contract calls OutLayer to execute the AI request in a TEE
4. **AI Response**: The AI model processes the request and generates a response
5. **Result Storage**: The contract updates the intent with the AI response
6. **Cross-Chain Callback**: A mechanism triggers an update on the Solana contract

## Security Considerations

- **TEE Security**: AI execution happens in secure enclaves via OutLayer
- **Secrets Management**: API keys are stored encrypted and only decrypted in TEE
- **Access Control**: Role-based permissions prevent unauthorized actions
- **Input Validation**: All inputs are validated before processing
- **Retry Limits**: Maximum retry attempts prevent infinite loops

## Deployment

1. Build the contract:
```bash
./build.sh
```

2. Deploy to testnet:
```bash
near deploy your-account.testnet out/solana_near_intent_bridge.wasm
```

3. Initialize the contract:
```bash
near call your-account.testnet new '{"admin_id": "your-account.testnet"}' --accountId your-account.testnet
```

4. Configure OutLayer:
```bash
near call your-account.testnet update_config '{
  "outlayer_contract": "outlayer.testnet",
  "ai_repo": "https://github.com/outlayer-xyz/ai-ark",
  "ai_commit": "main",
  "ai_profile": "production"
}' --accountId your-account.testnet
```

## Testing

Run the unit tests to verify contract functionality:

```bash
cargo test --package solana-near-intent-bridge -- --nocapture
```

## Monitoring

Monitor the contract logs for real-time status updates:

```bash
near logs your-account.testnet --follow
```

## Configuration

The contract can be configured with the following parameters:

- `max_retry`: Maximum number of retry attempts for failed intents
- `timeout_seconds`: Time limit for intent execution
- `allowed_contracts`: List of allowed contract callers
- `outlayer_contract`: OutLayer contract account ID
- `ai_repo`: GitHub repository for AI execution
- `ai_commit`: Commit hash or branch for AI execution
- `ai_profile`: Profile for secrets management

## Integration with OutLayer

This contract integrates with OutLayer to execute AI requests in TEEs. The integration involves:

1. Creating a request to OutLayer with the AI parameters
2. Specifying the AI-ark repository for execution
3. Providing access to encrypted secrets (API keys)
4. Processing the AI response and updating the intent

## Error Handling

The contract includes robust error handling for:

- Invalid parameters
- OutOfGas errors
- Timeout errors
- Network issues
- TEE execution failures

## License

This contract is licensed under the MIT License.
use anyhow::Result;
use borsh::BorshSerialize;
use clap::Parser;
use log::{error, info};
use near_jsonrpc_client::methods::{
    query::RpcQueryRequest, view_changes::RpcViewChangesRequest,
    transaction::RpcTransactionStatusRequest,
};
use near_jsonrpc_client::{JsonRpcClient, Method};
use near_primitives::types::{BlockReference, Finality};
use near_primitives::views::QueryRequest;
use near_sdk::borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use tokio::time::{sleep, Duration};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// NEAR network (mainnet, testnet)
    #[arg(short, long, default_value = "testnet")]
    network: String,

    /// NEAR contract account ID
    #[arg(long, default_value = "solana-near-intent-bridge.testnet")]
    contract_id: String,

    /// Account ID for the bot
    #[arg(long)]
    account_id: String,

    /// Private key for the bot account
    #[arg(long)]
    private_key: String,

    /// Polling interval in seconds
    #[arg(long, default_value = "5")]
    poll_interval: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(crate = "near_sdk::serde")]
struct Intent {
    pub id: u64,
    pub creator: String,
    pub solana_account: String,
    pub operation: String,
    pub parameters: String,
    pub max_gas: near_sdk::json_types::U128,
    pub deadline: u64,
    pub status: IntentStatus,
    pub created_at: u64,
    pub updated_at: Option<u64>,
    pub result: Option<String>,
    pub gas_used: Option<near_sdk::json_types::U128>,
    pub retry_count: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(crate = "near_sdk::serde")]
enum IntentStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "processing")]
    Processing,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "cancelled")]
    Cancelled,
}

#[derive(Debug, Serialize, Deserialize)]
struct AIRequest {
    pub prompt: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
}

#[derive(Debug, Deserialize)]
struct AIResponse {
    pub response: String,
    pub model: String,
    pub tokens_used: u32,
    pub finish_reason: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct OutLayerRequest {
    source: Source,
    secrets_ref: SecretsRef,
    resource_limits: ResourceLimits,
    input_data: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Source {
    GitHub: GitHub,
}

#[derive(Debug, Serialize, Deserialize)]
struct GitHub {
    repo: String,
    commit: String,
    build_target: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct SecretsRef {
    profile: String,
    account_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct ResourceLimits {
    max_instructions: u64,
    max_memory_mb: u32,
    max_execution_seconds: u32,
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    let args = Args::parse();

    let rpc_url = match args.network.as_str() {
        "mainnet" => "https://rpc.mainnet.near.org",
        "testnet" => "https://rpc.testnet.near.org",
        _ => return Err(anyhow::anyhow!("Unsupported network: {}", args.network)),
    };

    let client = JsonRpcClient::connect(rpc_url);

    info!("NEAR Intent Bot started on {}", args.network);
    info!("Monitoring contract: {}", args.contract_id);

    let mut last_block_hash = None;

    loop {
        match run_bot_iteration(
            &client,
            &args.contract_id,
            &args.account_id,
            &args.private_key,
            &mut last_block_hash,
        )
        .await
        {
            Ok(_) => {
                sleep(Duration::from_secs(args.poll_interval)).await;
            }
            Err(e) => {
                error!("Error during bot iteration: {}", e);
                sleep(Duration::from_secs(args.poll_interval * 2)).await;
            }
        }
    }
}

async fn run_bot_iteration(
    client: &JsonRpcClient,
    contract_id: &str,
    bot_account_id: &str,
    bot_private_key: &str,
    last_block_hash: &mut Option<String>,
) -> Result<()> {
    // Get the latest block
    let latest_block = client
        .call(RpcViewChangesRequest {
            block_reference: BlockReference::Finality(Finality::Final),
            changes_limit: Some(100),
        })
        .await?;

    // Get the latest block hash
    let block_hash_str = match latest_block.block_hash {
        Some(hash) => {
            if last_block_hash.is_none() || last_block_hash.as_ref().unwrap() != &hash.to_string() {
                info!("New block detected: {}", hash);
                last_block_hash = Some(hash.to_string());
                hash.to_string()
            } else {
                // No new block, skip this iteration
                return Ok(());
            }
        }
        None => return Ok(()),
    };

    // Query for pending intents
    let pending_intents = get_pending_intents(client, contract_id).await?;

    if !pending_intents.is_empty() {
        info!("Found {} pending intents", pending_intents.len());
    }

    for intent in pending_intents {
        info!("Processing intent ID: {}", intent.id);

        // Check if the intent is an AI message
        if intent.operation == "ai_message" {
            match process_ai_intent(client, contract_id, bot_account_id, bot_private_key, &intent).await {
                Ok(_) => {
                    info!("Successfully processed AI intent ID: {}", intent.id);
                }
                Err(e) => {
                    error!("Failed to process AI intent ID {}: {}", intent.id, e);
                }
            }
        }
    }

    Ok(())
}

async fn get_pending_intents(client: &JsonRpcClient, contract_id: &str) -> Result<Vec<Intent>> {
    let query = RpcQueryRequest {
        block_reference: BlockReference::Finality(Finality::Final),
        request: near_primitives::views::QueryRequest::ViewFunction {
            account_id: contract_id.parse()?,
            method_name: "get_all_intents".to_string(),
            args: near_sdk::serde_json::json!({
                "from_index": null,
                "limit": 100
            })
            .to_string()
            .into_bytes(),
        },
    };

    let response = client.call(query).await?;
    let intents_json = response.kind.as_result()?;
    let intents = serde_json::from_slice::<Vec<Intent>>(&intents_json.result)?;

    // Filter for pending intents
    let pending_intents = intents
        .into_iter()
        .filter(|intent| match &intent.status {
            IntentStatus::Pending => true,
            _ => false,
        })
        .collect();

    Ok(pending_intents)
}

async fn process_ai_intent(
    client: &JsonRpcClient,
    contract_id: &str,
    bot_account_id: &str,
    bot_private_key: &str,
    intent: &Intent,
) -> Result<()> {
    // Parse AI request parameters
    let ai_request: AIRequest = serde_json::from_str(&intent.parameters)?;

    // Create OutLayer request for AI execution
    let outlayer_request = OutLayerRequest {
        source: Source {
            GitHub: GitHub {
                repo: "https://github.com/outlayer-xyz/ai-ark".to_string(),
                commit: "main".to_string(),
                build_target: "wasm32-wasip2".to_string(),
            },
        },
        secrets_ref: SecretsRef {
            profile: "production".to_string(),
            account_id: bot_account_id.to_string(),
        },
        resource_limits: ResourceLimits {
            max_instructions: 100000000,
            max_memory_mb: 128,
            max_execution_seconds: 60,
        },
        input_data: serde_json::json!({
            "prompt": ai_request.prompt,
            "model": ai_request.model,
            "temperature": ai_request.temperature,
            "max_tokens": ai_request.max_tokens
        })
        .to_string(),
    };

    // Execute the AI request using OutLayer
    let outlayer_contract = "outlayer.testnet".parse::<near_primitives::types::AccountId>()?;

    // This is a simplified version - in a real implementation, you would
    // create and sign a proper transaction to call the OutLayer contract
    info!("Calling OutLayer contract for AI execution...");

    // For demo purposes, we'll simulate the AI response
    let ai_response = AIResponse {
        response: format!(
            "This is a simulated response to: '{}'. In a real implementation, this would be the actual AI response.",
            ai_request.prompt
        ),
        model: ai_request.model.clone(),
        tokens_used: (ai_request.prompt.len() / 4) as u32 + 20, // Rough estimate
        finish_reason: "stop".to_string(),
    };

    // Convert AI response to JSON string
    let response_json = serde_json::to_string(&ai_response)?;

    // In a real implementation, you would now call back to the NEAR contract
    // with the result, and the NEAR contract would then call back to Solana

    info!("AI execution completed for intent ID: {}", intent.id);
    info!("AI Response: {}", ai_response.response);

    // For the demo, we'll just update the intent status directly
    // In a real implementation, you would submit a transaction to update the contract
    update_intent_with_result(client, contract_id, intent.id, &response_json).await?;

    Ok(())
}

async fn update_intent_with_result(
    client: &JsonRpcClient,
    contract_id: &str,
    intent_id: u64,
    result: &str,
) -> Result<()> {
    info!("Updating intent {} with result", intent_id);

    // In a real implementation, you would create and sign a transaction to update the intent
    // For this demo, we just log the result

    // To update the intent in production:
    // 1. Create a transaction to call `complete_intent` on the NEAR contract
    // 2. Sign it with the bot's private key
    // 3. Submit the transaction to the network
    // 4. Wait for confirmation

    info!("Intent {} updated with result", intent_id);
    Ok(())
}

// Helper function to execute a function call on NEAR
async fn call_function(
    client: &JsonRpcClient,
    account_id: &str,
    private_key: &str,
    contract_id: &str,
    method_name: &str,
    args: serde_json::Value,
) -> Result<()> {
    // This is a placeholder for implementing actual transaction submission
    // In a real implementation, you would:
    // 1. Get the latest block hash for the transaction
    // 2. Create a signed transaction with the function call
    // 3. Submit the transaction to the network
    // 4. Wait for confirmation

    info!("Calling {} on {} with args: {}", method_name, contract_id, args);
    Ok(())
}

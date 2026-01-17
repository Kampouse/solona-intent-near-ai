use borsh::BorshSchema;
use near_sdk::borsh::{self, BorshDeserialize, BorshSerialize};
use near_sdk::collections::LookupMap;
use near_sdk::json_types::U128;
use near_sdk::serde::{Deserialize, Serialize};
use schemars::JsonSchema;
use std::str::FromStr;

use near_sdk::{env, near, AccountId, BorshStorageKey, Gas, NearToken, Promise, PromiseOrValue};

// Custom wrapper for U128 to implement JsonSchema
#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize, Debug, Clone)]
#[serde(crate = "near_sdk::serde")]
#[derive(PartialEq, PartialOrd)]
pub struct U128Json(pub U128);

impl BorshSchema for U128Json {
    fn declaration() -> borsh::schema::Declaration {
        "U128".to_string()
    }

    fn add_definitions_recursively(
        definitions: &mut std::collections::BTreeMap<
            borsh::schema::Declaration,
            borsh::schema::Definition,
        >,
    ) {
        <String as BorshSchema>::add_definitions_recursively(definitions);
    }
}

impl JsonSchema for U128Json {
    fn schema_name() -> String {
        "U128".to_string()
    }

    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        gen.subschema_for::<String>()
    }
}

#[derive(BorshStorageKey, BorshSerialize)]
pub enum StorageKey {
    Intents,
    Roles,
    BridgeAuthorities,
    MessageNonces,
}

#[derive(
    BorshSerialize, BorshDeserialize, BorshSchema, JsonSchema, Serialize, Deserialize, Debug, Clone,
)]
#[serde(crate = "near_sdk::serde")]
pub struct Intent {
    #[serde(flatten)]
    pub base: IntentBase,
}

#[derive(
    BorshSerialize, BorshDeserialize, BorshSchema, JsonSchema, Serialize, Deserialize, Debug, Clone,
)]
#[serde(crate = "near_sdk::serde")]
pub struct IntentBase {
    pub id: u64,
    pub creator: String,
    pub solana_account: String,
    pub operation: String,
    pub parameters: String,
    pub max_gas: U128Json,
    pub deadline: u64,
    pub status: IntentStatus,
    pub created_at: u64,
    pub updated_at: Option<u64>,
    pub result: Option<String>,
    pub gas_used: Option<U128Json>,
    pub retry_count: u32,
}

#[derive(
    BorshSerialize, BorshDeserialize, JsonSchema, Serialize, Deserialize, Debug, PartialEq, Clone,
)]
#[serde(crate = "near_sdk::serde")]
pub enum IntentStatus {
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

impl BorshSchema for IntentStatus {
    fn declaration() -> borsh::schema::Declaration {
        "IntentStatus".to_string()
    }

    fn add_definitions_recursively(
        definitions: &mut std::collections::BTreeMap<
            borsh::schema::Declaration,
            borsh::schema::Definition,
        >,
    ) {
        <String as BorshSchema>::add_definitions_recursively(definitions);
    }
}

#[derive(Debug, PartialEq, BorshSerialize, BorshDeserialize, Clone)]
pub enum Role {
    Requester,
    Processor,
    Validator,
    Admin,
}

#[derive(BorshSerialize, BorshDeserialize, BorshSchema, Serialize, Deserialize, Debug, Clone)]
#[serde(crate = "near_sdk::serde")]
pub struct ExecutionConfig {
    pub max_retry: u32,
    pub timeout_seconds: u64,
    pub allowed_contracts: Vec<String>,
    pub outlayer_contract: String,
    pub ai_repo: String,
    pub ai_commit: String,
    pub ai_profile: String,
    pub bridge_authorities: Vec<String>,
}

// Cross-chain message structure
#[derive(
    BorshSerialize, BorshDeserialize, BorshSchema, JsonSchema, Serialize, Deserialize, Debug, Clone,
)]
#[serde(crate = "near_sdk::serde")]
pub struct CrossChainMessage {
    pub source_chain: String,   // "solana" or "near"
    pub target_chain: String,   // "solana" or "near"
    pub sender: String,         // Account ID or Pubkey
    pub recipient: String,      // Account ID or Pubkey
    pub nonce: u64,             // Unique message ID
    pub payload: String,        // Message content (JSON)
    pub signature: String,      // Signature from source chain authority
    pub timestamp: u64,         // Block timestamp
    pub intent_id: Option<u64>, // Related intent ID if applicable
}

// Bridge authority for cross-chain signature verification
#[derive(BorshSerialize, BorshDeserialize, JsonSchema, Serialize, Deserialize, Debug, Clone)]
#[serde(crate = "near_sdk::serde")]
pub struct BridgeAuthority {
    pub public_key: String, // Authority public key
    pub chain: String,      // Chain this authority signs for
    pub weight: u8,         // Voting weight for multisig
}

#[near(contract_state)]
pub struct Contract {
    pub intents: LookupMap<u64, Intent>,
    pub roles: LookupMap<AccountId, Role>,
    pub config: ExecutionConfig,
    pub intent_counter: u64,
    pub admin: AccountId,
    pub bridge_authorities: LookupMap<String, BridgeAuthority>,
    pub message_nonces: LookupMap<String, u64>, // track used nonces by sender
}

#[derive(
    BorshSerialize, BorshDeserialize, BorshSchema, JsonSchema, Serialize, Deserialize, Debug, Clone,
)]
#[serde(crate = "near_sdk::serde")]
pub struct NewIntent {
    pub id: u64,
    pub creator: String,
    pub solana_account: String,
    pub operation: String,
    pub parameters: String,
    pub max_gas: U128Json,
    pub deadline: u64,
}

#[derive(Debug, PartialEq, Serialize, Deserialize, BorshSerialize, BorshDeserialize, Clone)]
pub struct IntentExecutionResult {
    pub success: bool,
    pub result_data: String,
    pub gas_used: U128Json,
    pub logs: Vec<String>,
    pub timestamp: u64,
}

#[derive(Debug, PartialEq, Serialize, Deserialize, BorshSerialize, BorshDeserialize, Clone)]
pub struct AIRequest {
    pub prompt: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
}

#[derive(Debug, PartialEq, Serialize, Deserialize, BorshSerialize, BorshDeserialize, Clone)]
pub struct AIResponse {
    pub response: String,
    pub model: String,
    pub tokens_used: u32,
    pub finish_reason: String,
}

// Events for cross-chain communication
#[near(serializers=[borsh, json])]
pub struct IntentCreatedEvent {
    pub intent_id: u64,
    pub creator: String,
    pub solana_account: String,
    pub operation: String,
    pub parameters: String,
    pub deadline: u64,
    pub timestamp: u64,
}

#[near(serializers=[borsh, json])]
pub struct IntentCompletedEvent {
    pub intent_id: u64,
    pub success: bool,
    pub result: String,
    pub gas_used: U128,
    pub timestamp: u64,
}

#[near(serializers=[borsh, json])]
pub struct CrossChainMessageEvent {
    pub source_chain: String,
    pub target_chain: String,
    pub sender: String,
    pub recipient: String,
    pub nonce: u64,
    pub payload_hash: String, // Hash of the payload for verification
    pub timestamp: u64,
}

#[near(serializers=[borsh, json])]
pub struct AIRequestEvent {
    pub intent_id: u64,
    pub prompt: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
    pub timestamp: u64,
}

#[near(serializers=[borsh, json])]
pub struct AIResponseEvent {
    pub intent_id: u64,
    pub response: String,
    pub model: String,
    pub tokens_used: u32,
    pub finish_reason: String,
    pub timestamp: u64,
}

impl Default for Contract {
    fn default() -> Self {
        Self {
            intents: LookupMap::new(StorageKey::Intents),
            roles: LookupMap::new(StorageKey::Roles),
            config: ExecutionConfig {
                max_retry: 3,
                timeout_seconds: 300,
                allowed_contracts: vec![],
                outlayer_contract: "outlayer.testnet".to_string(),
                ai_repo: "https://github.com/example/ai-models".to_string(),
                ai_commit: "main".to_string(),
                ai_profile: "default".to_string(),
                bridge_authorities: vec!["authority1.solana".to_string()],
            },
            intent_counter: 0,
            admin: AccountId::from_str("admin.testnet").unwrap(),
            bridge_authorities: LookupMap::new(StorageKey::BridgeAuthorities),
            message_nonces: LookupMap::new(StorageKey::MessageNonces),
        }
    }
}

#[near]
impl Contract {
    #[init]
    pub fn new(admin_id: AccountId, solana_bridge_authority: String) -> Self {
        let mut contract = Contract {
            intents: LookupMap::new(StorageKey::Intents),
            roles: LookupMap::new(StorageKey::Roles),
            config: ExecutionConfig {
                max_retry: 3,
                timeout_seconds: 300,
                allowed_contracts: vec![],
                outlayer_contract: "outlayer.testnet".to_string(),
                ai_repo: "https://github.com/example/ai-models".to_string(),
                ai_commit: "main".to_string(),
                ai_profile: "default".to_string(),
                bridge_authorities: vec![solana_bridge_authority.clone()],
            },
            intent_counter: 0,
            admin: admin_id.clone(),
            bridge_authorities: LookupMap::new(StorageKey::BridgeAuthorities),
            message_nonces: LookupMap::new(StorageKey::MessageNonces),
        };

        // Initialize with a default bridge authority for Solana
        contract.bridge_authorities.insert(
            &solana_bridge_authority,
            &BridgeAuthority {
                public_key: "solana_bridge_authority_key".to_string(),
                chain: "solana".to_string(),
                weight: 100,
            },
        );

        // Set up admin role
        contract.roles.insert(&admin_id, &Role::Admin);

        contract
    }

    // Process a cross-chain message from Solana
    pub fn process_cross_chain_message(
        &mut self,
        message: CrossChainMessage,
    ) -> PromiseOrValue<bool> {
        // Verify the message is from Solana to NEAR
        assert_eq!(message.source_chain, "solana", "Source must be Solana");
        assert_eq!(message.target_chain, "near", "Target must be NEAR");

        // Check if this nonce has been used before (prevent replay attacks)
        let sender_key = format!("{}:{}", message.source_chain, message.sender);
        let last_nonce = self.message_nonces.get(&sender_key).unwrap_or(0);
        assert!(message.nonce > last_nonce, "Invalid or replayed nonce");

        // Verify signature of the message
        if !self.verify_cross_chain_signature(&message) {
            env::panic_str("Invalid message signature");
        }

        // Store the new nonce to prevent replay
        self.message_nonces.insert(&sender_key, &message.nonce);

        // Process the message payload
        let success =
            self.process_message_payload(&message.payload, message.nonce, &message.sender);

        // Emit cross-chain message processed event
        env::log_str(&format!(
            "Cross-chain message processed from {} to {}: nonce={}, success={}",
            message.source_chain, message.target_chain, message.nonce, success
        ));

        PromiseOrValue::Value(success)
    }

    // Verify the signature of a cross-chain message
    fn verify_cross_chain_signature(&self, message: &CrossChainMessage) -> bool {
        // In a real implementation, this would verify the signature against the
        // stored bridge authority public keys

        // For demonstration, we'll assume signature verification passes
        // In production, you would use near_sdk::crypto::verify_signature

        // Get the authority for the source chain
        if let Some(_authority) = self.bridge_authorities.get(&message.source_chain) {
            // Implement actual signature verification here
            // This would involve:
            // 1. Creating a hash of the message content (excluding signature)
            // 2. Using the authority's public key to verify the signature

            // For demo purposes, we'll just return true
            true
        } else {
            false
        }
    }

    // Process the payload of a cross-chain message
    fn process_message_payload(&mut self, payload: &str, nonce: u64, sender: &str) -> bool {
        // Parse the JSON payload to determine the action
        if let Ok(payload_json) = serde_json::from_str::<serde_json::Value>(payload) {
            if let Some(action) = payload_json.get("action").and_then(|v| v.as_str()) {
                match action {
                    "create_intent" => {
                        self.handle_create_intent_from_solana(&payload_json, nonce, sender)
                    }
                    "fulfill_intent" => {
                        self.handle_fulfill_intent_from_solana(&payload_json, nonce, sender)
                    }
                    _ => {
                        env::log_str(&format!("Unknown action: {}", action));
                        false
                    }
                }
            } else {
                env::log_str("No action specified in payload");
                false
            }
        } else {
            env::log_str("Invalid JSON payload");
            false
        }
    }

    // Handle intent creation from Solana
    fn handle_create_intent_from_solana(
        &mut self,
        payload: &serde_json::Value,
        _nonce: u64,
        sender: &str,
    ) -> bool {
        // Extract intent parameters from payload
        if let (Some(solana_account), Some(operation), Some(parameters)) = (
            payload.get("solana_account").and_then(|v| v.as_str()),
            payload.get("operation").and_then(|v| v.as_str()),
            payload.get("parameters").and_then(|v| v.as_str()),
        ) {
            // Create intent from Solana request
            let intent_id = self.create_intent(NewIntent {
                id: self.intent_counter + 1,
                creator: sender.to_string(),
                solana_account: solana_account.to_string(),
                operation: operation.to_string(),
                parameters: parameters.to_string(),
                max_gas: U128Json(U128::from(300_000_000_000_000)), // 300 TGas default
                deadline: env::block_timestamp() + 300,             // 5 minutes from now
            });

            // Immediately process the intent based on operation type
            let _ = self.process_intent(intent_id);

            true
        } else {
            env::log_str("Missing required intent parameters");
            false
        }
    }

    // Handle intent fulfillment from Solana
    fn handle_fulfill_intent_from_solana(
        &mut self,
        payload: &serde_json::Value,
        _nonce: u64,
        _sender: &str,
    ) -> bool {
        // Extract intent ID and result from payload
        if let (Some(intent_id), Some(result), Some(success)) = (
            payload.get("intent_id").and_then(|v| v.as_u64()),
            payload.get("result").and_then(|v| v.as_str()),
            payload.get("success").and_then(|v| v.as_bool()),
        ) {
            // Update intent with result
            self.complete_intent(intent_id, result.to_string(), success);

            true
        } else {
            env::log_str("Missing required fulfillment parameters");
            false
        }
    }

    // Create a new intent
    pub fn create_intent(&mut self, new_intent: NewIntent) -> u64 {
        self.assert_requester();
        self.validate_intent_params(&new_intent);

        let intent_id = self.intent_counter + 1;
        self.intent_counter = intent_id;

        let intent = Intent {
            base: IntentBase {
                id: intent_id,
                creator: new_intent.creator.clone(),
                solana_account: new_intent.solana_account.clone(),
                operation: new_intent.operation.clone(),
                parameters: new_intent.parameters.clone(),
                max_gas: new_intent.max_gas,
                deadline: new_intent.deadline,
                status: IntentStatus::Pending,
                created_at: env::block_timestamp(),
                updated_at: Some(env::block_timestamp()),
                result: None,
                gas_used: None,
                retry_count: 0,
            },
        };

        self.intents.insert(&intent_id, &intent);

        // Emit intent created event
        let creator_str = new_intent.creator.clone();
        let operation_str = new_intent.operation.clone();
        near_sdk::env::log_str(&format!(
            "IntentCreated: intent_id={}, creator={}, operation={}",
            intent_id, creator_str, operation_str
        ));

        env::log_str(&format!(
            "Created intent {} for operation {}",
            intent_id, new_intent.operation
        ));
        intent_id
    }

    // Process an intent
    pub fn process_intent(&mut self, intent_id: u64) -> PromiseOrValue<bool> {
        self.assert_processor_or_admin();

        let mut intent = self
            .intents
            .get(&intent_id)
            .unwrap_or_else(|| env::panic_str("Intent not found"));

        assert_eq!(
            intent.base.status,
            IntentStatus::Pending,
            "Intent is not pending"
        );
        assert!(
            intent.base.deadline > env::block_timestamp(),
            "Intent has expired"
        );

        // Update intent status to processing
        intent.base.status = IntentStatus::Processing;
        intent.base.updated_at = Some(env::block_timestamp());
        self.intents.insert(&intent_id, &intent);

        // Process intent based on operation type
        match intent.base.operation.as_str() {
            "ai_message" => {
                let _ = self.execute_ai_intent(intent_id);
                PromiseOrValue::Value(true)
            }
            "swap" => self.execute_swap_intent(intent_id),
            "transfer" => self.execute_transfer_intent(intent_id),
            "defi_op" => self.execute_defi_intent(intent_id),
            _ => self.execute_generic_intent(intent_id),
        }
    }

    // Execute AI intent
    pub fn execute_ai_intent(&self, intent_id: u64) -> Promise {
        let intent = self
            .intents
            .get(&intent_id)
            .unwrap_or_else(|| env::panic_str("Intent not found"));

        let ai_request: AIRequest = serde_json::from_str(&intent.base.parameters)
            .unwrap_or_else(|_| env::panic_str("Invalid AI request parameters"));

        // Emit AI request event for external AI service to process
        near_sdk::env::log_str(&format!(
            "AIRequest: intent_id={}, prompt={}",
            intent_id, ai_request.prompt
        ));

        // In a real implementation, this would call the OutLayer TEE service
        // For now, we'll simulate with a simple callback after a delay
        let callback_gas = Gas::from_tgas(30);
        Promise::new(env::current_account_id())
            .function_call(
                "complete_ai_intent".to_string(),
                serde_json::to_vec(&intent_id).unwrap(),
                NearToken::from_near(0), // No deposit needed
                callback_gas,
            )
            .then(Promise::new(env::current_account_id()).function_call(
                "fulfill_ai_intent".to_string(),
                serde_json::to_vec(&intent_id).unwrap(),
                NearToken::from_near(0), // No deposit needed
                callback_gas,
            ))
    }

    // Complete AI intent (called by the TEE service)
    pub fn complete_ai_intent(&mut self, intent_id: u64) {
        self.assert_processor_or_admin();

        let mut intent = self
            .intents
            .get(&intent_id)
            .unwrap_or_else(|| env::panic_str("Intent not found"));

        assert_eq!(
            intent.base.status,
            IntentStatus::Processing,
            "Intent is not processing"
        );

        // In a real implementation, this would receive the AI response from the TEE
        // For now, we'll generate a mock response
        let mock_response = AIResponse {
            response: "This is a mock AI response from NEAR".to_string(),
            model: "gpt-3.5-turbo".to_string(),
            tokens_used: 42,
            finish_reason: "stop".to_string(),
        };

        let response_json = serde_json::to_string(&mock_response)
            .unwrap_or_else(|_| "Failed to serialize AI response".to_string());

        intent.base.result = Some(response_json);
        intent.base.status = IntentStatus::Completed;
        intent.base.updated_at = Some(env::block_timestamp());
        intent.base.gas_used = Some(U128Json(U128::from(env::used_gas().as_gas() as u128)));

        self.intents.insert(&intent_id, &intent);

        // Send cross-chain message back to Solana with the result
        self.send_cross_chain_message_to_solana(
            &intent.base.solana_account,
            "ai_response",
            &intent.base.result.as_ref().unwrap(),
            intent_id,
        );

        // Emit intent completed event
        near_sdk::env::log_str(&format!(
            "IntentCompleted: intent_id={}, success={}",
            intent_id, true
        ));

        env::log_str(&format!("Completed AI intent {} with result", intent_id));
    }

    // Fulfill AI intent (sends response back to Solana)
    pub fn fulfill_ai_intent(&mut self, intent_id: u64) {
        self.assert_processor_or_admin();

        let intent = self
            .intents
            .get(&intent_id)
            .unwrap_or_else(|| env::panic_str("Intent not found"));

        // Extract AI response from result
        if let Some(result_json) = &intent.base.result {
            if let Ok(ai_response) = serde_json::from_str::<AIResponse>(result_json) {
                // Emit AI response event
                near_sdk::env::log_str(&format!(
                    "AIResponse: intent_id={}, response={}",
                    intent_id, ai_response.response
                ));
            }
        }

        // Send cross-chain message to Solana
        self.send_cross_chain_message_to_solana(
            &intent.base.solana_account,
            "ai_response",
            &intent
                .base
                .result
                .as_ref()
                .unwrap_or(&"Failed to get result".to_string()),
            intent_id,
        );

        env::log_str(&format!(
            "Fulfilled AI intent {} and sent response to Solana",
            intent_id
        ));
    }

    // Send cross-chain message to Solana
    fn send_cross_chain_message_to_solana(
        &mut self,
        solana_account: &str,
        action: &str,
        payload: &str,
        intent_id: u64,
    ) {
        // Get a new nonce for this message
        let sender_key = format!("near:{}", env::current_account_id());
        let current_nonce = self.message_nonces.get(&sender_key).unwrap_or(0) + 1;
        self.message_nonces.insert(&sender_key, &current_nonce);

        // Create cross-chain message
        let message_payload = serde_json::json!({
            "action": action,
            "intent_id": intent_id,
            "result": payload,
            "timestamp": env::block_timestamp(),
        });

        // In a real implementation, you would sign this message with your private key
        // For demonstration, we'll use a placeholder signature
        let cross_chain_message = CrossChainMessage {
            source_chain: "near".to_string(),
            target_chain: "solana".to_string(),
            sender: env::current_account_id().to_string(),
            recipient: solana_account.to_string(),
            nonce: current_nonce,
            payload: message_payload.to_string(),
            signature: "signed_by_near_contract".to_string(), // Placeholder signature
            timestamp: env::block_timestamp(),
            intent_id: Some(intent_id),
        };

        // Emit cross-chain message event
        near_sdk::env::log_str(&format!(
            "CrossChainMessage: source={}, target={}, nonce={}",
            cross_chain_message.source_chain,
            cross_chain_message.target_chain,
            cross_chain_message.nonce
        ));

        env::log_str(&format!(
            "Sent cross-chain message to Solana: action={}, nonce={}, intent_id={}",
            action, current_nonce, intent_id
        ));
    }

    // Execute swap intent
    pub fn execute_swap_intent(&mut self, intent_id: u64) -> PromiseOrValue<bool> {
        self.execute_generic_intent(intent_id)
    }

    // Execute transfer intent
    pub fn execute_transfer_intent(&mut self, intent_id: u64) -> PromiseOrValue<bool> {
        self.execute_generic_intent(intent_id)
    }

    // Execute DeFi intent
    pub fn execute_defi_intent(&mut self, intent_id: u64) -> PromiseOrValue<bool> {
        self.execute_generic_intent(intent_id)
    }

    // Execute generic intent
    pub fn execute_generic_intent(&mut self, intent_id: u64) -> PromiseOrValue<bool> {
        let intent = self
            .intents
            .get(&intent_id)
            .unwrap_or_else(|| env::panic_str("Intent not found"));

        // For generic intents, just complete with a success message
        let result = format!(
            "Executed {} operation with parameters: {}",
            intent.base.operation, intent.base.parameters
        );

        self.complete_intent(intent_id, result, true);

        PromiseOrValue::Value(true)
    }

    // Complete an intent with result
    pub fn complete_intent(&mut self, intent_id: u64, result: String, success: bool) {
        self.assert_processor_or_admin();

        let mut intent = self
            .intents
            .get(&intent_id)
            .unwrap_or_else(|| env::panic_str("Intent not found"));

        intent.base.result = Some(result);
        intent.base.status = if success {
            IntentStatus::Completed
        } else {
            IntentStatus::Failed
        };
        intent.base.updated_at = Some(env::block_timestamp());
        intent.base.gas_used = Some(U128Json(U128::from(env::used_gas().as_gas() as u128)));

        self.intents.insert(&intent_id, &intent);

        // Send cross-chain message back to Solana with the result
        self.send_cross_chain_message_to_solana(
            &intent.base.solana_account,
            "intent_result",
            &format!(
                "{{\"success\": {}, \"result\": \"{}\"}}",
                success,
                intent.base.result.as_ref().unwrap()
            ),
            intent_id,
        );

        // Emit intent completed event
        near_sdk::env::log_str(&format!(
            "IntentCompleted: intent_id={}, success={}",
            intent_id, success
        ));

        env::log_str(&format!(
            "Completed intent {} with success: {}",
            intent_id, success
        ));
    }

    // Get intent details
    pub fn get_intent(&self, intent_id: u64) -> Option<Intent> {
        self.intents.get(&intent_id)
    }

    // Get all intents
    pub fn get_all_intents(&self, from_index: Option<u64>, limit: Option<u64>) -> Vec<Intent> {
        let start = from_index.unwrap_or(0);
        let end = start + limit.unwrap_or(10);

        // For simplicity, we'll just iterate through a reasonable range
        let mut intents = Vec::new();
        let mut count = 0;

        for i in (start + 1)..=(start + end + 100) {
            if let Some(intent) = self.intents.get(&i) {
                if count >= (end - start) {
                    break;
                }
                intents.push(intent);
                count += 1;
            }
        }

        intents
    }

    // Get intent status
    pub fn get_intent_status(&self, intent_id: u64) -> Option<IntentStatus> {
        self.intents
            .get(&intent_id)
            .map(|intent| intent.base.status)
    }

    // Update configuration (admin only)
    pub fn update_config(
        &mut self,
        max_retry: Option<u32>,
        timeout_seconds: Option<u64>,
        allowed_contracts: Option<Vec<String>>,
        outlayer_contract: Option<String>,
        ai_repo: Option<String>,
        ai_commit: Option<String>,
        ai_profile: Option<String>,
    ) {
        self.assert_admin();

        if let Some(max_retry) = max_retry {
            self.config.max_retry = max_retry;
        }

        if let Some(timeout_seconds) = timeout_seconds {
            self.config.timeout_seconds = timeout_seconds;
        }

        if let Some(allowed_contracts) = allowed_contracts {
            self.config.allowed_contracts = allowed_contracts;
        }

        if let Some(outlayer_contract) = outlayer_contract {
            self.config.outlayer_contract = outlayer_contract;
        }

        if let Some(ai_repo) = ai_repo {
            self.config.ai_repo = ai_repo;
        }

        if let Some(ai_commit) = ai_commit {
            self.config.ai_commit = ai_commit;
        }

        if let Some(ai_profile) = ai_profile {
            self.config.ai_profile = ai_profile;
        }
    }

    // Add a bridge authority
    pub fn add_bridge_authority(&mut self, chain: String, public_key: String, weight: u8) {
        self.assert_admin();

        let authority = BridgeAuthority {
            public_key,
            chain: chain.clone(),
            weight,
        };

        self.bridge_authorities.insert(&chain, &authority);

        // Also update the config to include this authority
        if !self.config.bridge_authorities.contains(&chain) {
            self.config.bridge_authorities.push(chain);
        }
    }

    // Private helper methods
    fn validate_intent_params(&self, new_intent: &NewIntent) {
        assert!(
            new_intent.max_gas.0 > U128::from(0),
            "Max gas must be greater than 0"
        );
        assert!(
            new_intent.deadline > env::block_timestamp(),
            "Deadline must be in the future"
        );
    }

    fn assert_requester(&self) {
        match self.roles.get(&env::signer_account_id()) {
            Some(Role::Requester) | Some(Role::Admin) => (),
            _ => env::panic_str("Caller is not a requester"),
        }
    }

    fn assert_processor_or_admin(&self) {
        match self.roles.get(&env::signer_account_id()) {
            Some(Role::Processor) | Some(Role::Admin) => (),
            _ => env::panic_str("Caller is not a processor or admin"),
        }
    }

    fn assert_admin(&self) {
        match self.roles.get(&env::signer_account_id()) {
            Some(Role::Admin) => (),
            _ => env::panic_str("Caller is not an admin"),
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use near_sdk::test_utils::{accounts, VMContextBuilder};
    use near_sdk::testing_env;

    fn get_context(predecessor_account_id: AccountId) -> VMContextBuilder {
        let mut builder = VMContextBuilder::new();
        builder
            .current_account_id(accounts(0))
            .signer_account_id(predecessor_account_id.clone())
            .predecessor_account_id(predecessor_account_id);
        builder
    }

    #[test]
    fn test_create_intent() {
        let mut context = get_context(accounts(1));
        testing_env!(context.build());

        let mut contract = Contract::new(accounts(0), "authority1.solana".to_string());

        // Set up roles
        contract.roles.insert(&accounts(1), &Role::Requester);
        contract.roles.insert(&accounts(2), &Role::Processor);

        let intent = NewIntent {
            id: 1,
            creator: accounts(1).to_string(),
            solana_account: "11111111111111111111111111111111".to_string(),
            operation: "ai_message".to_string(),
            parameters: r#"{"prompt": "Hello NEAR", "model": "gpt-3.5-turbo", "temperature": 0.7, "max_tokens": 100}"#.to_string(),
            max_gas: U128::from(300_000_000_000_000),
            deadline: env::block_timestamp() + 1000,
        };

        let intent_id = contract.create_intent(intent);
        assert_eq!(intent_id, 1);

        let created_intent = contract.get_intent(intent_id).unwrap();
        assert_eq!(created_intent.base.operation, "ai_message");
        assert_eq!(created_intent.base.status, IntentStatus::Pending);
    }

    #[test]
    fn test_process_intent() {
        let mut context = get_context(accounts(2));
        testing_env!(context.build());

        let mut contract = Contract::new(accounts(0), "authority1.solana".to_string());

        // Set up roles
        contract.roles.insert(&accounts(1), &Role::Requester);
        contract.roles.insert(&accounts(2), &Role::Processor);

        // First create an intent
        let intent = NewIntent {
            id: 1,
            creator: accounts(1).to_string(),
            solana_account: "11111111111111111111111111111111".to_string(),
            operation: "ai_message".to_string(),
            parameters: r#"{"prompt": "Hello NEAR", "model": "gpt-3.5-turbo", "temperature": 0.7, "max_tokens": 100}"#.to_string(),
            max_gas: U128::from(300_000_000_000_000),
            deadline: env::block_timestamp() + 1000,
        };

        let intent_id = contract.create_intent(intent);

        // Then process it
        let _result = contract.process_intent(intent_id);

        let processed_intent = contract.get_intent(intent_id).unwrap();
        assert_eq!(processed_intent.base.status, IntentStatus::Processing);
    }
}

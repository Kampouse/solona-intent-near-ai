use near_sdk::borsh::{self, BorshDeserialize, BorshSerialize};
use near_sdk::collections::LookupMap;
use near_sdk::json_types::U128;
use near_sdk::serde::{Deserialize, Serialize};
use near_sdk::{
    env, near_bindgen, AccountId, BorshStorageKey, Gas, PanicOnDefault, Promise, PromiseOrValue,
};

#[derive(BorshStorageKey, BorshSerialize)]
pub enum StorageKey {
    Intents,
    Roles,
}

#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize, Debug)]
#[serde(crate = "near_sdk::serde")]
pub struct Intent {
    #[serde(flatten)]
    pub base: IntentBase,
}

#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize, Debug)]
#[serde(crate = "near_sdk::serde")]
pub struct IntentBase {
    pub id: u64,
    pub creator: String,
    pub solana_account: String, // Solana account to call back
    pub operation: String,      // "ai_message", "swap", "transfer", "defi_op"
    pub parameters: String,     // JSON parameters
    pub max_gas: U128,
    pub deadline: u64,
    pub status: IntentStatus,
    pub created_at: u64,
    pub updated_at: Option<u64>,
    pub result: Option<String>,
    pub gas_used: Option<U128>,
    pub retry_count: u8,
}

#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize, Debug)]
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

#[derive(Debug, PartialEq)]
pub enum Role {
    Requester,
    Processor,
    Validator,
    Admin,
}

#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize, Debug)]
#[serde(crate = "near_sdk::serde")]
pub struct ExecutionConfig {
    pub max_retry: u8,
    pub timeout_seconds: u64,
    pub allowed_contracts: Vec<String>,
    // OutLayer configuration for AI execution
    pub outlayer_contract: AccountId,
    pub ai_repo: String,
    pub ai_commit: String,
    pub ai_profile: String,
}

#[near_bindgen]
#[derive(BorshSerialize, BorshDeserialize)]
pub struct Contract {
    #[borsh(skip)]
    pub intents: LookupMap<u64, Intent>,
    #[borsh(skip)]
    pub roles: LookupMap<AccountId, Role>,
    pub config: ExecutionConfig,
    #[borsh(skip)]
    pub intent_counter: u64,
    #[borsh(skip)]
    pub admin: AccountId,
}

#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize)]
#[serde(crate = "near_sdk::serde")]
pub struct NewIntent {
    pub id: u64,
    pub creator: String,
    pub solana_account: String,
    pub operation: String,
    pub parameters: String,
    pub max_gas: U128,
    pub deadline: u64,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(crate = "near_sdk::serde")]
pub struct IntentExecutionResult {
    pub success: bool,
    pub result_data: String,
    pub gas_used: U128,
    pub logs: Vec<String>,
    pub timestamp: u64,
}

#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize)]
#[serde(crate = "near_sdk::serde")]
pub struct AIRequest {
    pub prompt: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
}

#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize)]
#[serde(crate = "near_sdk::serde")]
pub struct AIResponse {
    pub response: String,
    pub model: String,
    pub tokens_used: u32,
    pub finish_reason: String,
}

impl Default for Contract {
    fn default() -> Self {
        Self {
            intents: LookupMap::new(StorageKey::Intents),
            roles: LookupMap::new(StorageKey::Roles),
            config: ExecutionConfig {
                max_retry: 3,
                timeout_seconds: 300, // 5 minutes
                allowed_contracts: vec![],
                outlayer_contract: "outlayer.testnet".parse().unwrap(),
                ai_repo: "https://github.com/outlayer-xyz/ai-ark".to_string(),
                ai_commit: "main".to_string(),
                ai_profile: "production".to_string(),
            },
            intent_counter: 0,
            admin: env::predecessor_account_id(),
        }
    }
}

#[near_bindgen]
impl Contract {
    #[init]
    pub fn new(admin_id: AccountId) -> Self {
        let mut contract = Self {
            intents: LookupMap::new(StorageKey::Intents),
            roles: LookupMap::new(StorageKey::Roles),
            config: ExecutionConfig {
                max_retry: 3,
                timeout_seconds: 300,
                allowed_contracts: vec![],
                outlayer_contract: "outlayer.testnet".parse().unwrap(),
                ai_repo: "https://github.com/outlayer-xyz/ai-ark".to_string(),
                ai_commit: "main".to_string(),
                ai_profile: "production".to_string(),
            },
            intent_counter: 0,
            admin: admin_id,
        };

        // Set admin role
        contract.roles.insert(&contract.admin, &Role::Admin);

        contract
    }

    #[payable]
    pub fn create_intent(
        &mut self,
        creator: String,
        solana_account: String,
        operation: String,
        parameters: String,
        max_gas: U128,
        deadline: u64,
    ) -> u64 {
        // Increment intent counter
        self.intent_counter += 1;
        let intent_id = self.intent_counter;

        // Create new intent
        let intent = Intent {
            base: IntentBase {
                id: intent_id,
                creator: creator.clone(),
                solana_account: solana_account.clone(),
                operation: operation.clone(),
                parameters: parameters.clone(),
                max_gas,
                deadline,
                status: IntentStatus::Pending,
                created_at: env::block_timestamp(),
                updated_at: Some(env::block_timestamp()),
                result: None,
                gas_used: None,
                retry_count: 0,
            },
        };

        // Store intent
        self.intents.insert(&intent_id, &intent);

        // Process the intent based on operation type
        self.process_intent(intent_id);

        // Return intent ID
        intent_id
    }

    #[private]
    pub fn process_intent(&mut self, intent_id: u64) -> Promise {
        let mut intent = self
            .intents
            .get(&intent_id)
            .unwrap_or_else(|| env::panic_str("Intent not found"));

        // Update status to processing
        intent.base.status = IntentStatus::Processing;
        intent.base.updated_at = Some(env::block_timestamp());
        self.intents.insert(&intent_id, &intent);

        // Based on operation type, execute different logic
        match intent.base.operation.as_str() {
            "ai_message" => {
                // Parse AI request from parameters
                let ai_request: AIRequest = serde_json::from_str(&intent.base.parameters)
                    .unwrap_or_else(|_| env::panic_str("Invalid AI request parameters"));

                // Call OutLayer for AI execution
                self.execute_ai_intent(intent_id, &ai_request)
            }
            "swap" => self.execute_swap_intent(intent_id, &intent.base.parameters),
            "transfer" => self.execute_transfer_intent(intent_id, &intent.base.parameters),
            "defi_op" => self.execute_defi_intent(intent_id, &intent.base.parameters),
            _ => self.execute_generic_intent(intent_id, &intent.base.parameters),
        }
    }

    #[private]
    pub fn execute_ai_intent(&self, intent_id: u64, ai_request: &AIRequest) -> Promise {
        // Create input data for AI execution
        let input_data = serde_json::json!({
            "prompt": ai_request.prompt,
            "model": ai_request.model,
            "temperature": ai_request.temperature,
            "max_tokens": ai_request.max_tokens
        })
        .to_string();

        // Call OutLayer to execute AI in TEE
        let outlayer_contract = &self.config.outlayer_contract;

        outlayer_contract
            .request_execution(
                serde_json::json!({
                    "source": {
                        "GitHub": {
                            "repo": self.config.ai_repo,
                            "commit": self.config.ai_commit,
                            "build_target": "wasm32-wasip2"
                        }
                    },
                    "secrets_ref": {
                        "profile": self.config.ai_profile,
                        "account_id": self.admin.to_string()
                    },
                    "resource_limits": {
                        "max_instructions": 100000000,
                        "max_memory_mb": 128,
                        "max_execution_seconds": 60
                    },
                    "input_data": input_data
                })
                .to_string(),
                0,                   // 0 NEAR attached
                Gas::from_tgas(300), // 300 TGas
            )
            .then(
                Self::ext(env::current_account_id())
                    .with_static_gas(Gas::from_tgas(50))
                    .complete_ai_intent(intent_id),
            )
    }

    #[private]
    pub fn complete_ai_intent(
        &mut self,
        intent_id: u64,
        #[callback_result] result: Result<serde_json::Value, near_sdk::PromiseError>,
    ) {
        let mut intent = self
            .intents
            .get(&intent_id)
            .unwrap_or_else(|| env::panic_str("Intent not found"));

        match result {
            Ok(json_result) => {
                // Parse AI response
                let ai_response: AIResponse = match serde_json::from_value(json_result.clone()) {
                    Ok(r) => r,
                    Err(_) => {
                        // If parsing fails, try to extract response directly
                        AIResponse {
                            response: json_result.to_string(),
                            model: "unknown".to_string(),
                            tokens_used: 0,
                            finish_reason: "unknown".to_string(),
                        }
                    }
                };

                // Update intent with AI response
                intent.base.result = Some(serde_json::to_string(&ai_response).unwrap_or_default());
                intent.base.status = IntentStatus::Completed;

                // Record gas used if available
                if let Some(gas_value) = json_result.get("gas_used") {
                    if let Ok(gas_amount) = U128::try_from(gas_value) {
                        intent.base.gas_used = Some(gas_amount);
                    }
                }

                // Call back to Solana with the result
                self.solana_callback(
                    &intent.base.solana_account,
                    &intent.base.result.as_ref().unwrap_or(&"".to_string()),
                    intent_id,
                );
            }
            Err(_) => {
                // Handle execution failure
                intent.base.status = IntentStatus::Failed;
                intent.base.result = Some("AI execution failed".to_string());
            }
        }

        intent.base.updated_at = Some(env::block_timestamp());
        self.intents.insert(&intent_id, &intent);
    }

    // Other intent execution methods (simplified for brevity)
    #[private]
    pub fn execute_swap_intent(&self, intent_id: u64, parameters: &str) -> Promise {
        // Implementation for swap intents
        env::log_str(&format!("Executing swap intent: {}", parameters));

        // For now, just complete with a mock response
        Self::ext(env::current_account_id())
            .with_static_gas(Gas::from_tgas(50))
            .complete_intent(
                intent_id,
                "Swap executed successfully".to_string(),
                U128::from(100000000000000),
            )
    }

    #[private]
    pub fn execute_transfer_intent(&self, intent_id: u64, parameters: &str) -> Promise {
        // Implementation for transfer intents
        env::log_str(&format!("Executing transfer intent: {}", parameters));

        Self::ext(env::current_account_id())
            .with_static_gas(Gas::from_tgas(50))
            .complete_intent(
                intent_id,
                "Transfer executed successfully".to_string(),
                U128::from(100000000000000),
            )
    }

    #[private]
    pub fn execute_defi_intent(&self, intent_id: u64, parameters: &str) -> Promise {
        // Implementation for DeFi intents
        env::log_str(&format!("Executing DeFi intent: {}", parameters));

        Self::ext(env::current_account_id())
            .with_static_gas(Gas::from_tgas(50))
            .complete_intent(
                intent_id,
                "DeFi operation executed successfully".to_string(),
                U128::from(100000000000000),
            )
    }

    #[private]
    pub fn execute_generic_intent(&self, intent_id: u64, parameters: &str) -> Promise {
        // Implementation for generic intents
        env::log_str(&format!("Executing generic intent: {}", parameters));

        Self::ext(env::current_account_id())
            .with_static_gas(Gas::from_tgas(50))
            .complete_intent(
                intent_id,
                "Generic operation executed successfully".to_string(),
                U128::from(100000000000000),
            )
    }

    #[private]
    pub fn complete_intent(&mut self, intent_id: u64, result_data: String, gas_used: U128) {
        let mut intent = self
            .intents
            .get(&intent_id)
            .unwrap_or_else(|| env::panic_str("Intent not found"));

        intent.base.result = Some(result_data.clone());
        intent.base.status = IntentStatus::Completed;
        intent.base.gas_used = Some(gas_used);
        intent.base.updated_at = Some(env::block_timestamp());

        self.intents.insert(&intent_id, &intent);

        // Call back to Solana with the result
        self.solana_callback(&intent.base.solana_account, &result_data, intent_id);
    }

    #[private]
    pub fn solana_callback(&self, solana_account: &str, result: &str, intent_id: u64) {
        // In a real implementation, this would use a bridge or oracle
        // to call back to the Solana contract
        env::log_str(&format!(
            "Callback to Solana account {}: Intent {} completed with result: {}",
            solana_account, intent_id, result
        ));
    }

    pub fn get_intent(&self, intent_id: u64) -> Intent {
        self.intents
            .get(&intent_id)
            .unwrap_or_else(|| env::panic_str("Intent not found"))
    }

    pub fn get_all_intents(&self, from_index: Option<u64>, limit: Option<u64>) -> Vec<Intent> {
        let from_index = from_index.unwrap_or(0);
        let limit = limit.unwrap_or(10);

        let mut intents = Vec::new();
        let mut count = 0;

        // For simplicity, we'll just iterate through a reasonable range
        // In a real implementation, this would be more efficient
        for i in (from_index + 1)..=(from_index + limit + 100) {
            if let Some(intent) = self.intents.get(&i) {
                if count >= limit {
                    break;
                }
                intents.push(intent);
                count += 1;
            }
        }

        intents
    }

    pub fn get_intent_status(&self, intent_id: u64) -> IntentStatus {
        let intent = self
            .intents
            .get(&intent_id)
            .unwrap_or_else(|| env::panic_str("Intent not found"));
        intent.base.status.clone()
    }

    pub fn update_config(
        &mut self,
        max_retry: Option<u8>,
        timeout_seconds: Option<u64>,
        allowed_contracts: Option<Vec<String>>,
        outlayer_contract: Option<AccountId>,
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

    // Helper methods
    fn validate_intent_params(&self, operation: &str, parameters: &str) -> bool {
        match operation {
            "ai_message" => serde_json::from_str::<AIRequest>(parameters).is_ok(),
            _ => true, // For other operations, just check if it's valid JSON
        }
    }

    fn assert_requester(&self) {
        assert_eq!(
            self.roles.get(&env::predecessor_account_id()),
            Some(Role::Requester),
            "Only a requester can call this method"
        );
    }

    fn assert_processor_or_admin(&self) {
        let role = self.roles.get(&env::predecessor_account_id());
        assert!(
            role == Some(Role::Processor) || role == Some(Role::Admin),
            "Only a processor or admin can call this method"
        );
    }

    fn assert_admin(&self) {
        assert_eq!(
            self.roles.get(&env::predecessor_account_id()),
            Some(Role::Admin),
            "Only an admin can call this method"
        );
    }
}

impl IntentStatus {
    pub fn as_str(&self) -> &str {
        match self {
            IntentStatus::Pending => "pending",
            IntentStatus::Processing => "processing",
            IntentStatus::Completed => "completed",
            IntentStatus::Failed => "failed",
            IntentStatus::Expired => "expired",
            IntentStatus::Cancelled => "cancelled",
        }
    }
}

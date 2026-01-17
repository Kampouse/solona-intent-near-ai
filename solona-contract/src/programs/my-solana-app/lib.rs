use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};
use std::mem;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod my_solana_app {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        near_contract_id: String,
        bridge_authority: Pubkey,
    ) -> Result<()> {
        let bridge_state = &mut ctx.accounts.bridge_state;
        bridge_state.authority = bridge_authority;
        bridge_state.near_contract_id = near_contract_id;
        bridge_state.nonce = 0;
        bridge_state.bump = *ctx.bumps.get("bridge_state").unwrap();

        msg!(
            "Bridge initialized with NEAR contract: {}",
            bridge_state.near_contract_id
        );
        Ok(())
    }

    // Create an intent and send it to NEAR for processing
    pub fn create_intent(
        ctx: Context<CreateIntent>,
        intent_id: u64,
        operation: String,
        parameters: String,
        max_gas: u64,
        deadline: u64,
    ) -> Result<()> {
        let intent = &mut ctx.accounts.intent;
        let creator_key = ctx.accounts.creator.key();
        let bridge_state = &ctx.accounts.bridge_state;

        // Set intent details
        intent.intent_id = intent_id;
        intent.creator = creator_key;
        intent.operation = operation.clone();
        intent.parameters = parameters.clone();
        intent.max_gas = max_gas;
        intent.deadline = deadline;
        intent.status = IntentStatus::Pending;
        intent.timestamp = Clock::get()?.unix_timestamp;
        intent.near_tx_hash = None;
        intent.result = None;
        intent.bump = *ctx.bumps.get("intent").unwrap();

        // Transfer SOL to the intent account for execution fees
        let transfer_amount = ctx.accounts.intent_lamports.get_lamports();

        if transfer_amount > 0 {
            let cpi_accounts = Transfer {
                from: ctx.accounts.creator.to_account_info(),
                to: ctx.accounts.intent.to_account_info(),
                authority: ctx.accounts.creator.to_account_info(),
            };

            let cpi_program = ctx.accounts.system_program.to_account_info();
            let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);

            anchor_lang::system_program::transfer(cpi_ctx, transfer_amount)?;
        }

        // Create cross-chain message payload
        let cross_chain_payload = json!({
            "action": "create_intent",
            "intent_id": intent_id,
            "creator": creator_key.to_string(),
            "solana_account": creator_key.to_string(),
            "operation": operation,
            "parameters": parameters,
            "max_gas": max_gas,
            "deadline": deadline,
            "timestamp": Clock::get()?.unix_timestamp,
        })
        .to_string();

        // Generate nonce for this message
        let nonce = bridge_state.nonce + 1;

        // Create cross-chain message signature
        let signature = create_cross_chain_signature(
            &cross_chain_payload,
            nonce,
            &bridge_state,
            &ctx.accounts.creator,
        )?;

        // Create cross-chain message event
        emit!(CrossChainMessageEvent {
            source_chain: "solana".to_string(),
            target_chain: "near".to_string(),
            sender: creator_key.to_string(),
            recipient: bridge_state.near_contract_id.clone(),
            nonce,
            payload_hash: hash_payload(&cross_chain_payload),
            timestamp: Clock::get()?.unix_timestamp,
            signature,
            intent_id: Some(intent_id),
        });

        // Emit intent creation event
        emit!(IntentCreatedEvent {
            intent_account: ctx.accounts.intent.key(),
            intent_id,
            creator: creator_key,
            operation,
            max_gas,
            deadline,
        });

        Ok(())
    }

    // Process a cross-chain message from NEAR
    pub fn process_cross_chain_message(
        ctx: Context<ProcessCrossChainMessage>,
        message: CrossChainMessage,
    ) -> Result<()> {
        let bridge_state = &ctx.accounts.bridge_state;

        // Verify the message is from NEAR to Solana
        require!(
            message.source_chain == "near",
            ErrorCode::InvalidSourceChain
        );
        require!(
            message.target_chain == "solana",
            ErrorCode::InvalidTargetChain
        );

        // Verify signature
        verify_cross_chain_signature(&message, bridge_state)?;

        // Update nonce to prevent replay attacks
        let mut bridge_state_mut = &mut ctx.accounts.bridge_state;
        require!(
            message.nonce > bridge_state_mut.nonce,
            ErrorCode::InvalidNonce
        );
        bridge_state_mut.nonce = message.nonce;

        // Parse and process the message payload
        let payload: serde_json::Value =
            serde_json::from_str(&message.payload).map_err(|_| ErrorCode::InvalidPayload)?;

        let action = payload
            .get("action")
            .and_then(|v| v.as_str())
            .ok_or(ErrorCode::MissingAction)?;

        match action {
            "intent_result" => handle_intent_result(ctx, &payload),
            "ai_response" => handle_ai_response(ctx, &payload),
            _ => Err(ErrorCode::UnknownAction.into()),
        }
    }
}

// Handle intent result from NEAR
fn handle_intent_result(
    ctx: Context<ProcessCrossChainMessage>,
    payload: &serde_json::Value,
) -> Result<()> {
    let intent_id = payload
        .get("intent_id")
        .and_then(|v| v.as_u64())
        .ok_or(ErrorCode::MissingIntentId)?;

    let result_data = payload
        .get("result")
        .and_then(|v| v.as_str())
        .ok_or(ErrorCode::MissingResult)?;

    let success = payload
        .get("success")
        .and_then(|v| v.as_bool())
        .ok_or(ErrorCode::MissingSuccess)?;

    // Find the intent account
    let intent = &mut ctx.accounts.intent;
    require!(intent.intent_id == intent_id, ErrorCode::IntentIdMismatch);

    // Update intent with the result
    intent.result = Some(result_data.as_bytes().to_vec());
    intent.status = if success {
        IntentStatus::Completed
    } else {
        IntentStatus::Failed
    };
    intent.updated_at = Some(Clock::get()?.unix_timestamp);

    // Emit intent completion event
    emit!(IntentCompletedEvent {
        intent_account: intent.key(),
        intent_id,
        success,
    });

    msg!("Intent {} completed with success: {}", intent_id, success);
    Ok(())
}

// Handle AI response from NEAR
fn handle_ai_response(
    ctx: Context<ProcessCrossChainMessage>,
    payload: &serde_json::Value,
) -> Result<()> {
    let intent_id = payload
        .get("intent_id")
        .and_then(|v| v.as_u64())
        .ok_or(ErrorCode::MissingIntentId)?;

    // Find the intent account
    let intent = &mut ctx.accounts.intent;
    require!(intent.intent_id == intent_id, ErrorCode::IntentIdMismatch);
    require!(
        intent.operation == "ai_message",
        ErrorCode::InvalidOperation
    );

    // Update intent with the AI response
    intent.result = Some(payload.to_string().as_bytes().to_vec());
    intent.status = IntentStatus::Completed;
    intent.updated_at = Some(Clock::get()?.unix_timestamp);

    // Parse AI response details
    if let Some(response) = payload.get("response").and_then(|v| v.as_str()) {
        if let Some(model) = payload.get("model").and_then(|v| v.as_str()) {
            if let Some(tokens_used) = payload.get("tokens_used").and_then(|v| v.as_u64()) {
                // Emit AI response event
                emit!(AIResponseEvent {
                    intent_account: intent.key(),
                    intent_id,
                    response: response.to_string(),
                    model: model.to_string(),
                    tokens_used: tokens_used as u32,
                });
            }
        }
    }

    msg!("AI Intent {} completed with response", intent_id);
    Ok(())
}

// Create a signature for cross-chain messages
fn create_cross_chain_signature(
    payload: &str,
    nonce: u64,
    bridge_state: &BridgeState,
    signer: &Signer,
) -> Result<String> {
    // In a real implementation, this would use Ed25519 signature
    // For demonstration, we'll create a simple hash-based signature

    let message = format!(
        "{}:{}:{}:{}",
        payload,
        nonce,
        bridge_state.bump,
        signer.key()
    );

    let hash = anchor_lang::solana_program::hash::hash(message.as_bytes());
    Ok(bs58::encode(hash).into_string())
}

// Verify the signature of a cross-chain message
fn verify_cross_chain_signature(
    message: &CrossChainMessage,
    bridge_state: &BridgeState,
) -> Result<()> {
    // In a real implementation, this would verify the Ed25519 signature
    // against the bridge authority's public key

    // For demonstration, we'll just check that the signature is not empty
    require!(!message.signature.is_empty(), ErrorCode::InvalidSignature);

    // Check that the recipient is the expected NEAR contract
    require!(
        message.recipient == bridge_state.near_contract_id,
        ErrorCode::InvalidRecipient
    );

    Ok(())
}

// Hash the payload for integrity verification
fn hash_payload(payload: &str) -> String {
    let hash = anchor_lang::solana_program::hash::hash(payload.as_bytes());
    bs58::encode(hash).into_string()
}

// Helper function for JSON serialization
fn json<T>(value: T) -> String
where
    T: serde::Serialize,
{
    serde_json::to_string(&value).unwrap_or_default()
}

// Account structures
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = authority, space = 8 + BridgeState::INIT_SPACE)]
    pub bridge_state: Account<'info, BridgeState>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(intent_id: u64)]
pub struct CreateIntent<'info> {
    #[account(
        init,
        payer = creator,
        space = 8 + Intent::INIT_SPACE,
        seeds = [b"intent", creator.key().as_ref(), &intent_id.to_le_bytes()],
        bump
    )]
    pub intent: Account<'info, Intent>,

    #[account(
        seeds = [b"bridge_state"],
        bump = bridge_state.bump,
    )]
    pub bridge_state: Account<'info, BridgeState>,

    /// CHECK: This account is used to store lamports for the intent
    #[account(mut)]
    pub intent_lamports: AccountInfo<'info>,

    #[account(mut)]
    pub creator: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ProcessCrossChainMessage<'info> {
    #[account(
        mut,
        seeds = [b"bridge_state"],
        bump = bridge_state.bump,
    )]
    pub bridge_state: Account<'info, BridgeState>,

    #[account(
        mut,
        seeds = [b"intent", intent.creator.as_ref(), &intent.intent_id.to_le_bytes()],
        bump = intent.bump,
    )]
    pub intent: Account<'info, Intent>,

    /// CHECK: Authority that can process cross-chain messages
    pub authority: UncheckedAccount<'info>,
}

// Data structures
#[account]
#[derive(InitSpace)]
pub struct BridgeState {
    pub authority: Pubkey,
    pub near_contract_id: String,
    pub nonce: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Intent {
    #[max_len(50)]
    pub operation: String,
    #[max_len(1000)]
    pub parameters: String,
    pub max_gas: u64,
    pub deadline: u64,
    pub status: IntentStatus,
    pub timestamp: i64,
    pub updated_at: Option<i64>,
    #[max_len(88)] // Size of a transaction signature in base58
    pub near_tx_hash: Option<String>,
    pub result: Option<Vec<u8>>,
    pub intent_id: u64,
    pub creator: Pubkey,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, InitSpace)]
pub enum IntentStatus {
    Pending,
    Processing,
    Completed,
    Failed,
    Expired,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct CrossChainMessage {
    #[max_len(20)]
    pub source_chain: String,
    #[max_len(20)]
    pub target_chain: String,
    #[max_len(88)]
    pub sender: String,
    #[max_len(88)]
    pub recipient: String,
    pub nonce: u64,
    #[max_len(2000)]
    pub payload: String,
    #[max_len(176)] // Size of a signature in base58 (Ed25519)
    pub signature: String,
    pub timestamp: u64,
    pub intent_id: Option<u64>,
}

// Events
#[event]
pub struct IntentCreatedEvent {
    pub intent_account: Pubkey,
    pub intent_id: u64,
    pub creator: Pubkey,
    pub operation: String,
    pub max_gas: u64,
    pub deadline: u64,
}

#[event]
pub struct IntentCompletedEvent {
    pub intent_account: Pubkey,
    pub intent_id: u64,
    pub success: bool,
}

#[event]
pub struct CrossChainMessageEvent {
    pub source_chain: String,
    pub target_chain: String,
    pub sender: String,
    pub recipient: String,
    pub nonce: u64,
    pub payload_hash: String,
    pub timestamp: u64,
    pub signature: String,
    pub intent_id: Option<u64>,
}

#[event]
pub struct AIResponseEvent {
    pub intent_account: Pubkey,
    pub intent_id: u64,
    pub response: String,
    pub model: String,
    pub tokens_used: u32,
}

// Error codes
#[error_code]
pub enum ErrorCode {
    #[msg("Invalid source chain")]
    InvalidSourceChain,
    #[msg("Invalid target chain")]
    InvalidTargetChain,
    #[msg("Invalid signature")]
    InvalidSignature,
    #[msg("Invalid nonce")]
    InvalidNonce,
    #[msg("Invalid payload")]
    InvalidPayload,
    #[msg("Missing action in payload")]
    MissingAction,
    #[msg("Unknown action")]
    UnknownAction,
    #[msg("Missing intent ID")]
    MissingIntentId,
    #[msg("Missing result")]
    MissingResult,
    #[msg("Missing success flag")]
    MissingSuccess,
    #[msg("Intent ID mismatch")]
    IntentIdMismatch,
    #[msg("Invalid operation for this response")]
    InvalidOperation,
    #[msg("Invalid recipient")]
    InvalidRecipient,
}

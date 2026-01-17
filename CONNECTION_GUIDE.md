# Solana-NEAR Event-Driven Bridge Connection Guide

## What to Connect & How

```
┌─────────────┐    1. Create Intent    ┌─────────────┐    2. Emit Event    ┌──────────────┐
│             │ ───────────────────► │             │ ──────────────────► │              │
│   USER      │                      │   SOLANA    │                     │  BRIDGE      │
│   WALLET    │◄─────────────────── │   CONTRACT   │◄────────────────── │   SERVICE    │
│             │   6. Read Result    │             │   3. Detect Event  │              │
└─────────────┘                      └─────────────┘                     └──────────┘
                                                                         │
                                                                         │ 4. Send Message
                                                                         ▼
                                                                   ┌──────────────┐
                                                                   │              │
                                                                   │     NEAR     │
                                                                   │   CONTRACT   │
                                                                   │              │
                                                                   └──────────────┘
                                                                         │ 5. Emit Result
                                                                         │
                                                                         ▼
                                                                   ┌──────────────┐
                                                                   │              │
                                                                   │  AI/TEE/DEFI │
                                                                   │   SERVICES    │
                                                                   │              │
                                                                   └──────────────┘
```

## Quick Connection Steps

### 1. Setup Environment
```bash
cd sol/bridge-service
cp .env.example .env
# Edit .env with your details
```

### 2. Deploy Contracts

**NEAR Contract:**
```bash
cd sol/near-contract-test
near build
near deploy --account-id YOUR_ACCOUNT.testnet \
  --wasm-file target/wasm32-unknown-unknown/release/solana_near_intent_bridge.wasm

# Initialize with your bridge authority public key
near call YOUR_ACCOUNT.testnet new \
  '{"admin_id": "YOUR_ACCOUNT.testnet", "solana_bridge_authority": "BRIDGE_PUBKEY"}' \
  --account-id YOUR_ACCOUNT.testnet
```

**Solana Contract:**
```bash
cd sol/my-solana-app
anchor build
anchor deploy --provider.cluster devnet

# Initialize with NEAR contract ID
anchor test --skip-local-validator --provider.cluster devnet -- \
  --near-contract-id YOUR_ACCOUNT.testnet \
  --bridge-authority BRIDGE_PUBKEY
```

### 3. Start Bridge Service
```bash
cd sol/bridge-service
npm install
npm start
```

### 4. Test Connection
```bash
# Create an intent on Solana
solana program call PROGRAM_ID \
  createIntent \
  --intent-id 1 \
  --operation "ai_message" \
  --parameters '{"prompt":"Hello"}' \
  --max-gas 300000000000000 \
  --deadline 1640995200

# The bridge service will automatically:
# 1. Detect the event
# 2. Send to NEAR
# 3. Process the AI request
# 4. Return result to Solana
# 5. Update the intent
```

## What Connects to What

```
SOLANA CONTRACT
│
├─ Emits: IntentCreatedEvent → BRIDGE SERVICE
│
└─ Receives: Cross-Chain Messages from BRIDGE SERVICE
   └─ Updates: Intent status & results

BRIDGE SERVICE
│
├─ Listens: Solana Events (WebSocket)
│
├─ Sends: Cross-Chain Messages → NEAR CONTRACT
│
├─ Listens: NEAR Events (Polling)
│
└─ Sends: Cross-Chain Messages → SOLANA CONTRACT

NEAR CONTRACT
│
├─ Receives: Cross-Chain Messages from BRIDGE SERVICE
│
├─ Processes: Intents (AI, Swap, Transfer, DeFi)
│
└─ Emits: IntentResultEvent → BRIDGE SERVICE
```

## What You Need

1. **NEAR Account & Contract**
   - Account: `YOUR_ACCOUNT.testnet`
   - Contract: `solana-near-intent-bridge.testnet`

2. **Solana Program ID**
   - Program: `Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS`

3. **Bridge Service**
   - Solana Bridge Authority (public key)
   - NEAR Bridge Account (private key)

4. **Connection Settings**
   - Solana RPC: `https://api.devnet.solana.com`
   - NEAR RPC: `https://rpc.testnet.near.org`

## How It Works (Simple)

1. **User** creates intent on Solana
2. **Solana** emits event
3. **Bridge** detects event via WebSocket
4. **Bridge** sends message to NEAR
5. **NEAR** processes intent (AI, etc.)
6. **NEAR** emits result event
7. **Bridge** detects NEAR event via polling
8. **Bridge** sends result to Solana
9. **User** reads completed intent

**Result: No bots needed! Just events and bridge service.**
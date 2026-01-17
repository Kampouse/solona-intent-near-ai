# Solana-NEAR Event-Driven Bridge: Mainnet Deployment Guide

This guide walks through deploying the event-driven cross-chain bridge system to mainnet.

## Prerequisites

1. **NEAR Account**: Create at [near.org](https://near.org/create) if you don't have one
2. **Solana Wallet**: Create at [solana.com](https://solana.com/wallet)
3. **Funding**: Both accounts need tokens for deployment and transactions

## Step 1: Prepare Environment

### Install Rust 1.86.0 (NEAR Requirement)
```bash
curl --proto '=https' --silent --location https://sh.rustup.rs | sh -s -- -y
rustup toolchain install 1.86.0 --allow-downgrade --profile minimal
rustup default 1.86.0-$(rustup show | grep "Default host" | awk '{print $3}')
```

### Install NEAR CLI
```bash
npm install -g near-cli
```

### Install Solana CLI
```bash
sh -c "$(curl -sSfL https://release.solana.com/v1.18.26/install)"
```

### Install Anchor
```bash
cargo install avm --version ^0.25.0
avm install latest
avm use latest
```

## Step 2: Deploy NEAR Contract

### Build Contract
```bash
cd sol/near-contract-test
cargo build --target wasm32-unknown-unknown --release
```

### Deploy to Mainnet
```bash
# Replace YOUR_ACCOUNT with your actual NEAR account ID
near deploy --account-id YOUR_ACCOUNT.near \
  --wasm-file target/wasm32-unknown-unknown/release/solana_near_intent_bridge.wasm \
  --network-id mainnet \
  --amount 0.1

# Initialize contract (get bridge authority key from Step 3)
near call YOUR_ACCOUNT.near new \
  '{"admin_id": "YOUR_ACCOUNT.near", "solana_bridge_authority": "YOUR_SOLANA_BRIDGE_PUBKEY"}' \
  --account-id YOUR_ACCOUNT.near \
  --network-id mainnet \
  --amount 0.01
```

## Step 3: Prepare Solana Bridge Authority

### Generate Bridge Key
```bash
# Generate a new keypair for the bridge service
solana-keygen new -o bridge-keypair.json

# Get the public key (needed for NEAR initialization)
solana-keygen pubkey bridge-keypair.json
# Save this public key, you'll need it in Step 2
```

### Fund Bridge Account
```bash
# Send SOL to the bridge authority public key
solana transfer <BRIDGE_PUBLIC_KEY> 0.1 --network mainnet-beta
```

## Step 4: Deploy Solana Contract

### Configure Anchor for Mainnet
Update `sol/my-solana-app/Anchor.toml`:
```toml
[tool.anchor]
registry = "https://api.mainnet-beta.solana.com"

[programs.mainnet]
solana_near_intent_bridge = "YOUR_PROGRAM_ID"
```

### Build Program
```bash
cd sol/my-solana-app
anchor build
```

### Deploy to Mainnet
```bash
anchor deploy --provider.cluster mainnet
```

### Initialize Program
```bash
anchor test --skip-local-validator --provider.cluster mainnet -- \
  --near-contract-id YOUR_ACCOUNT.near \
  --bridge-authority YOUR_SOLANA_BRIDGE_PUBKEY
```

## Step 5: Setup Bridge Service

### Configure Environment
Create `sol/bridge-service/.env`:
```bash
# Solana Configuration
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
SOLANA_PROGRAM_ID=YOUR_PROGRAM_ID
SOLANA_BRIDGE_AUTHORITY=YOUR_SOLANA_BRIDGE_PUBKEY

# NEAR Configuration
NEAR_NETWORK=mainnet
NEAR_NODE_URL=https://rpc.mainnet.near.org
NEAR_CONTRACT_ID=YOUR_ACCOUNT.near
NEAR_ACCOUNT_ID=YOUR_ACCOUNT.near
NEAR_KEY_PATH=./near-account.json

# Bridge Configuration
POLLING_INTERVAL=3000
RETRY_ATTEMPTS=5
RETRY_DELAY=2000
```

### Setup NEAR Account Credentials
```bash
# Create NEAR account credentials file
mkdir -p ~/.near-credentials/default/
near login --network-id mainnet

# Copy credentials to bridge service
cp ~/.near-credentials/default/YOUR_ACCOUNT.near.json sol/bridge-service/near-account.json
```

### Copy Bridge Keypair
```bash
# Copy bridge keypair to service directory
cp bridge-keypair.json sol/bridge-service/
```

### Start Bridge Service
```bash
cd sol/bridge-service
npm install
npm start
```

## Step 6: Verify Deployment

### Test NEAR Contract
```bash
# Check contract state
near view YOUR_ACCOUNT.near get_config '{}' --network-id mainnet

# Test bridge authority
near view YOUR_ACCOUNT.near get_bridge_authority '{"chain": "solana"}' --network-id mainnet
```

### Test Solana Contract
```bash
# Get bridge state
solana account <BRIDGE_STATE_ACCOUNT> --url mainnet-beta

# Check program is deployed
solana program show YOUR_PROGRAM_ID --url mainnet-beta
```

### Test Bridge Connection
```bash
# Create a test intent on Solana
solana program call YOUR_PROGRAM_ID \
  createIntent \
  --intent-id 1 \
  --operation "ai_message" \
  --parameters '{"prompt":"Hello from mainnet"}' \
  --max-gas 300000000000000 \
  --deadline $(date -v+1H +%s) \
  --url mainnet-beta

# Bridge service should detect this and:
# 1. Create cross-chain message
# 2. Send to NEAR
# 3. Process intent
# 4. Return result
# 5. Update Solana intent
```

## Step 7: Production Considerations

### Security
- Use multi-sig for bridge authority if handling significant value
- Implement rate limiting on intent creation
- Monitor for unusual activity

### Reliability
- Run bridge service on multiple servers for redundancy
- Use managed services like AWS ECS or Kubernetes
- Set up alerting for bridge service failures

### Scaling
- Implement proper event indexing (The Graph for Solana, Subquery for NEAR)
- Add load balancing for high-volume scenarios
- Consider sharding intent storage

### Monitoring
- Log all bridge transactions
- Set up dashboards for contract states
- Alert on failed cross-chain messages

## Troubleshooting

### Common Issues
1. **Contract deployment fails**
   - Check account has sufficient tokens
   - Verify network configuration
   - Ensure toolchain compatibility (Rust 1.86.0 for NEAR)

2. **Bridge service doesn't detect events**
   - Verify WebSocket connection to Solana
   - Check NEAR polling intervals
   - Ensure correct contract addresses

3. **Cross-chain messages fail**
   - Verify signature format
   - Check nonce tracking
   - Confirm bridge authority keys

### Debug Commands
```bash
# Check NEAR transaction logs
near view YOUR_ACCOUNT.near get_all_intents '{}' --network-id mainnet

# Check Solana transaction logs
solana transaction <TX_SIGNATURE> --url mainnet-beta

# Monitor bridge service logs
journalctl -u bridge-service -f
```

## Next Steps

1. Create a frontend interface for users
2. Implement additional intent types
3. Add support for more external services
4. Consider integration with established bridges like Wormhole

Your event-driven cross-chain bridge is now live on mainnet!
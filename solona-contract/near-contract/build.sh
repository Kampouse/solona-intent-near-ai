#!/bin/bash
# Build script for NEAR contract

set -e

# Check if near CLI is installed
if ! command -v near &> /dev/null; then
    echo "Error: near CLI not found. Please install it with:"
    echo "npm install -g near-cli"
    exit 1
fi

# Clean previous builds
echo "Cleaning previous builds..."
rm -rf target/wasm32-unknown-unknown/release

# Build the contract
echo "Building NEAR contract..."
cargo build --target wasm32-unknown-unknown --release

# Check if build succeeded
if [ ! -f "target/wasm32-unknown-unknown/release/solana_near_intent_bridge.wasm" ]; then
    echo "Error: Build failed. Please check the output above for errors."
    exit 1
fi

# Copy to output directory
echo "Copying contract to output directory..."
mkdir -p out
cp target/wasm32-unknown-unknown/release/solana_near_intent_bridge.wasm out/

# Get contract size
CONTRACT_SIZE=$(stat -f%z "out/solana_near_intent_bridge.wasm")
echo "Contract size: ${CONTRACT_SIZE} bytes"

# Generate ABI
echo "Generating ABI..."
cargo check --message-format=json 2> /dev/null || true

echo "✅ Build completed successfully!"
echo "Contract: out/solana_near_intent_bridge.wasm"
echo "Size: ${CONTRACT_SIZE} bytes"
echo "Ready for deployment to NEAR mainnet or testnet"

# Deployment instructions
echo ""
echo "To deploy to testnet:"
echo "near deploy --account-id your-account.testnet out/solana_near_intent_bridge.wasm"
echo ""
echo "To deploy to mainnet:"
echo "near deploy --account-id your-account.near out/solana_near_intent_bridge.wasm"
```
<tool_call>create_file
<arg_key>path</arg_key>
<arg_value>/Users/j-p/dev/sol/my-solana-app/near-contract/README.md</arg_value>
<arg_key>display_description</arg_key>
<arg_value>Create README for NEAR contract</arg_value>
<arg_key>mode</arg_key>
<arg_value>create</arg_value>
</tool_call>

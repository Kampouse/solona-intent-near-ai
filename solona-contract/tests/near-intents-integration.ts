import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { MySolanaApp } from "../target/types/my_solana_app";
import { expect } from "chai";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";

// Mock NEAR Intents data structures for demo purposes
interface NearIntentRequest {
  intentId: number;
  operation: string;
  parameters: any;
}

interface NearIntentResponse {
  intentId: number;
  result: any;
  success: boolean;
  txHash: string;
}

// Mock NEAR Intents API functions for demo
class NearIntentsAPI {
  static async createIntent(request: NearIntentRequest): Promise<NearIntentResponse> {
    console.log("Sending intent to NEAR:", request);

    // In real implementation, this would make an API call to NEAR Intents
    // For demo, we'll simulate a successful response
    return new Promise(resolve => {
      setTimeout(() => {
        resolve({
          intentId: request.intentId,
          result: {
            swappedAmount: "100",
            token: "USDC",
            fromChain: "solana",
            toChain: "near"
          },
          success: true,
          txHash: "0x" + Math.random().toString(16).substring(2, 66)
        });
      }, 1000);
    });
  }
}

describe("NEAR Intents Integration Demo", () => {
  // Configure the client to use the local cluster
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.MySolanaApp as Program<MySolanaApp>;

  // Generate new keypairs for the demo
  const intentKeypair = Keypair.generate();
  const bridgeKeypair = Keypair.generate();

  it("Creates a NEAR Intent from Solana", async () => {
    console.log("\n=== Step 1: Creating NEAR Intent from Solana ===");

    // Define our intent - we want to swap SOL for USDC via NEAR Intents
    const intentRequest: NearIntentRequest = {
      intentId: Date.now() % 1000000,
      operation: "swap",
      parameters: {
        fromToken: "SOL",
        toToken: "USDC",
        amount: "0.1",
        slippage: "0.5"
      }
    };

    // Convert to bytes for Solana storage
    const intentData = Buffer.from(JSON.stringify(intentRequest));

    // Create the intent on Solana
    await program.methods
      .createNearIntent(Array.from(intentData))
      .accounts({
        intentAccount: intentKeypair.publicKey,
        bridgeAccount: bridgeKeypair.publicKey,
        creator: provider.wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([intentKeypair, bridgeKeypair])
      .rpc();

    console.log("✅ Created NEAR Intent on Solana with ID:", intentRequest.intentId);

    // Fetch the created intent account to verify
    const intentAccount = await program.account.nearIntentAccount.fetch(
      intentKeypair.publicKey
    );

    expect(intentAccount.intentId).to.equal(intentRequest.intentId);
    expect(intentAccount.status.pending).to.be.true;
    console.log("✅ Intent stored on Solana with status: Pending");
  });

  it("Sends intent to NEAR and gets response", async () => {
    console.log("\n=== Step 2: Processing Intent with NEAR ===");

    // Fetch the intent data from Solana
    const intentAccount = await program.account.nearIntentAccount.fetch(
      intentKeypair.publicKey
    );

    // Parse the intent data
    const intentRequest: NearIntentRequest = JSON.parse(
      Buffer.from(intentAccount.intentData).toString()
    );

    console.log("Sending to NEAR:", intentRequest);

    // Send to NEAR Intents API (mock)
    const nearResponse = await NearIntentsAPI.createIntent(intentRequest);

    console.log("✅ NEAR processed intent successfully");
    console.log("Response:", nearResponse);

    // Convert NEAR response to bytes for storage on Solana
    const responseBytes = Buffer.from(JSON.stringify(nearResponse));

    // Update the intent on Solana with NEAR's response
    await program.methods
      .fulfillNearIntent(Array.from(responseBytes))
      .accounts({
        intentAccount: intentKeypair.publicKey,
        bridgeAccount: bridgeKeypair.publicKey,
        authority: provider.wallet.publicKey,
      })
      .rpc();

    console.log("✅ Updated Solana intent with NEAR response");
  });

  it("Verifies the round-trip Solana->NEAR->Solana flow", async () => {
    console.log("\n=== Step 3: Verifying Complete Flow ===");

    // Fetch the updated intent account
    const intentAccount = await program.account.nearIntentAccount.fetch(
      intentKeypair.publicKey
    );

    // Fetch the bridge account
    const bridgeAccount = await program.account.nearBridgeAccount.fetch(
      bridgeKeypair.publicKey
    );

    // Verify the intent was completed
    expect(intentAccount.status.completed).to.be.true;
    console.log("✅ Intent status is now: Completed");

    // Verify the bridge account has the NEAR callback data
    expect(bridgeAccount.nearCallbackData.length).to.be.greaterThan(0);
    console.log("✅ Bridge account updated with NEAR callback data");

    // Parse and display the result
    const nearResponse: NearIntentResponse = JSON.parse(
      Buffer.from(intentAccount.result || "[]").toString()
    );

    console.log("\n=== Demo Results ===");
    console.log("Intent ID:", nearResponse.intentId);
    console.log("Success:", nearResponse.success);
    console.log("Result:", nearResponse.result);
    console.log("NEAR Transaction Hash:", nearResponse.txHash);

    console.log("\n🎉 Demo completed successfully!");
    console.log("📝 Summary:");
    console.log("  1. Created intent on Solana");
    console.log("  2. Sent to NEAR Intents for processing");
    console.log("  3. NEAR executed the intent (swap tokens)");
    console.log("  4. Received result back on Solana");
    console.log("\n🔗 This demonstrates seamless cross-chain intent execution!");
  });
});
```

Now let's create a simple frontend demo to visualize this flow:
<tool_call>create_directory
<arg_key>path</arg_key>
<arg_value>/Users/j-p/dev/sol/my-solana-app/frontend-demo</arg_value>
</tool_call>

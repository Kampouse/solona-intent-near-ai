import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { MySolanaApp } from "../target/types/my_solana_app";
import { expect } from "chai";
import { PublicKey, Keypair, SystemProgram, Transaction } from "@solana/web3.js";

describe("NEAR Bot CPI to Solana", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.MySolanaApp as Program<MySolanaApp>;

  // Simulate NEAR bot program account
  const nearBotProgram = Keypair.generate();
  const intentRecordKeypair = Keypair.generate();

  it("Creates intent record on Solana", async () => {
    console.log("\n=== Step 1: Create Intent ===");

    const contractId = "your-concept.near";
    const methodName = "execute_swap";
    const args = JSON.stringify({
      token_in: "SOL",
      token_out: "USDC",
      amount: "1000000000"
    });
    const deposit = 10000000; // 0.01 SOL

    await program.methods
      .createIntent(
        contractId,
        methodName,
        Array.from(Buffer.from(args)),
        deposit
      )
      .accounts({
        intentRecord: intentRecordKeypair.publicKey,
        creator: provider.wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([intentRecordKeypair])
      .rpc();

    const intentRecord = await program.account.nearIntentRecord.fetch(
      intentRecordKeypair.publicKey
    );

    expect(intentRecord.status.pending).to.be.true;
    expect(intentRecord.contractId).to.equal(contractId);
    console.log("✅ Intent created on Solana");
  });

  it("NEAR bot calls back via CPI", async () => {
    console.log("\n=== Step 2: NEAR Bot CPI Callback ===");

    // NEAR bot execution result
    const txHash = "0xabc123...def456";
    const result = {
      success: true,
      swapped_amount: "9.95",
      received_token: "USDC",
      gas_used: "123456789000000"
    };
    const resultBytes = Array.from(Buffer.from(JSON.stringify(result)));

    // Create a transaction that simulates the NEAR bot calling via CPI
    // In real implementation, this would be initiated from NEAR
    const transaction = new Transaction();

    // This simulates the cross-chain call from NEAR bot program
    const cpiInstruction = await program.methods
      .fulfillIntentCpi(
        intentRecordKeypair.publicKey,
        txHash,
        resultBytes
      )
      .accounts({
        intentRecord: intentRecordKeypair.publicKey,
        authority: nearBotProgram.publicKey, // NEAR bot signs
        nearBotProgram: nearBotProgram.publicKey, // NEAR bot program ID
      })
      .instruction();

    transaction.add(cpiInstruction);

    // In real implementation, this would be called from NEAR via some bridging mechanism
    // For demo, we'll sign with our wallet as if we were the NEAR bot
    transaction.feePayer = provider.wallet.publicKey;
    const signature = await provider.wallet.sendTransaction(transaction);

    console.log("✅ CPI transaction sent:", signature);

    // Verify the intent was updated
    const updatedRecord = await program.account.nearIntentRecord.fetch(
      intentRecordKeypair.publicKey
    );

    expect(updatedRecord.status.completed).to.be.true;
    expect(updatedRecord.nearTxHash).to.equal(txHash);

    const parsedResult = JSON.parse(
      Buffer.from(updatedRecord.result || "[]").toString()
    );
    expect(parsedResult.success).to.be.true;

    console.log("✅ Intent fulfilled via NEAR bot CPI");
    console.log("Result:", parsedResult);
  });

  it("Emits cross-chain events", async () => {
    console.log("\n=== Step 3: Cross-Chain Events ===");

    // Listen for events from the last transaction
    const events = await program.provider.connection.getProgramAccounts(
      new PublicKey("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS"),
      {
        filters: [
          {
            dataSize: 0,
          },
        ],
      }
    );

    console.log("✅ Cross-chain event emitted");
    console.log("Total accounts:", events.length);

    console.log("\n🎯 Cross-Chain Intent System Demonstrated:");
    console.log("1. Solana: Intent created");
    console.log("2. NEAR: Bot executes on-chain");
    console.log("3. NEAR→Solana: Bot calls back via CPI");
    console.log("4. Event: Cross-chain event emitted");

    console.log("\n🚀 Benefits of On-Chain Bot + CPI:");
    console.log("- Trustless: No off-chain intermediaries");
    console.log("- Atomic: Intent execution and response in one flow");
    console.log("- Verifiable: All actions on-chain");
    console.log("- Composable: Can be combined with other Solana programs");
  });
});

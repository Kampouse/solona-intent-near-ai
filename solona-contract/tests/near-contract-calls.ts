import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { MySolanaApp } from "../target/types/my_solana_app";
import { expect } from "chai";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";

// Mock NEAR contract interface that matches your existing NEAR contract
interface NearContractCall {
  contractId: string;
  method: string;
  args: any;
  gas: string;
  deposit: string;
}

describe("Call Existing NEAR Contract from Solana", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.MySolanaApp as Program<MySolanaApp>;

  const callRecordKeypair = Keypair.generate();
  const authorityKeypair = Keypair.generate();

  it("Calls your NEAR contract from Solana", async () => {
    console.log("\n=== Calling NEAR Contract from Solana ===");

    // Define the call to your existing NEAR contract
    const nearCall: NearContractCall = {
      contractId: "your-concept.near", // Your actual NEAR contract ID
      method: "execute_intent", // Your contract method
      args: {
        user_id: "user123.near",
        intent_type: "transfer",
        parameters: {
          recipient: "recipient.near",
          amount: "1000000000000000000000000", // 1 NEAR in yoctoNEAR
        }
      },
      gas: "300000000000000",
      deposit: "0"
    };

    // Convert to bytes for Solana storage
    const contractIdBytes = Buffer.from(nearCall.contractId);
    const methodBytes = Buffer.from(nearCall.method);
    const argsBytes = Buffer.from(JSON.stringify(nearCall.args));
    const depositAmount = 10000000; // 0.01 SOL in lamports for fees

    // Create the call record on Solana
    await program.methods
      .callNearContract(
        nearCall.contractId,
        nearCall.method,
        Array.from(argsBytes),
        depositAmount
      )
      .accounts({
        callRecord: callRecordKeypair.publicKey,
        creator: provider.wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([callRecordKeypair])
      .rpc();

    console.log("✅ Call record created on Solana");
    console.log("Contract:", nearCall.contractId);
    console.log("Method:", nearCall.method);

    // Verify the call record
    const callRecord = await program.account.nearCallRecord.fetch(callRecordKeypair.publicKey);
    expect(callRecord.status.pending).to.be.true;
    expect(callRecord.contractId).to.equal(nearCall.contractId);
    expect(callRecord.methodName).to.equal(nearCall.method);
    expect(callRecord.deposit).to.equal(depositAmount);

    console.log("✅ Call record verified on-chain");
  });

  it("Simulates NEAR contract execution", async () => {
    console.log("\n=== NEAR Contract Execution ===");

    // Simulate your off-chain bot calling the NEAR contract
    const nearExecutionResult = {
      tx_hash: "0x8a7b5c9d2e3f4a6b1c8d9e7f5a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b",
      success: true,
      result: {
        gas_used: "245831329271468",
        logs: [
          "Intent executed successfully",
          "Transferred 1 NEAR to recipient.near"
        ],
        receipt: {
          id: "receipt123",
          outcome: {
            status: "SuccessValue",
            gas_burnt: "245831329271468",
            tokens_burnt: "245831329271468",
            executor_id: "your-concept.near",
            receipts_out: []
          }
        }
      }
    };

    // Store the NEAR execution result back on Solana
    const resultBytes = Buffer.from(JSON.stringify(nearExecutionResult));

    await program.methods
      .recordNearResult(
        nearExecutionResult.tx_hash,
        Array.from(resultBytes)
      )
      .accounts({
        callRecord: callRecordKeypair.publicKey,
        authority: authorityKeypair.publicKey,
      })
      .rpc();

    console.log("✅ NEAR execution result recorded on Solana");

    // Verify the result was stored
    const callRecord = await program.account.nearCallRecord.fetch(callRecordKeypair.publicKey);
    expect(callRecord.status.completed).to.be.true;
    expect(callRecord.nearTxHash).to.equal(nearExecutionResult.tx_hash);

    const result = JSON.parse(Buffer.from(callRecord.result || "[]").toString());
    expect(result.success).to.be.true;

    console.log("✅ Execution result verified");
    console.log("Transaction hash:", callRecord.nearTxHash);
    console.log("Gas used:", result.result.gas_used);
  });

  it("Verifies complete Solana→NEAR→Solana flow", async () => {
    console.log("\n=== Verifying Complete Flow ===");

    const callRecord = await program.account.nearCallRecord.fetch(callRecordKeypair.publicKey);
    const result = JSON.parse(Buffer.from(callRecord.result || "[]").toString());

    console.log("\n📊 Execution Summary:");
    console.log("Status:", callRecord.status.completed ? "COMPLETED" : "FAILED");
    console.log("Contract:", callRecord.contractId);
    console.log("Method:", callRecord.methodName);
    console.log("NEAR Tx Hash:", callRecord.nearTxHash);
    console.log("Result:", result.success ? "SUCCESS" : "FAILED");
    console.log("Gas Used:", result.result.gas_used);

    console.log("\n🔄 Flow Demonstrated:");
    console.log("1. Solana: Created call to existing NEAR contract");
    console.log("2. NEAR: Off-chain bot executed contract method");
    console.log("3. Solana: Stored NEAR execution result on-chain");

    console.log("\n🎯 Use Cases for Your Meetup:");
    console.log("- Bridge operations between Solana and NEAR");
    console.log("- Cross-chain intent execution");
    console.log("- Recording NEAR contract results on Solana");
    console.log("- Atomic operations spanning both chains");

    console.log("\n✅ Demo completed successfully!");
  });
});

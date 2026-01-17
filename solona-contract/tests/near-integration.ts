import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { MySolanaApp } from "../target/types/my_solana_app";
import { expect } from "chai";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";

describe("Solana-NEAR Bridge Demo", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.MySolanaApp as Program<MySolanaApp>;

  const nearKeypair = Keypair.generate();

  it("Creates intent on Solana for NEAR processing", async () => {
    // Intent to swap SOL for USDC via NEAR
    const intent = {
      operation: "swap",
      from: "SOL",
      to: "USDC",
      amount: "0.1"
    };

    const intentBytes = Buffer.from(JSON.stringify(intent));

    await program.methods
      .createNearIntent(Array.from(intentBytes))
      .accounts({
        nearAccount: nearKeypair.publicKey,
        creator: provider.wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([nearKeypair])
      .rpc();

    const account = await program.account.nearAccount.fetch(nearKeypair.publicKey);
    expect(account.status.pending).to.be.true;
    console.log("✅ Intent created on Solana:", intent);
  });

  it("Simulates NEAR fulfilling the intent", async () => {
    // NEAR processes the swap and returns result
    const result = {
      txHash: "0xabc123...",
      swapped: "0.0995",
      toToken: "USDC",
      fromChain: "solana",
      toChain: "near"
    };

    const resultBytes = Buffer.from(JSON.stringify(result));

    await program.methods
      .fulfillFromNear(Array.from(resultBytes))
      .accounts({
        nearAccount: nearKeypair.publicKey,
        authority: provider.wallet.publicKey,
      })
      .rpc();

    const account = await program.account.nearAccount.fetch(nearKeypair.publicKey);
    expect(account.status.completed).to.be.true;
    console.log("✅ NEAR completed the swap:", result);
  });
});

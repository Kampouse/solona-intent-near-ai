import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { MySolanaApp } from "../target/types/my_solana_app";
import { expect } from "chai";

describe("my-solana-app", () => {
  // Configure the client to use the local cluster
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.MySolanaApp as Program<MySolanaApp>;
  const baseAccount = anchor.web3.Keypair.generate();

  it("Initializes with 0 count", async () => {
    // Initialize the account
    await program.methods
      .initialize()
      .accounts({
        baseAccount: baseAccount.publicKey,
        user: provider.wallet.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([baseAccount])
      .rpc();

    // Fetch the account and check the count
    const account = await program.account.baseAccount.fetch(baseAccount.publicKey);
    expect(account.count.toNumber()).to.equal(0);
  });

  it("Increments the count", async () => {
    await program.methods
      .increment()
      .accounts({
        baseAccount: baseAccount.publicKey,
      })
      .rpc();

    const account = await program.account.baseAccount.fetch(baseAccount.publicKey);
    expect(account.count.toNumber()).to.equal(1);
  });
});

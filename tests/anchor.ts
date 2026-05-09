import * as web3 from "@solana/web3.js";
import * as anchor from "@coral-xyz/anchor";
import * as anchor from "@coral-xyz/anchor";
import type { VotingDapp } from "../target/types/voting_dapp";

describe("voting-dapp", () => {
  // Configure the client to use the local cluster
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.VotingDapp as anchor.Program<VotingDapp>;
  
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.VotingDapp as any;
  const poll = anchor.web3.Keypair.generate();

  it("Initialize poll", async () => {
    await program.methods
      .initialize()
      .accounts({
        poll: poll.publicKey,
        user: provider.wallet.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([poll])
      .rpc();

    console.log("Poll initialized:", poll.publicKey.toBase58());
  });

  it("Vote for Python", async () => {
    await program.methods
      .votePython()
      .accounts({
        poll: poll.publicKey,
      })
      .rpc();

    const account = await program.account.poll.fetch(poll.publicKey);

    console.log("Python Votes:", account.pythonVotes.toString());
    console.log("Rust Votes:", account.rustVotes.toString());
    console.log("JavaScript Votes:", account.javascriptVotes.toString());
  });
});
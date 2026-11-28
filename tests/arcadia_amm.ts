import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { ArcadiaAmm } from "../target/types/arcadia_amm";
import { assert } from "chai";
import { 
  TOKEN_PROGRAM_ID, 
  createMint, 
  createAccount, 
  mintTo, 
  getAccount 
} from "@solana/spl-token";

describe("arcadia_amm", () => {
  // 1. Configure the local cluster
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.ArcadiaAmm as Program<ArcadiaAmm>;

  // 2. Generate Keypairs for our actors
  const operator = anchor.web3.Keypair.generate(); // Bob's PC
  const buyer = anchor.web3.Keypair.generate();    // The Enterprise AI Lab
  const masterNode = provider.wallet;              // The Rust Orchestrator

  // Variables we will populate during setup
  let usdcMint: anchor.web3.PublicKey;
  let buyerTokenAccount: anchor.web3.PublicKey;
  let workerTokenAccount: anchor.web3.PublicKey;
  let escrowVault: anchor.web3.PublicKey;
  
  // PDAs
  let nodeAccountPda: anchor.web3.PublicKey;
  let jobAccountPda: anchor.web3.PublicKey;
  const jobId = new anchor.BN(10492); // Random Job ID

  before(async () => {
    // Bypass Devnet Faucet: Transfer SOL directly from your main funded wallet
    const fundTx = new anchor.web3.Transaction().add(
      anchor.web3.SystemProgram.transfer({
        fromPubkey: masterNode.publicKey,
        toPubkey: operator.publicKey,
        lamports: 0.1 * anchor.web3.LAMPORTS_PER_SOL,
      }),
      anchor.web3.SystemProgram.transfer({
        fromPubkey: masterNode.publicKey,
        toPubkey: buyer.publicKey,
        lamports: 0.1 * anchor.web3.LAMPORTS_PER_SOL,
      })
    );
    await provider.sendAndConfirm(fundTx);

    // Create a fake USDC Token Mint
    usdcMint = await createMint(provider.connection, (masterNode as any).payer, masterNode.publicKey, null, 6);

    // Create Token Accounts for Buyer and Worker
    buyerTokenAccount = await createAccount(provider.connection, (masterNode as any).payer, usdcMint, buyer.publicKey);
    workerTokenAccount = await createAccount(provider.connection, (masterNode as any).payer, usdcMint, operator.publicKey);

    // Mint fake USDC to the Buyer
    await mintTo(provider.connection, (masterNode as any).payer, usdcMint, buyerTokenAccount, masterNode.publicKey, 1_000_000_000);

    // Derive the PDAs
    [escrowVault] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("vault")],
      program.programId
    );
    [nodeAccountPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("node"), operator.publicKey.toBuffer()],
      program.programId
    );
    [jobAccountPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("job"), jobId.toArrayLike(Buffer, "le", 8)],
      program.programId
    );
  });

  it("Registers a Worker Node!", async () => {
    const benchmarkScore = new anchor.BN(500);

    await program.methods
      .registerNode(benchmarkScore)
      .accounts({
        operator: operator.publicKey,
        nodeAccount: nodeAccountPda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([operator])
      .rpc();

    // Verify the blockchain saved the data correctly
    const nodeData = await program.account.nodeRecord.fetch(nodeAccountPda);
    assert.isTrue(nodeData.isActive);
    assert.equal(nodeData.benchmarkScore.toNumber(), 500);
  });

  // Note: We are skipping the `request_compute` and `settle_job` tests in this 
  // first pass because `request_compute` requires a `NetworkState` account 
  // to calculate surge pricing, which we haven't initialized in the test setup yet!
});
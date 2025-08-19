import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PumpFun } from "../target/types/pump_fun";
import { 
  TOKEN_PROGRAM_ID, 
  MINT_SIZE, 
  createInitializeMintInstruction,
  getAssociatedTokenAddressSync,
  createAssociatedTokenAccountInstruction,
  ASSOCIATED_TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { 
  Keypair, 
  SystemProgram, 
  SYSVAR_RENT_PUBKEY,
  PublicKey,
  LAMPORTS_PER_SOL,
} from "@solana/web3.js";
import { expect } from "chai";

describe("pump-fun", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.pumpFun as Program<PumpFun>;
  const provider = anchor.getProvider();
  
  // Test accounts
  let authority: Keypair;
  let creator: Keypair;
  let buyer: Keypair;
  let feeRecipient: Keypair;
  
  // Program accounts
  let globalState: PublicKey;
  let tokenMint: Keypair;
  let tokenLaunch: PublicKey;
  let bondingCurve: PublicKey;
  let tokenVault: PublicKey;
  let userPosition: PublicKey;
  let solVault: PublicKey;
  
  // Test constants
  const TOKEN_NAME = "TestCoin";
  const TOKEN_SYMBOL = "TEST";
  const TOKEN_URI = "https://example.com/metadata.json";
  const CREATION_FEE = 2_000_000; // 0.002 SOL
  const TRADING_FEE_BPS = 100; // 1%
  const GRADUATION_FEE_BPS = 100; // 1%

  before(async () => {
    // Generate test keypairs
    authority = Keypair.generate();
    creator = Keypair.generate();
    buyer = Keypair.generate();
    feeRecipient = Keypair.generate();
    tokenMint = Keypair.generate();
    
    // Airdrop SOL to test accounts
    await provider.connection.requestAirdrop(authority.publicKey, 10 * LAMPORTS_PER_SOL);
    await provider.connection.requestAirdrop(creator.publicKey, 10 * LAMPORTS_PER_SOL);
    await provider.connection.requestAirdrop(buyer.publicKey, 10 * LAMPORTS_PER_SOL);
    
    // Wait for airdrops to confirm
    await new Promise(resolve => setTimeout(resolve, 2000));
    
    // Derive PDA addresses
    [globalState] = PublicKey.findProgramAddressSync(
      [Buffer.from("global_state")],
      program.programId
    );
    
    [tokenLaunch] = PublicKey.findProgramAddressSync(
      [Buffer.from("token_launch"), tokenMint.publicKey.toBuffer()],
      program.programId
    );
    
    [bondingCurve] = PublicKey.findProgramAddressSync(
      [Buffer.from("bonding_curve"), tokenLaunch.toBuffer()],
      program.programId
    );
    
    [userPosition] = PublicKey.findProgramAddressSync(
      [Buffer.from("user_position"), buyer.publicKey.toBuffer(), tokenLaunch.toBuffer()],
      program.programId
    );
    
    [solVault] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), tokenLaunch.toBuffer()],
      program.programId
    );
    
    tokenVault = getAssociatedTokenAddressSync(
      tokenMint.publicKey,
      tokenLaunch,
      true
    );
  });

  it("Initialize global state", async () => {
    const tx = await program.methods
      .initializeGlobalState(
        new anchor.BN(CREATION_FEE),
        TRADING_FEE_BPS,
        GRADUATION_FEE_BPS
      )
      .accounts({
        authority: authority.publicKey,
        globalState: globalState,
        feeRecipient: feeRecipient.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([authority])
      .rpc();
    
    console.log("Global state initialized:", tx);
    
    // Verify global state
    const globalStateAccount = await program.account.globalState.fetch(globalState);
    expect(globalStateAccount.authority.toString()).to.equal(authority.publicKey.toString());
    expect(globalStateAccount.creationFee.toNumber()).to.equal(CREATION_FEE);
    expect(globalStateAccount.tradingFeeBps).to.equal(TRADING_FEE_BPS);
    expect(globalStateAccount.graduationFeeBps).to.equal(GRADUATION_FEE_BPS);
  });

  it("Create token", async () => {
    const tx = await program.methods
      .createToken(TOKEN_NAME, TOKEN_SYMBOL, TOKEN_URI)
      .accounts({
        creator: creator.publicKey,
        globalState: globalState,
        mint: tokenMint.publicKey,
        tokenLaunch: tokenLaunch,
        bondingCurve: bondingCurve,
        tokenVault: tokenVault,
        metadata: PublicKey.findProgramAddressSync(
          [
            Buffer.from("metadata"),
            new PublicKey("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s").toBuffer(), // Metadata program ID
            tokenMint.publicKey.toBuffer(),
          ],
          new PublicKey("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s")
        )[0],
        tokenProgram: TOKEN_PROGRAM_ID,
        tokenMetadataProgram: new PublicKey("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"),
        systemProgram: SystemProgram.programId,
        rent: SYSVAR_RENT_PUBKEY,
      })
      .signers([creator, tokenMint])
      .rpc();
    
    console.log("Token created:", tx);
    
    // Verify token launch account
    const tokenLaunchAccount = await program.account.tokenLaunch.fetch(tokenLaunch);
    expect(tokenLaunchAccount.creator.toString()).to.equal(creator.publicKey.toString());
    expect(tokenLaunchAccount.name).to.equal(TOKEN_NAME);
    expect(tokenLaunchAccount.symbol).to.equal(TOKEN_SYMBOL);
    expect(tokenLaunchAccount.isGraduated).to.equal(false);
    
    // Verify bonding curve account
    const bondingCurveAccount = await program.account.bondingCurve.fetch(bondingCurve);
    expect(bondingCurveAccount.tokenLaunch.toString()).to.equal(tokenLaunch.toString());
    expect(bondingCurveAccount.totalSupply.toString()).to.equal("1000000000000000"); // 1B tokens with 6 decimals
  });

  it("Buy tokens", async () => {
    const solAmount = new anchor.BN(1 * LAMPORTS_PER_SOL); // 1 SOL
    const minTokensOut = new anchor.BN(0);
    
    const buyerTokenAccount = getAssociatedTokenAddressSync(
      tokenMint.publicKey,
      buyer.publicKey
    );
    
    const tx = await program.methods
      .buyTokens(solAmount, minTokensOut)
      .accounts({
        buyer: buyer.publicKey,
        tokenLaunch: tokenLaunch,
        bondingCurve: bondingCurve,
        globalState: globalState,
        tokenVault: tokenVault,
        buyerTokenAccount: buyerTokenAccount,
        userPosition: userPosition,
        solVault: solVault,
        feeRecipient: feeRecipient.publicKey,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        rent: SYSVAR_RENT_PUBKEY,
      })
      .signers([buyer])
      .rpc();
    
    console.log("Tokens purchased:", tx);
    
    // Verify user position
    const userPositionAccount = await program.account.userPosition.fetch(userPosition);
    expect(userPositionAccount.user.toString()).to.equal(buyer.publicKey.toString());
    expect(userPositionAccount.tokensOwned.toNumber()).to.be.greaterThan(0);
    
    // Verify token launch state updated
    const tokenLaunchAccount = await program.account.tokenLaunch.fetch(tokenLaunch);
    expect(tokenLaunchAccount.currentSupply.toNumber()).to.be.greaterThan(0);
    expect(tokenLaunchAccount.realSolReserves.toNumber()).to.be.greaterThan(0);
  });

  it("Sell tokens", async () => {
    // Get current user position
    const userPositionAccount = await program.account.userPosition.fetch(userPosition);
    const tokenAmount = userPositionAccount.tokensOwned.div(new anchor.BN(2)); // Sell half
    const minSolOut = new anchor.BN(0);
    
    const buyerTokenAccount = getAssociatedTokenAddressSync(
      tokenMint.publicKey,
      buyer.publicKey
    );
    
    const tx = await program.methods
      .sellTokens(tokenAmount, minSolOut)
      .accounts({
        seller: buyer.publicKey,
        tokenLaunch: tokenLaunch,
        bondingCurve: bondingCurve,
        globalState: globalState,
        tokenVault: tokenVault,
        sellerTokenAccount: buyerTokenAccount,
        userPosition: userPosition,
        solVault: solVault,
        feeRecipient: feeRecipient.publicKey,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([buyer])
      .rpc();
    
    console.log("Tokens sold:", tx);
    
    // Verify user position updated
    const updatedUserPosition = await program.account.userPosition.fetch(userPosition);
    expect(updatedUserPosition.tokensOwned.toNumber()).to.be.lessThan(userPositionAccount.tokensOwned.toNumber());
  });
});

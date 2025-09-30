#!/usr/bin/env ts-node

/**
 * Example integration script for Meteora Permissionless Fee Routing
 * 
 * This script demonstrates how to:
 * 1. Initialize the honorary position for a vault
 * 2. Execute the daily fee distribution crank
 * 
 * Prerequisites:
 * - Anchor CLI installed
 * - Solana CLI configured with a wallet
 * - Node.js and TypeScript
 */

import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import { 
  PublicKey, 
  Keypair, 
  SystemProgram, 
  SYSVAR_RENT_PUBKEY, 
  SYSVAR_CLOCK_PUBKEY 
} from "@solana/web3.js";
import { 
  TOKEN_PROGRAM_ID, 
  ASSOCIATED_TOKEN_PROGRAM_ID, 
  createMint, 
  createAccount, 
  getOrCreateAssociatedTokenAccount 
} from "@solana/spl-token";
import { MeteoraPermissionlessFeeRouting } from "../target/types/meteora_permissionless_fee_routing";

// Configuration
const PROGRAM_ID = new PublicKey("9yyXVXKAAcepMrhGqZJVH3HzcJJtomAk8gjg9YbYHCLo");
const RPC_URL = process.env.RPC_URL || "https://api.devnet.solana.com";

class FeeRoutingClient {
  private program: Program<MeteoraPermissionlessFeeRouting>;
  private provider: anchor.AnchorProvider;

  constructor() {
    // Initialize provider
    const connection = new anchor.web3.Connection(RPC_URL, "confirmed");
    const wallet = anchor.Wallet.local();
    this.provider = new anchor.AnchorProvider(connection, wallet, {});
    anchor.setProvider(this.provider);

    // Initialize program
    this.program = new Program(
      require("../target/idl/meteora_permissionless_fee_routing.json"),
      PROGRAM_ID,
      this.provider
    );
  }

  /**
   * Derive PDAs for the given vault
   */
  getPDAs(vault: PublicKey) {
    const [policyPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("policy"), vault.toBuffer()],
      this.program.programId
    );

    const [progressPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("progress"), vault.toBuffer()],
      this.program.programId
    );

    const [treasuryPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("treasury"), vault.toBuffer()],
      this.program.programId
    );

    const [feePoOwnerPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), vault.toBuffer(), Buffer.from("investor_fee_pos_owner")],
      this.program.programId
    );

    return {
      policyPda,
      progressPda,
      treasuryPda,
      feePoOwnerPda
    };
  }

  /**
   * Initialize the honorary position for fee collection
   */
  async initializeHonoraryPosition(params: {
    vault: PublicKey;
    quoteMint: PublicKey;
    creatorQuoteAta: PublicKey;
    poolState: PublicKey;
    honoraryPosition: PublicKey;
    investorFeeShareBps: number;
    dailyCap?: number;
    minPayoutLamports: number;
    y0TotalAllocation: number;
  }) {
    const pdas = this.getPDAs(params.vault);
    
    // Get or create program quote treasury
    const programQuoteTreasury = await getOrCreateAssociatedTokenAccount(
      this.provider.connection,
      this.provider.wallet.payer,
      params.quoteMint,
      pdas.treasuryPda,
      true // allowOwnerOffCurve
    );

    const initParams = {
      vault: params.vault,
      creatorQuoteAta: params.creatorQuoteAta,
      investorFeeShareBps: new BN(params.investorFeeShareBps),
      dailyCap: params.dailyCap ? new BN(params.dailyCap) : null,
      minPayoutLamports: new BN(params.minPayoutLamports),
      y0TotalAllocation: new BN(params.y0TotalAllocation)
    };

    const tx = await this.program.methods
      .initializeHonoraryPosition(initParams)
      .accounts({
        payer: this.provider.wallet.publicKey,
        policyPda: pdas.policyPda,
        progressPda: pdas.progressPda,
        feePoOwnerPda: pdas.feePoOwnerPda,
        honoraryPosition: params.honoraryPosition,
        cpAmmProgram: PROGRAM_ID, // Mock - replace with actual cp-amm program ID
        poolState: params.poolState,
        quoteMint: params.quoteMint,
        programQuoteTreasury: programQuoteTreasury.address,
        treasuryPda: pdas.treasuryPda,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        rent: SYSVAR_RENT_PUBKEY,
      })
      .rpc();

    console.log("✅ Honorary position initialized:", tx);
    return tx;
  }

  /**
   * Execute the daily fee distribution crank
   */
  async crankDistributeFees(params: {
    vault: PublicKey;
    honoraryPosition: PublicKey;
    creatorQuoteAta: PublicKey;
    investorStreams: Array<{
      streamPubkey: PublicKey;
      investorQuoteAta: PublicKey;
    }>;
    pageStart?: number;
    pageSize?: number;
    isFinalPage?: boolean;
  }) {
    const pdas = this.getPDAs(params.vault);
    
    // Get policy to determine quote mint
    const policyAccount = await this.program.account.policyState.fetch(pdas.policyPda);
    
    // Get program quote treasury
    const programQuoteTreasury = await getOrCreateAssociatedTokenAccount(
      this.provider.connection,
      this.provider.wallet.payer,
      policyAccount.quoteMint,
      pdas.treasuryPda,
      true
    );

    const pageParams = {
      pageStart: new BN(params.pageStart || 0),
      pageSize: new BN(params.pageSize || params.investorStreams.length),
      isFinalPage: params.isFinalPage ?? true,
      investorStreams: params.investorStreams
    };

    const tx = await this.program.methods
      .crankDistributeFees(pageParams)
      .accounts({
        cranker: this.provider.wallet.publicKey,
        feePoOwnerPda: pdas.feePoOwnerPda,
        honoraryPosition: params.honoraryPosition,
        programQuoteTreasury: programQuoteTreasury.address,
        treasuryPda: pdas.treasuryPda,
        creatorQuoteAta: params.creatorQuoteAta,
        streamflowProgram: PROGRAM_ID, // Mock - replace with actual Streamflow program ID
        policyPda: pdas.policyPda,
        progressPda: pdas.progressPda,
        tokenProgram: TOKEN_PROGRAM_ID,
        clock: SYSVAR_CLOCK_PUBKEY,
      })
      .rpc();

    console.log("✅ Fee distribution cranked:", tx);
    return tx;
  }

  /**
   * Get policy state for a vault
   */
  async getPolicyState(vault: PublicKey) {
    const pdas = this.getPDAs(vault);
    return await this.program.account.policyState.fetch(pdas.policyPda);
  }

  /**
   * Get progress state for a vault
   */
  async getProgressState(vault: PublicKey) {
    const pdas = this.getPDAs(vault);
    return await this.program.account.progressState.fetch(pdas.progressPda);
  }
}

// Example usage
async function main() {
  try {
    const client = new FeeRoutingClient();
    
    // Example vault and configuration
    const vault = Keypair.generate().publicKey;
    const quoteMint = new PublicKey("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v"); // USDC
    const creatorQuoteAta = Keypair.generate().publicKey; // Would be actual creator's ATA
    const poolState = Keypair.generate().publicKey; // Would be actual DAMM v2 pool
    const honoraryPosition = Keypair.generate().publicKey;
    
    console.log("🚀 Initializing honorary position...");
    
    await client.initializeHonoraryPosition({
      vault,
      quoteMint,
      creatorQuoteAta,
      poolState,
      honoraryPosition,
      investorFeeShareBps: 5000, // 50%
      dailyCap: 1000000, // 1M tokens
      minPayoutLamports: 1000,
      y0TotalAllocation: 10000000 // 10M tokens
    });

    console.log("🎯 Policy state:", await client.getPolicyState(vault));
    console.log("📊 Progress state:", await client.getProgressState(vault));

    // Example investor data (would come from Streamflow)
    const investorStreams = [
      {
        streamPubkey: Keypair.generate().publicKey,
        investorQuoteAta: Keypair.generate().publicKey
      },
      {
        streamPubkey: Keypair.generate().publicKey,
        investorQuoteAta: Keypair.generate().publicKey
      }
    ];

    console.log("💰 Cranking fee distribution...");
    
    // Note: This would fail in practice due to 24h gate, 
    // but shows the interface
    try {
      await client.crankDistributeFees({
        vault,
        honoraryPosition,
        creatorQuoteAta,
        investorStreams
      });
    } catch (error) {
      console.log("⏰ Expected error (24h gate):", error.message);
    }

  } catch (error) {
    console.error("❌ Error:", error);
  }
}

// Run the example if called directly
if (require.main === module) {
  main().catch(console.error);
}

export { FeeRoutingClient };
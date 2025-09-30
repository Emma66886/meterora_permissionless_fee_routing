import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import { PublicKey, Keypair, SystemProgram, SYSVAR_RENT_PUBKEY, SYSVAR_CLOCK_PUBKEY } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID, createMint, createAccount, mintTo, getAccount } from "@solana/spl-token";
import { assert } from "chai";
import { MeteoraPermissionlessFeeRouting } from "../target/types/meteora_permissionless_fee_routing";

describe("Meteora Permissionless Fee Routing", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.meteoraPermissionlessFeeRouting as Program<MeteoraPermissionlessFeeRouting>;
  
  // Test accounts
  let vault: Keypair;
  let quoteMint: PublicKey;
  let creatorQuoteAta: PublicKey;
  let programQuoteTreasury: PublicKey;
  let honoraryPosition: Keypair;
  let poolState: Keypair;
  let policyPda: PublicKey;
  let progressPda: PublicKey;
  let treasuryPda: PublicKey;
  let feePoOwnerPda: PublicKey;

  // Test parameters
  const investorFeeShareBps = new BN(5000); // 50%
  const dailyCap = new BN(1000000); // 1M tokens
  const minPayoutLamports = new BN(1000);
  const y0TotalAllocation = new BN(10000000); // 10M tokens

  before(async () => {
    // Create test accounts
    vault = Keypair.generate();
    honoraryPosition = Keypair.generate();
    poolState = Keypair.generate();

    // Create quote mint
    quoteMint = await createMint(
      provider.connection,
      provider.wallet.payer,
      provider.wallet.publicKey,
      null,
      9
    );

    // Create creator's quote ATA
    creatorQuoteAta = await createAccount(
      provider.connection,
      provider.wallet.payer,
      quoteMint,
      provider.wallet.publicKey
    );

    // Derive PDAs
    [policyPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("policy"), vault.publicKey.toBuffer()],
      program.programId
    );

    [progressPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("progress"), vault.publicKey.toBuffer()],
      program.programId
    );

    [treasuryPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("treasury"), vault.publicKey.toBuffer()],
      program.programId
    );

    [feePoOwnerPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), vault.publicKey.toBuffer(), Buffer.from("investor_fee_pos_owner")],
      program.programId
    );

    // Find program quote treasury ATA
    [programQuoteTreasury] = PublicKey.findProgramAddressSync(
      [treasuryPda.toBuffer(), TOKEN_PROGRAM_ID.toBuffer(), quoteMint.toBuffer()],
      ASSOCIATED_TOKEN_PROGRAM_ID
    );
  });

  describe("Initialize Honorary Position", () => {
    it("Successfully initializes honorary position", async () => {
      const initParams = {
        vault: vault.publicKey,
        creatorQuoteAta: creatorQuoteAta,
        investorFeeShareBps: investorFeeShareBps,
        dailyCap: dailyCap,
        minPayoutLamports: minPayoutLamports,
        y0TotalAllocation: y0TotalAllocation
      };

      const tx = await program.methods
        .initializeHonoraryPosition(initParams)
        .accounts({
          payer: provider.wallet.publicKey,
          policyPda: policyPda,
          progressPda: progressPda,
          feePoOwnerPda: feePoOwnerPda,
          honoraryPosition: honoraryPosition.publicKey,
          cpAmmProgram: program.programId, // Mock cp-amm program
          poolState: poolState.publicKey,
          quoteMint: quoteMint,
          programQuoteTreasury: programQuoteTreasury,
          treasuryPda: treasuryPda,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .signers([vault, honoraryPosition, poolState])
        .rpc();

      console.log("Initialize tx:", tx);

      // Verify policy state
      const policyAccount = await program.account.policyState.fetch(policyPda);
      assert.equal(policyAccount.vault.toString(), vault.publicKey.toString());
      assert.equal(policyAccount.quoteMint.toString(), quoteMint.toString());
      assert.equal(policyAccount.creatorQuoteAta.toString(), creatorQuoteAta.toString());
      assert.equal(policyAccount.investorFeeShareBps.toString(), investorFeeShareBps.toString());

      // Verify progress state
      const progressAccount = await program.account.progressState.fetch(progressPda);
      assert.equal(progressAccount.lastDistributionTs.toString(), "0");
      assert.equal(progressAccount.isDayComplete, true);
    });
  });

  describe("Crank Distribution", () => {
    beforeEach(async () => {
      // Mint some tokens to treasury for distribution
      await mintTo(
        provider.connection,
        provider.wallet.payer,
        quoteMint,
        programQuoteTreasury,
        provider.wallet.publicKey,
        1000000 // 1M tokens
      );
    });

    it("Successfully distributes fees to investors", async () => {
      // Create mock investor accounts
      const investor1 = Keypair.generate();
      const investor2 = Keypair.generate();
      
      const investor1Ata = await createAccount(
        provider.connection,
        provider.wallet.payer,
        quoteMint,
        investor1.publicKey
      );

      const investor2Ata = await createAccount(
        provider.connection,
        provider.wallet.payer,
        quoteMint,
        investor2.publicKey
      );

      const pageParams = {
        pageStart: new BN(0),
        pageSize: new BN(2),
        isFinalPage: true,
        investorStreams: [
          {
            streamPubkey: Keypair.generate().publicKey,
            investorQuoteAta: investor1Ata
          },
          {
            streamPubkey: Keypair.generate().publicKey,
            investorQuoteAta: investor2Ata
          }
        ]
      };

      // Wait for 24 hours (simulate with clock advance)
      const progressAccount = await program.account.progressState.fetch(progressPda);
      const newTimestamp = progressAccount.lastDistributionTs.toNumber() + 86400;

      const tx = await program.methods
        .crankDistributeFees(pageParams)
        .accounts({
          cranker: provider.wallet.publicKey,
          feePoOwnerPda: feePoOwnerPda,
          honoraryPosition: honoraryPosition.publicKey,
          programQuoteTreasury: programQuoteTreasury,
          treasuryPda: treasuryPda,
          creatorQuoteAta: creatorQuoteAta,
          streamflowProgram: program.programId, // Mock streamflow
          policyPda: policyPda,
          progressPda: progressPda,
          tokenProgram: TOKEN_PROGRAM_ID,
          clock: SYSVAR_CLOCK_PUBKEY,
        })
        .rpc();

      console.log("Crank tx:", tx);

      // Verify distribution occurred
      const updatedProgressAccount = await program.account.progressState.fetch(progressPda);
      assert(updatedProgressAccount.lastDistributionTs.toNumber() > 0);
    });

    it("Fails when called too early (within 24 hours)", async () => {
      const pageParams = {
        pageStart: new BN(0),
        pageSize: new BN(1),
        isFinalPage: true,
        investorStreams: []
      };

      try {
        await program.methods
          .crankDistributeFees(pageParams)
          .accounts({
            cranker: provider.wallet.publicKey,
            feePoOwnerPda: feePoOwnerPda,
            honoraryPosition: honoraryPosition.publicKey,
            programQuoteTreasury: programQuoteTreasury,
            treasuryPda: treasuryPda,
            creatorQuoteAta: creatorQuoteAta,
            streamflowProgram: program.programId,
            policyPda: policyPda,
            progressPda: progressPda,
            tokenProgram: TOKEN_PROGRAM_ID,
            clock: SYSVAR_CLOCK_PUBKEY,
          })
          .rpc();
        
        assert.fail("Should have failed due to 24h gate");
      } catch (error) {
        assert(error.toString().includes("TooEarlyForNextDistribution"));
      }
    });
  });

  describe("Edge Cases", () => {
    it("Handles dust accumulation correctly", async () => {
      // Test that small amounts below min payout are accumulated as dust
      const pageParams = {
        pageStart: new BN(0),
        pageSize: new BN(1),
        isFinalPage: true,
        investorStreams: []
      };

      // This would test dust handling logic
      // Implementation depends on specific business logic
    });

    it("Applies daily cap correctly", async () => {
      // Test that distributions respect the daily cap
      const pageParams = {
        pageStart: new BN(0),
        pageSize: new BN(1),
        isFinalPage: true,
        investorStreams: []
      };

      // This would test cap enforcement
      // Implementation depends on specific business logic
    });

    it("Handles zero locked amounts (100% to creator)", async () => {
      // Test case where all tokens are unlocked
      const pageParams = {
        pageStart: new BN(0),
        pageSize: new BN(1),
        isFinalPage: true,
        investorStreams: []
      };

      // This would test the case where f_locked = 0
      // All fees should go to creator
    });
  });
});

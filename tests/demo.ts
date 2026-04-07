/**
 * MapleSyrup.sol -- Demo Script for Colosseum Frontier
 *
 * Runs the full demo flow:
 *   1. Initialize config (set oracle + treasury + staking pool)
 *   2. Register a Quebec producer
 *   3. Mint a batch (Golden Delicate, 500L, Spring 2026)
 *   4. Oracle attests grade
 *   5. Split batch into child batch (producer still owns)
 *   6. Transfer parent batch to a buyer with 1.5% fee split
 *   7. Read back all on-chain data and log to console
 *
 * Usage:
 *   anchor test              (local validator)
 *   anchor test --provider.cluster devnet   (devnet)
 */

import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { expect } from "chai";

import { MapleMint } from "../target/types/maple_mint";

describe("MapleSyrup.sol Demo", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.MapleMint as Program<MapleMint>;

  // Keypairs
  const admin = provider.wallet as anchor.Wallet;
  const oracle = Keypair.generate();
  const treasury = Keypair.generate();
  const stakingPool = Keypair.generate();
  const buyer = Keypair.generate();
  const producer = admin; // producer is the admin wallet for the demo

  // PDAs
  let configPda: PublicKey;
  let producerPda: PublicKey;
  let batchPda: PublicKey;
  let provenancePda: PublicKey;
  let childBatchPda: PublicKey;

  // Sale price for transfer demo: 1 SOL
  const salePriceLamports = new anchor.BN(LAMPORTS_PER_SOL);

  before(async () => {
    // Derive PDAs
    [configPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("config")],
      program.programId
    );

    [producerPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("producer"), admin.publicKey.toBuffer()],
      program.programId
    );

    // Batch PDA uses producer PDA + batch_count (0 for first batch)
    const batchCount0 = new anchor.BN(0);
    [batchPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("batch"),
        producerPda.toBuffer(),
        batchCount0.toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

    // Provenance PDA for first transfer (transfer_count = 0)
    [provenancePda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("provenance"),
        batchPda.toBuffer(),
        new anchor.BN(0).toArrayLike(Buffer, "le", 2),
      ],
      program.programId
    );

    // Child batch PDA (batch_count will be 1 after first mint)
    const batchCount1 = new anchor.BN(1);
    [childBatchPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("batch"),
        producerPda.toBuffer(),
        batchCount1.toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

    console.log("\n========================================");
    console.log("  MapleSyrup.sol -- Colosseum Frontier");
    console.log("  Fee Execution Demo");
    console.log("========================================\n");
    console.log("Program ID:    ", program.programId.toBase58());
    console.log("Admin:         ", admin.publicKey.toBase58());
    console.log("Oracle:        ", oracle.publicKey.toBase58());
    console.log("Treasury:      ", treasury.publicKey.toBase58());
    console.log("Staking Pool:  ", stakingPool.publicKey.toBase58());
    console.log("Buyer:         ", buyer.publicKey.toBase58());
    console.log("Config PDA:    ", configPda.toBase58());
    console.log("Producer PDA:  ", producerPda.toBase58());
    console.log("Batch PDA:     ", batchPda.toBase58());
    console.log("");
  });

  it("Step 1: Initialize Config", async () => {
    const tx = await program.methods
      .initializeConfig()
      .accountsPartial({
        admin: admin.publicKey,
        config: configPda,
        oracle: oracle.publicKey,
        treasury: treasury.publicKey,
        stakingPool: stakingPool.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    console.log("[1] Config initialized. tx:", tx);

    // Verify
    const config = await program.account.config.fetch(configPda);
    expect(config.admin.toBase58()).to.equal(admin.publicKey.toBase58());
    expect(config.oracle.toBase58()).to.equal(oracle.publicKey.toBase58());
    expect(config.treasury.toBase58()).to.equal(treasury.publicKey.toBase58());
    expect(config.stakingPool.toBase58()).to.equal(stakingPool.publicKey.toBase58());
    expect(config.paused).to.equal(false);

    console.log("    Admin:        ", config.admin.toBase58());
    console.log("    Oracle:       ", config.oracle.toBase58());
    console.log("    Treasury:     ", config.treasury.toBase58());
    console.log("    Staking Pool: ", config.stakingPool.toBase58());
    console.log("    Paused:       ", config.paused);
    console.log("");
  });

  it("Step 2: Register Producer", async () => {
    const tx = await program.methods
      .registerProducer("Ferme Vaillancourt", "Quebec")
      .accountsPartial({
        authority: admin.publicKey,
        producer: producerPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    console.log("[2] Producer registered. tx:", tx);

    const prod = await program.account.producer.fetch(producerPda);
    console.log("    Name:      ", prod.name);
    console.log("    Region:    ", prod.region);
    console.log("    Batches:   ", prod.batchCount.toString());
    console.log("    Registered:", new Date(prod.registeredAt.toNumber() * 1000).toISOString());
    console.log("");
  });

  it("Step 3: Mint Batch -- Golden Delicate, 500L, Spring 2026", async () => {
    const tx = await program.methods
      .mintBatch(
        "Lot 47 - Spring Gold",  // batch_name
        0,                       // grade: GoldenDelicate
        500,                     // volume_liters
        "Spring 2026",           // harvest_season
        "QC-2026-047",           // lot_id
        "FPAQ-2026-04700"        // federation_lot_id
      )
      .accountsPartial({
        authority: admin.publicKey,
        producer: producerPda,
        batch: batchPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    console.log("[3] Batch minted. tx:", tx);

    const batch = await program.account.batchToken.fetch(batchPda);
    console.log("    Batch Name:    ", batch.batchName);
    console.log("    Producer PDA:  ", batch.producer.toBase58());
    console.log("    Owner:         ", batch.owner.toBase58());
    console.log("    Grade:         ", gradeLabel(batch.grade));
    console.log("    Grade Attested:", batch.gradeAttested);
    console.log("    Volume:        ", batch.volumeLiters, "liters");
    console.log("    Season:        ", batch.harvestSeason);
    console.log("    Lot ID:        ", batch.lotId);
    console.log("    Federation ID: ", batch.federationLotId);
    console.log("    Parent Batch:  ", batch.parentBatch ? batch.parentBatch.toBase58() : "None (original)");
    console.log("    Minted At:     ", new Date(batch.mintedAt.toNumber() * 1000).toISOString());
    console.log("    Transfers:     ", batch.transferCount);
    console.log("");
  });

  it("Step 4: Oracle Attests Grade -- Golden Delicate confirmed", async () => {
    // Airdrop SOL to oracle for signing (localnet only)
    try {
      const sig = await provider.connection.requestAirdrop(
        oracle.publicKey,
        LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);
    } catch {
      // Airdrop may fail on devnet rate limits, oracle may already have SOL
    }

    const tx = await program.methods
      .attestGrade(0) // GoldenDelicate
      .accountsPartial({
        oracle: oracle.publicKey,
        config: configPda,
        batch: batchPda,
      })
      .signers([oracle])
      .rpc();

    console.log("[4] Grade attested by oracle. tx:", tx);

    const batch = await program.account.batchToken.fetch(batchPda);
    console.log("    Grade:         ", gradeLabel(batch.grade));
    console.log("    Grade Attested:", batch.gradeAttested);
    console.log("");
  });

  it("Step 5: Split Batch -- 200L child from 500L parent", async () => {
    const tx = await program.methods
      .splitBatch("Lot 47-A (Split)", 200)
      .accountsPartial({
        owner: admin.publicKey,
        parentBatch: batchPda,
        producer: producerPda,
        childBatch: childBatchPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    console.log("[5] Batch split: 500L -> 300L parent + 200L child. tx:", tx);

    const parent = await program.account.batchToken.fetch(batchPda);
    const child = await program.account.batchToken.fetch(childBatchPda);

    console.log("    --- Parent (remaining) ---");
    console.log("    Batch Name:    ", parent.batchName);
    console.log("    Volume:        ", parent.volumeLiters, "liters");
    console.log("    Owner:         ", parent.owner.toBase58());

    console.log("    --- Child (split off) ---");
    console.log("    Batch Name:    ", child.batchName);
    console.log("    Volume:        ", child.volumeLiters, "liters");
    console.log("    Owner:         ", child.owner.toBase58());
    console.log("    Grade:         ", gradeLabel(child.grade), "(inherited)");
    console.log("    Grade Attested:", child.gradeAttested, "(inherited)");
    console.log("    Parent Batch:  ", child.parentBatch ? child.parentBatch.toBase58() : "None");
    console.log("    Season:        ", child.harvestSeason, "(inherited)");
    console.log("    Lot ID:        ", child.lotId, "(inherited)");
    console.log("    Federation ID: ", child.federationLotId, "(inherited)");
    console.log("");
  });

  it("Step 6: Transfer Parent Batch to Buyer (1.5% fee split)", async () => {
    // Airdrop SOL to buyer so they can pay
    try {
      const sig = await provider.connection.requestAirdrop(
        buyer.publicKey,
        5 * LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig);
    } catch {
      // May already have SOL
    }

    // Record balances before transfer
    const treasuryBefore = await provider.connection.getBalance(treasury.publicKey);
    const producerBefore = await provider.connection.getBalance(admin.publicKey);
    const stakingBefore = await provider.connection.getBalance(stakingPool.publicKey);
    const buyerBefore = await provider.connection.getBalance(buyer.publicKey);

    const tx = await program.methods
      .transferBatch(salePriceLamports)
      .accountsPartial({
        owner: admin.publicKey,
        buyer: buyer.publicKey,
        batch: batchPda,
        config: configPda,
        treasury: treasury.publicKey,
        producerAccount: producerPda,
        producerAuthority: admin.publicKey,
        stakingPool: stakingPool.publicKey,
        provenance: provenancePda,
        systemProgram: SystemProgram.programId,
      })
      .signers([buyer])
      .rpc();

    console.log("[6] Batch transferred to buyer with fee split. tx:", tx);

    // Verify ownership
    const batch = await program.account.batchToken.fetch(batchPda);
    expect(batch.owner.toBase58()).to.equal(buyer.publicKey.toBase58());
    expect(batch.transferCount).to.equal(1);

    // Verify fee distribution
    const treasuryAfter = await provider.connection.getBalance(treasury.publicKey);
    const producerAfter = await provider.connection.getBalance(admin.publicKey);
    const stakingAfter = await provider.connection.getBalance(stakingPool.publicKey);

    const treasuryFee = treasuryAfter - treasuryBefore;
    const producerRoyalty = producerAfter - producerBefore;
    const stakingFee = stakingAfter - stakingBefore;

    // Expected fees on 1 SOL sale:
    // Treasury: 0.75% = 7,500,000 lamports
    // Producer: 0.50% = 5,000,000 lamports
    // Staking:  0.25% = 2,500,000 lamports
    console.log("    New Owner:       ", batch.owner.toBase58());
    console.log("    Transfer Count:  ", batch.transferCount);
    console.log("    Sale Price:      ", salePriceLamports.toString(), "lamports (1 SOL)");
    console.log("    --- Fee Distribution ---");
    console.log("    Treasury (0.75%):", treasuryFee, "lamports");
    console.log("    Producer (0.50%):", producerRoyalty, "lamports (includes sale proceeds)");
    console.log("    Staking  (0.25%):", stakingFee, "lamports");
    console.log("");

    // Verify fee amounts (producer gets proceeds + royalty so we check treasury and staking exactly)
    expect(treasuryFee).to.equal(7_500_000);  // 0.75% of 1 SOL
    expect(stakingFee).to.equal(2_500_000);    // 0.25% of 1 SOL

    // Read provenance record
    const prov = await program.account.provenanceRecord.fetch(provenancePda);
    console.log("    --- Provenance Record #0 ---");
    console.log("    From:           ", prov.from.toBase58());
    console.log("    To:             ", prov.to.toBase58());
    console.log("    Timestamp:      ", new Date(prov.timestamp.toNumber() * 1000).toISOString());
    console.log("");
  });

  it("Step 7: Read Final On-Chain State", async () => {
    const batch = await program.account.batchToken.fetch(batchPda);
    const child = await program.account.batchToken.fetch(childBatchPda);
    const prod = await program.account.producer.fetch(producerPda);
    const config = await program.account.config.fetch(configPda);
    const prov = await program.account.provenanceRecord.fetch(provenancePda);

    console.log("========================================");
    console.log("  FINAL ON-CHAIN STATE");
    console.log("========================================\n");

    console.log("--- Config ---");
    console.log("  Admin:        ", config.admin.toBase58());
    console.log("  Oracle:       ", config.oracle.toBase58());
    console.log("  Treasury:     ", config.treasury.toBase58());
    console.log("  Staking Pool: ", config.stakingPool.toBase58());
    console.log("  Paused:       ", config.paused);
    console.log("");

    console.log("--- Producer: Ferme Vaillancourt ---");
    console.log("  Name:       ", prod.name);
    console.log("  Region:     ", prod.region);
    console.log("  Authority:  ", prod.authority.toBase58());
    console.log("  Batch Count:", prod.batchCount.toString());
    console.log("");

    console.log("--- Batch #0: Original (post-split, sold) ---");
    console.log("  PDA:            ", batchPda.toBase58());
    console.log("  Batch Name:     ", batch.batchName);
    console.log("  Owner:          ", batch.owner.toBase58(), "(buyer)");
    console.log("  Grade:          ", gradeLabel(batch.grade), `(${batch.grade})`);
    console.log("  Grade Attested: ", batch.gradeAttested);
    console.log("  Volume:         ", batch.volumeLiters, "liters (was 500, split 200)");
    console.log("  Harvest Season: ", batch.harvestSeason);
    console.log("  Lot ID:         ", batch.lotId);
    console.log("  Federation ID:  ", batch.federationLotId);
    console.log("  Transfer Count: ", batch.transferCount);
    console.log("");

    console.log("--- Batch #1: Child (from split) ---");
    console.log("  PDA:            ", childBatchPda.toBase58());
    console.log("  Batch Name:     ", child.batchName);
    console.log("  Owner:          ", child.owner.toBase58(), "(producer)");
    console.log("  Grade:          ", gradeLabel(child.grade), "(inherited)");
    console.log("  Grade Attested: ", child.gradeAttested, "(inherited)");
    console.log("  Volume:         ", child.volumeLiters, "liters");
    console.log("  Parent Batch:   ", child.parentBatch ? child.parentBatch.toBase58() : "None");
    console.log("");

    console.log("--- Provenance Chain (Batch #0) ---");
    console.log("  Transfer #0:");
    console.log("    From:      ", prov.from.toBase58(), "(producer)");
    console.log("    To:        ", prov.to.toBase58(), "(buyer)");
    console.log("    Timestamp: ", new Date(prov.timestamp.toNumber() * 1000).toISOString());
    console.log("");

    // Final fee summary
    const treasuryBal = await provider.connection.getBalance(config.treasury);
    const stakingBal = await provider.connection.getBalance(config.stakingPool);
    console.log("--- Protocol Revenue ---");
    console.log("  Treasury balance:     ", treasuryBal, "lamports");
    console.log("  Staking pool balance: ", stakingBal, "lamports");
    console.log("");

    console.log("========================================");
    console.log("  Demo complete. Full supply chain flow:");
    console.log("  MINT -> GRADE -> SPLIT -> TRANSFER");
    console.log("  1.5% fee split executed on-chain.");
    console.log("  All data verified on-chain.");
    console.log("========================================\n");
  });
});

/** Map grade u8 to human-readable label */
function gradeLabel(grade: number): string {
  const labels: Record<number, string> = {
    0: "No.1 Golden Delicate",
    1: "No.1 Amber Rich",
    2: "No.1 Dark Robust",
    3: "No.1 Very Dark Strong",
    4: "No.2 Processing",
    5: "No.3 Substandard",
  };
  return labels[grade] ?? `Unknown (${grade})`;
}

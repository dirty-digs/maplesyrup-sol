# MapleSyrup.sol -- Technical Architecture

## Stack
- **Runtime:** Solana (400ms finality, <$0.01 per tx)
- **Framework:** Anchor (Rust)
- **Token Standard:** PDA-based certificates (Token-2022 integration planned for Phase 2)
- **No external dependencies** -- pure Anchor PDA program

## Program: `maple_mint`

### Accounts

| Account | PDA Seeds | Size | Rent |
|---------|-----------|------|------|
| **Config** | `["config"]` | 106 B | ~0.001 SOL |
| **Producer** | `["producer", wallet]` | 161 B | ~0.002 SOL |
| **BatchToken** | `["batch", producer_pda, batch_index]` | 280 B | ~0.003 SOL |
| **ProvenanceRecord** | `["provenance", batch_pda, transfer_index]` | 115 B | ~0.001 SOL |

### Instructions

```
1. register_producer(name, region)
   Producer wallet -> Producer PDA
   One-time onboarding. ~0.002 SOL rent.

2. mint_batch(batch_name, grade, volume, season, lot_id, fed_lot_id)
   Producer -> BatchToken PDA (unattested)
   Grade enum: Golden(0) | Amber(1) | Dark(2) | VeryDark(3) | Processing(4) | Substandard(5)
   Maps 1:1 to CFIA Canadian grading system.

3. attest_grade(grade)
   Oracle signer -> BatchToken.grade_attested = true
   Oracle authority stored in Config PDA. Extensible to multi-lab model.

4. transfer_batch()
   Owner -> new_owner. Creates immutable ProvenanceRecord PDA.
   Full custody chain queryable by batch + index.

5. split_batch(child_name, child_volume)
   Parent volume reduced, child BatchToken created.
   Child inherits: grade, attestation, season, lot_id, fed_lot_id.
   Child stores parent_batch reference for lineage.
   Emits BatchSplit event (parent, child, volumes, timestamp).
```

### Data Flow

```
Producer registers
       |
       v
  mint_batch() -> BatchToken (unattested)
       |
       v
  attest_grade() -> BatchToken.grade_attested = true
       |
       v
  split_batch() -> Parent (reduced volume) + Child (inherits metadata)
       |
       v
  transfer_batch() -> New owner + ProvenanceRecord (immutable log)
```

### Fee Model (scaffolded -- not yet live)
- **Treasury wallet** stored in Config PDA -- infrastructure is in place
- **Target rates (Phase 2):** 1.5% total (0.75% treasury, 0.50% producer royalty, 0.25% staking pool)
- **Implementation plan:** Token-2022 TransferFeeConfig extension on mint tokens
- **Status:** Fee collection logic is not in the current MVP instructions. No fees are charged on mint, transfer, or split operations today.

### Security Model
- PDAs prevent account spoofing -- all accounts are deterministically derived
- Oracle authority is stored in Config, only admin can update
- Grade attestation is one-way (cannot un-attest)
- Provenance records are init-only (immutable after creation)
- Batch splits enforce volume > 0 on both parent remainder and child

### Future Extensions (not in MVP)
- Token-2022 mint per batch with metadata extension (NFT representation)
- Fee collection on mint/transfer via TransferFeeConfig
- GraderRegistry program for multi-lab whitelisting
- Marketplace with escrow settlement
- Transfer hook for buyer verification (compliance)
- SYRUP governance token integration

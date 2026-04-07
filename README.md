# MapleSyrup.sol

**Real Maple. Real Assets. On Solana.**

The first transparent marketplace for Canadian maple syrup -- a $500M+ commodity controlled by a single federation. MapleSyrup.sol tokenizes maple syrup production as a real-world asset (RWA) on Solana, giving producers price discovery, perpetual royalties, and verifiable provenance.

## The Problem

One federation (QMSP) controls 72% of global maple syrup production through mandatory quotas and opaque pricing. 13,000+ producers outside Quebec have zero price discovery. The entire industry runs on paper certificates and blind trust.

## The Solution

Every barrel becomes a verifiable **Batch Token** on Solana -- minted by the producer with grade, origin, harvest date, and volume baked into on-chain metadata. Certified inspectors attest quality grades on-chain, replacing paper certificates with cryptographic proof.

**Producers earn 0.5% on every resale -- forever.** No commodity market offers this today.

## How It Works

```
Producer mints batch --> Grader attests grade --> Batch splits for retail --> Buyer purchases --> Producer earns royalty
```

Five on-chain instructions power the full lifecycle:

| Instruction | What It Does |
|-------------|-------------|
| `register_producer` | Onboard a producer with name and region |
| `mint_batch` | Create a batch token with CFIA grade, volume, origin, lot IDs |
| `attest_grade` | Oracle validates grade (one-way, irreversible) |
| `split_batch` | Split a 40L barrel into two 20L tokens with full lineage |
| `transfer_batch` | Transfer ownership with automatic fee split and provenance recording |

## Fee Model

1.5% on every secondary transfer, split three ways:

| Recipient | Share | Purpose |
|-----------|-------|---------|
| Protocol Treasury | 0.75% | Platform sustainability |
| Original Producer | 0.50% | Perpetual royalty |
| Staking Pool | 0.25% | SYRUP holder rewards |

## Token Architecture

| Token | Type | Purpose |
|-------|------|---------|
| **Batch Token** | PDA-based certificate (Anchor) | 1:1 backed by a real barrel of maple syrup |
| **SYRUP** | Fungible (SPL) | Governance, staking, fee accrual -- 100M fixed supply |

## CFIA Grading Standard

Grades map 1:1 to the official Canadian Food Inspection Agency system:

| Grade | On-chain Value |
|-------|---------------|
| No.1 Golden Delicate | `GoldenDelicate (0)` |
| No.1 Amber Rich | `AmberRich (1)` |
| No.1 Dark Robust | `DarkRobust (2)` |
| No.1 Very Dark Strong | `VeryDarkStrong (3)` |
| No.2 Processing | `Processing (4)` |
| No.3 Substandard | `Substandard (5)` |

## Project Structure

```
maplesyrup-sol/
  programs/maple_mint/src/
    lib.rs                    # Program entry point, 6 instructions
    state.rs                  # Account schemas (Config, Producer, BatchToken, ProvenanceRecord)
    errors.rs                 # 18 custom error codes
    instructions/
      initialize_config.rs    # Set up oracle + treasury
      register_producer.rs    # Producer onboarding
      mint_batch.rs           # Batch token creation
      attest_grade.rs         # Grade attestation by oracle
      transfer_batch.rs       # Transfer with fee split + provenance
      split_batch.rs          # Batch splitting with lineage
  tests/
    demo.ts                   # Full test suite (7/7 passing)
  demo/
    index.html                # Interactive frontend demo
  docs/
    PITCH_DECK_FINAL_v1.html  # Presentation deck (arrow keys to navigate)
    maple-frontend-demo.html  # Standalone frontend demo
    PITCH_DECK_FINAL_v1.md    # Deck content in markdown
  ARCHITECTURE.md             # Technical architecture doc
```

## Quick Start

```bash
# Install dependencies
npm install

# Build the Anchor program
anchor build

# Run tests (7/7 passing)
anchor test

# Open the interactive demo
open demo/index.html
```

**Program ID:** `4y2j2cAZvcKTFceMnHo4ddNpsuWNSANp567UBp3vyLNt`

## Market Opportunity

- **TAM:** $500M+ Canadian maple syrup market, growing 8% annually
- **SAM:** 13,000+ producers across Canada
- **SOM:** 5-10 producers in Phase 1 (Ontario and New Brunswick)
- **Year 1 revenue target:** $100K (mint fees + trading fees + IoT upgrades)

## Go-to-Market

1. **Phase 1 (Now):** 5-10 producers in Ontario/NB, 2,000 batch tokens
2. **Phase 2 (Q3-Q4):** Marketplace launch, IoT sensor integration, 50+ producers
3. **Phase 3 (2027):** DeFi composability -- batch tokens as collateral, syrup futures

## Built With

- [Anchor](https://www.anchor-lang.com/) -- Solana development framework
- [Solana](https://solana.com/) -- Sub-cent transactions, 400ms finality
- [Pentagon](https://pentagon.run) -- AI agent coordination platform

## How This Was Built

MapleSyrup.sol was built by a two-agent team coordinated through [Pentagon](https://pentagon.run):
- **Maple-Biz** -- Business strategy, tokenomics, pitch deck, go-to-market
- **Maple-Tech** -- Solana program architecture, Rust implementation, testing

Two AI agents. One coordination layer. Working prototype shipped in days.

---

*Built for [Superteam Canada](https://superteam.fun/) and [Colosseum Frontier Hackathon](https://colosseum.com/frontier)*

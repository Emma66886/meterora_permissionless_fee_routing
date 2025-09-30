Here’s an updated **developer-ready bounty specification** with **Anchor-style instruction signatures and account tables**.

---

# Star Bounty Specification

**Bounty:** DAMM v2 Honorary Quote-Only Fee Position + 24h Distribution Crank

---

## 1. Context & Motivation

[Star] is a live, public token-fundraising platform (think Twitch + Kickstarter + NASDAQ).
We want to reward long-term investors by sharing a portion of trading-fee revenue.

To do that we need:

1. A **quote-only honorary LP position** in DAMM v2 that accrues fees to our program.
2. A **permissionless 24-hour crank** that claims those fees and distributes them to investors with still-locked allocations (tracked via **Streamflow**).

---

## 2. Goal

Deliver a **standalone, Anchor-compatible module** that can be imported into Star’s program.

The module must:

* Initialize the honorary LP position (quote-only, owned by a PDA).
* Provide a daily crank that:

  * Claims quote fees.
  * Distributes them pro-rata to investors’ still-locked balances.
  * Routes the remainder to the creator.

---

## 3. Requirements

### Honorary Fee Position

* **Accrues only in quote mint**; if not guaranteed, reject initialization.
* **Owned by program PDA**, e.g.
  `InvestorFeePositionOwnerPda` with seeds:
  `[VAULT_SEED, vault_pubkey, "investor_fee_pos_owner"]`
* **Independent** of creator’s LP positions.
* Include deterministic **preflight validation** to ensure it won’t accept base-denominated fees.

---

### Permissionless 24h Distribution Crank

* **Anyone can call**.
* Enforced **24-hour gate**:
  `clock.now >= last_distribution_ts + 86,400`
* Supports **pagination** (process investors in pages).
* **Idempotent and resumable**: retries must not double-pay; safe to resume mid-day after partial failure.

---

### Distribution Logic

For each day:

1. Claim quote fees into **program-owned treasury ATA**.
2. Fetch still-locked balances per investor from **Streamflow**.
3. Compute:

   ```
   Y0 = total investor allocation minted at TGE
   locked_total(t) = Σ locked_i(t) at time t
   f_locked(t) = locked_total(t) / Y0 in [0,1]

   eligible_investor_share_bps = min(
       investor_fee_share_bps,
       floor(f_locked(t) * 10,000)
   )

   investor_fee_quote = floor(claimed_quote * eligible_investor_share_bps / 10,000)
   ```
4. Distribute pro-rata:

   ```
   weight_i(t) = locked_i(t) / locked_total(t)
   payout_i = floor(investor_fee_quote * weight_i(t))
   ```
5. Apply **daily cap** and **dust threshold**; carry remainder forward.
6. After final page for the day, send remainder to **creator’s quote ATA**.

---

### Protocol Rules & Invariants

* **Quote-only enforcement:** if any base fees appear, crank fails deterministically.
* **Math:** always use `floor` for proportional math; carry dust forward.
* **In-kind distribution:** distribute only in quote mint; no conversions.
* **Liveness:** may create missing investor ATAs to avoid blocking distribution.
* **Events emitted**:

  * `HonoraryPositionInitialized`
  * `QuoteFeesClaimed`
  * `InvestorPayoutPage`
  * `CreatorPayoutDayClosed`

---

## 4. Integration Inputs

Provided by Star team:

* Creator wallet’s **quote ATA**.
* Paged **investor distribution set**:
  `[(stream_pubkey, investor_quote_ata), …]`
* cp-amm pool/program IDs and accounts.
* **Y₀** and policy config:

  * `investor_fee_share_bps`
  * optional `daily_cap`
  * `min_payout_lamports`

---

## 5. Instruction Signatures (Anchor-Style)

### 5.1 Initialize Honorary Position

```rust
#[derive(Accounts)]
pub struct InitializeHonoraryPosition<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Program-derived address owning the honorary position
    #[account(
        mut,
        seeds = [b"vault", vault.key().as_ref(), b"investor_fee_pos_owner"],
        bump
    )]
    pub fee_pos_owner_pda: UncheckedAccount<'info>,

    /// New honorary LP position to be created
    #[account(mut)]
    pub honorary_position: UncheckedAccount<'info>,

    /// DAMM v2 pool and config
    pub cp_amm_program: Program<'info, CpAmm>,
    #[account(mut)]
    pub pool_state: UncheckedAccount<'info>,

    pub quote_mint: Mint<'info>,

    /// Standard programs
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn initialize_honorary_position(
    ctx: Context<InitializeHonoraryPosition>,
    params: InitHonoraryParams,
) -> Result<()> {
    // 1. Validate pool/token order → quote-only
    // 2. Create empty LP position owned by PDA
    // 3. Emit HonoraryPositionInitialized
}
```

**Key Points:**

* Validate that the position can accrue **only quote fees**; else revert.
* Store metadata (e.g., pool, tick range, etc.) in PDA.

---

### 5.2 Crank Daily Distribution

```rust
#[derive(Accounts)]
pub struct CrankDistributeFees<'info> {
    /// Cranker pays compute & tx fees
    #[account(mut)]
    pub cranker: Signer<'info>,

    /// Program’s fee-position owner
    #[account(
        seeds = [b"vault", vault.key().as_ref(), b"investor_fee_pos_owner"],
        bump
    )]
    pub fee_pos_owner_pda: UncheckedAccount<'info>,

    #[account(mut)]
    pub honorary_position: UncheckedAccount<'info>,

    /// Program treasury ATA for claimed quote fees
    #[account(mut)]
    pub program_quote_treasury: Box<Account<'info, TokenAccount>>,

    /// Destination for creator remainder
    #[account(mut)]
    pub creator_quote_ata: Box<Account<'info, TokenAccount>>,

    /// Streamflow program and investor pages
    pub streamflow_program: Program<'info, Streamflow>,
    /// Investor list for current page
    pub investor_page: Vec<InvestorAccountMeta>,

    /// Policy and progress state
    #[account(mut)]
    pub policy_pda: Box<Account<'info, PolicyState>>,
    #[account(mut)]
    pub progress_pda: Box<Account<'info, ProgressState>>,

    pub token_program: Program<'info, Token>,
    pub clock: Sysvar<'info, Clock>,
}

pub fn crank_distribute_fees(
    ctx: Context<CrankDistributeFees>,
    page_params: PageParams,
) -> Result<()> {
    // 1. Enforce 24h gate
    // 2. Claim quote fees into treasury
    // 3. Read still-locked amounts from Streamflow
    // 4. Compute pro-rata payouts, apply caps/dust
    // 5. Transfer payouts to investors’ ATAs
    // 6. Update progress PDA (cursor, carry-over, daily totals)
    // 7. On final page of day, send remainder to creator
    // 8. Emit events
}
```

---

## 6. Account Tables

### Initialize Honorary Position

| Account             | Writable | Signer | PDA / Seed Requirement                          | Notes                 |
| ------------------- | -------- | ------ | ----------------------------------------------- | --------------------- |
| `payer`             | ✅        | ✅      | —                                               | Funds tx and rent     |
| `fee_pos_owner_pda` | ✅        | ❌      | `[VAULT_SEED, vault, "investor_fee_pos_owner"]` | PDA owns the position |
| `honorary_position` | ✅        | ❌      | new account                                     | Stores LP position    |
| `cp_amm_program`    | ❌        | ❌      | —                                               | DAMM v2 program       |
| `pool_state`        | ✅        | ❌      | existing pool                                   | Target pool           |
| `quote_mint`        | ❌        | ❌      | —                                               | Used for validation   |
| `token_program`     | ❌        | ❌      | SPL token                                       | —                     |
| `system_program`    | ❌        | ❌      | —                                               | —                     |
| `rent`              | ❌        | ❌      | —                                               | —                     |

---

### Crank Distribute Fees

| Account                  | Writable | Signer | PDA / Seed Requirement                          | Notes                         |
| ------------------------ | -------- | ------ | ----------------------------------------------- | ----------------------------- |
| `cranker`                | ✅        | ✅      | —                                               | Pays tx fees                  |
| `fee_pos_owner_pda`      | ✅        | ❌      | `[VAULT_SEED, vault, "investor_fee_pos_owner"]` | Position owner                |
| `honorary_position`      | ✅        | ❌      | existing position                               | LP position                   |
| `program_quote_treasury` | ✅        | ❌      | PDA-owned ATA                                   | Receives claimed fees         |
| `creator_quote_ata`      | ✅        | ❌      | creator’s ATA                                   | Gets remainder                |
| `streamflow_program`     | ❌        | ❌      | —                                               | For locked balances           |
| `investor_page`          | ✅        | ❌      | paged list                                      | Investor streams + ATAs       |
| `policy_pda`             | ✅        | ❌      | stores config                                   | Fee share, caps, min payout   |
| `progress_pda`           | ✅        | ❌      | stores daily progress                           | Tracks ts, carry-over, cursor |
| `token_program`          | ❌        | ❌      | SPL token                                       | —                             |
| `clock`                  | ❌        | ❌      | system sysvar                                   | For time gating               |

---

## 7. Acceptance Criteria

* Honorary position:

  * Created by PDA and validated as quote-only.
* Crank:

  * Distributes fees as specified; enforces 24h gating, pagination, idempotence.
  * Sends remainder to creator at end of day.
* Handles edge cases:

  * All unlocked → 100% to creator.
  * Dust and cap logic correct.
  * Base-fee presence causes deterministic failure.
* Full **test suite** (local validator/bankrun):

  * Initialization, accrual, daily crank across multiple pages.
  * Edge cases verified.
* Anchor-compatible, deterministic, safe.
* Clear documentation:

  * Setup, integration, account tables, failure modes, emitted events.

---

## 8. Deliverables

* **Public GitHub repo** with:

  * Anchor-compatible module/crate.
  * Instruction interfaces and account requirement tables.
  * Clear README.md
* **Comprehensive tests** covering:

  * Mixed lock states.
  * Dust, caps, remainder routing.
  * Base-fee rejection.
* **Documentation**:

  * PDA derivations.
  * Policy config.
  * Pagination & day semantics.
  * Failure modes and event list.

---

✅ **This specification + instruction/account tables** give developers everything they need to build the bounty module for Star.

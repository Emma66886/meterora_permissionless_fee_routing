# Meteora Permissionless Fee Routing - Implementation Guide

This project implements a permissionless fee routing system for Meteora DAMM v2 pools, allowing for quote-only fee collection and distribution to investors based on their locked token allocations.

## Overview

The system consists of two main components:

1. **Honorary Fee Position**: A quote-only LP position owned by a program PDA that accrues trading fees
2. **24h Distribution Crank**: A permissionless mechanism that distributes accumulated fees to investors based on their locked balances

## Architecture

### Core Programs

- **Main Program**: `meteora_permissionless_fee_routing`
- **Program ID**: `9yyXVXKAAcepMrhGqZJVH3HzcJJtomAk8gjg9YbYHCLo`

### Key PDAs

1. **Policy PDA**: `[b"policy", vault_pubkey]`
   - Stores configuration and policy parameters
   
2. **Progress PDA**: `[b"progress", vault_pubkey]`
   - Tracks daily distribution progress and state
   
3. **Treasury PDA**: `[b"treasury", vault_pubkey]`
   - Authority for the program's quote token treasury
   
4. **Fee Position Owner PDA**: `[b"vault", vault_pubkey, b"investor_fee_pos_owner"]`
   - Owns the honorary LP position in the DAMM v2 pool

## Instructions

### 1. Initialize Honorary Position

Creates the honorary LP position and sets up the fee routing infrastructure.

```rust
pub fn initialize_honorary_position(
    ctx: Context<InitializeHonoraryPosition>,
    params: InitHonoraryParams,
) -> Result<()>
```

**Parameters:**
- `vault`: The vault pubkey for PDA derivation
- `creator_quote_ata`: Creator's quote token account for remainder payouts
- `investor_fee_share_bps`: Basis points for investor fee share (max 10,000)
- `daily_cap`: Optional daily distribution cap
- `min_payout_lamports`: Minimum payout threshold
- `y0_total_allocation`: Total investor allocation at TGE

**Validation:**
- Ensures the pool configuration will only accrue quote fees
- Validates quote mint compatibility with the pool
- Creates program-owned treasury for fee collection

### 2. Crank Distribute Fees

Executes the daily fee distribution process.

```rust
pub fn crank_distribute_fees(
    ctx: Context<CrankDistributeFees>,
    page_params: PageParams,
) -> Result<()>
```

**24-Hour Gate Enforcement:**
- Only allows execution once per 24-hour period
- Uses `clock.unix_timestamp` for time validation
- Supports pagination within the same day

**Distribution Logic:**
1. Claims fees from honorary position into treasury
2. Fetches locked balances from Streamflow contracts
3. Calculates eligible investor share: `min(investor_fee_share_bps, floor(f_locked * 10,000))`
4. Distributes pro-rata to investors with locked balances
5. Applies daily caps and dust thresholds
6. Routes remainder to creator on final page

## State Management

### PolicyState
```rust
pub struct PolicyState {
    pub vault: Pubkey,
    pub quote_mint: Pubkey,
    pub pool_state: Pubkey,
    pub creator_quote_ata: Pubkey,
    pub honorary_position: Pubkey,
    pub investor_fee_share_bps: u64,
    pub daily_cap: Option<u64>,
    pub min_payout_lamports: u64,
    pub y0_total_allocation: u64,
}
```

### ProgressState
```rust
pub struct ProgressState {
    pub last_distribution_ts: i64,
    pub current_day_cursor: u64,
    pub current_day_distributed: u64,
    pub carry_over_dust: u64,
    pub is_day_complete: bool,
}
```

## Distribution Mathematics

### Fee Share Calculation
```
f_locked(t) = locked_total(t) / Y0
eligible_investor_share_bps = min(investor_fee_share_bps, floor(f_locked(t) * 10,000))
investor_fee_quote = floor(claimed_quote * eligible_investor_share_bps / 10,000)
```

### Pro-rata Distribution
```
weight_i(t) = locked_i(t) / locked_total(t)
payout_i = floor(investor_fee_quote * weight_i(t))
```

## Events

### HonoraryPositionInitialized
Emitted when the honorary position is successfully created.

### QuoteFeesClaimed
Emitted when fees are claimed from the honorary position.

### InvestorPayoutPage
Emitted for each page of investor distributions.

### CreatorPayoutDayClosed
Emitted when the day's distribution is complete and remainder is sent to creator.

## Error Codes

- `TooEarlyForNextDistribution`: 24-hour gate not satisfied
- `BaseFeeDetected`: Pool would accrue base fees (not allowed)
- `InvalidQuoteMint`: Quote mint doesn't match pool configuration
- `PayoutBelowThreshold`: Payout amount below minimum threshold
- `DailyCExceeded`: Distribution would exceed daily cap

## Integration Requirements

### Dependencies
```toml
anchor-lang = "0.31.1"
anchor-spl = { version = "0.31.1", features = ["default"] }
solana-program = "~1.18.26"
```

### External Program Interfaces

1. **CP-AMM Program**: For honorary position management
2. **Streamflow Program**: For locked balance queries
3. **SPL Token Program**: For token transfers
4. **Associated Token Program**: For ATA management

## Testing

The test suite covers:

- Honorary position initialization
- Quote-only validation
- 24-hour gate enforcement
- Pro-rata distribution logic
- Edge cases (zero locked, dust handling, caps)
- Pagination and resumability

### Running Tests
```bash
anchor test
```

## Security Considerations

1. **Quote-Only Enforcement**: Critical validation to ensure no base fees are processed
2. **PDA Security**: All PDAs use deterministic seeds for security
3. **Time-based Gates**: Unix timestamp validation for 24-hour enforcement
4. **Mathematical Precision**: Floor-based calculations to prevent precision attacks
5. **Reentrancy Protection**: State updates before external calls

## Deployment

1. Update the program ID in `Anchor.toml` and `lib.rs`
2. Deploy to desired network:
   ```bash
   anchor deploy --provider.cluster devnet
   ```
3. Initialize the honorary position with proper parameters
4. Set up monitoring for the 24-hour crank

## Monitoring and Maintenance

- Monitor honorary position for fee accrual
- Ensure regular crank execution (can be automated)
- Track distribution events for auditing
- Monitor dust accumulation and carry-over handling

## Integration Example

```typescript
// Initialize honorary position
const initParams = {
  vault: vaultPubkey,
  creatorQuoteAta: creatorAta,
  investorFeeShareBps: new BN(5000), // 50%
  dailyCap: new BN(1000000),
  minPayoutLamports: new BN(1000),
  y0TotalAllocation: new BN(10000000)
};

await program.methods
  .initializeHonoraryPosition(initParams)
  .accounts({...})
  .rpc();

// Execute daily crank
const pageParams = {
  pageStart: new BN(0),
  pageSize: new BN(100),
  isFinalPage: true,
  investorStreams: investorData
};

await program.methods
  .crankDistributeFees(pageParams)
  .accounts({...})
  .rpc();
```

## Future Enhancements

1. **Multi-pool Support**: Extend to support multiple DAMM v2 pools
2. **Advanced Scheduling**: More sophisticated distribution schedules
3. **Governance Integration**: On-chain parameter updates
4. **Yield Optimization**: Strategies for maximizing fee generation
5. **Cross-chain Support**: Bridge fees across different networks

---

This implementation provides a robust, secure, and efficient solution for permissionless fee routing in the Meteora DAMM v2 ecosystem, enabling Star to reward long-term investors with trading fee revenue.
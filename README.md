# Meteora Permissionless Fee Routing Program

## Overview

A Solana program that enables permissionless fee distribution from Meteora DAMM V2 pools to investors with vesting schedules managed by Streamflow. The program uses an "honorary position" to accrue quote-only fees and distributes them proportionally based on locked token amounts.

## Program ID

```
9yyXVXKAAcepMrhGqZJVH3HzcJJtomAk8gjg9YbYHCLo
```

## Core Features

### 1. Honorary Position Management
- Creates a special DAMM V2 position configured for quote-only fee collection
- Owned by a program-derived PDA for autonomous control
- Validates pool configuration to ensure only quote token fees are accrued

### 2. Streamflow Integration
- Reads vesting schedules from Streamflow contracts
- Calculates locked amounts based on vesting progress
- Supports pagination for handling multiple investors

### 3. Proportional Fee Distribution
- Daily fee distribution based on locked token ratios
- Caps daily distributions to prevent manipulation
- Routes creator remainder after investor distributions
- Tracks cumulative distributions for transparency

## Architecture

### Account Structure

```
PolicyState
├── vault: Pubkey           - Associated vault
├── quote_mint: Pubkey      - Quote token mint
├── pool_state: Pubkey      - DAMM V2 pool
├── creator_quote_ata: Pubkey - Creator fee destination
├── investor_fee_share_bps: u16 - Investor share (basis points)
└── daily_cap: u64          - Max daily distribution

ProgressState
├── last_distribution_ts: i64 - Last distribution timestamp
└── total_distributed: u64    - Cumulative amount distributed
```

### PDA Seeds

- **Policy PDA**: `["policy", vault_pubkey]`
- **Progress PDA**: `["progress", vault_pubkey]`
- **Treasury PDA**: `["treasury", vault_pubkey]`
- **Fee Position Owner**: `["vault", vault_pubkey, "inv_fee_pos_owner"]`

## Instructions

### 1. initialize_honorary_position

Creates the honorary position and initializes state accounts.

**Accounts:**
- `payer`: Transaction fee payer
- `policy_pda`: Policy state account (created)
- `progress_pda`: Progress state account (created)
- `fee_pos_owner_pda`: Position owner PDA
- `pool_state`: DAMM V2 pool account
- `quote_mint`: Quote token mint

**Parameters:**
```rust
InitHonoraryParams {
    vault: Pubkey,
    creator_quote_ata: Pubkey,
    investor_fee_share_bps: u16,
    daily_cap: u64,
}
```

**Validations:**
- Pool must be configured for quote-only fee collection
- Pool's token B must match the provided quote mint
- Investor fee share must be ≤ 10,000 basis points (100%)

### 2. initialize_vault_pdas

Simplified initialization for policy and progress PDAs.

**Accounts:**
- `payer`: Transaction fee payer
- `policy_pda`: Policy state account (created)
- `progress_pda`: Progress state account (created)

**Parameters:**
- `vault`: Pubkey

### 3. crank_distribute_fees

Executes daily fee distribution to investors.

**Accounts:**
- `cranker`: Transaction initiator
- `fee_pos_owner_pda`: Position owner PDA
- `honorary_position`: DAMM V2 position account
- `program_quote_treasury`: Program's quote token account
- `treasury_pda`: Treasury authority PDA
- `creator_quote_ata`: Creator's quote token account
- `streamflow_program`: Streamflow program ID
- `policy_pda`: Policy state account
- `progress_pda`: Progress state account
- `token_program`: SPL Token program
- `clock`: Clock sysvar
- **Remaining accounts**: Stream metadata accounts and investor ATAs

**Parameters:**
```rust
PageParams {
    page_number: u32,
    investor_streams: Vec<InvestorStreamInfo>,
}

InvestorStreamInfo {
    stream_pubkey: Pubkey,
    investor_quote_ata: Pubkey,
}
```

**Process:**
1. Validates daily distribution hasn't occurred yet
2. Claims fees from honorary position via CPI to DAMM V2
3. Fetches locked amounts from Streamflow contracts
4. Calculates proportional distributions
5. Transfers fees to investors
6. Routes remainder to creator
7. Updates progress state

## Integration Details

### DAMM V2 Integration

**Program ID**: `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG`

**CPI Instruction**: `claim_position_fee`
- Discriminator: `[0xd4, 0x8c, 0x20, 0x4e, 0x47, 0x8f, 0x4b, 0x6a]`
- Claims accumulated fees from position into treasury

**Pool Validation**:
- Reads pool account to verify `collect_fee_mode == 1` (quote-only)
- Validates token B mint matches expected quote mint

### Streamflow Integration

**Program ID**: `strmRqUCoQUgGUan5YhzUZa6KqdzwX5L6FpUxfmKg5m`

**Contract Deserialization**:
- Skips 8-byte discriminator
- Deserializes full contract structure
- Extracts vesting parameters

**Locked Amount Calculation**:
```rust
locked = net_amount_deposited - available_amount

available_amount = {
    if current_time < start_time: 0
    if current_time < cliff_time: cliff_amount
    if current_time >= end_time: net_deposited - withdrawn
    else: linear_vesting(cliff_time, end_time, current_time)
}
```

## Security Considerations

### Access Control
- Only program PDAs can control the honorary position
- Cranker has no privileged access (anyone can crank)
- Creator destination is immutable after initialization

### Validation
- Pool configuration verified before position creation
- Stream ownership validated (must be owned by Streamflow program)
- Daily cap prevents excessive distributions
- 24-hour cooldown between distributions

### Error Handling
- Comprehensive error codes for all failure scenarios
- Safe math operations with saturation
- Proper account ownership checks

## Events

```rust
HonoraryPositionInitialized {
    vault: Pubkey,
    policy_pda: Pubkey,
    pool_state: Pubkey,
    investor_fee_share_bps: u16,
}

QuoteFeesClaimed {
    amount: u64,
    honorary_position: Pubkey,
}

InvestorFeesDistributed {
    total_amount: u64,
    investor_count: usize,
    timestamp: i64,
}

CreatorRemainder {
    amount: u64,
    creator_ata: Pubkey,
}
```

## Error Codes

| Code | Name | Description |
|------|------|-------------|
| 6000 | InvalidQuoteMint | Quote mint doesn't match pool's token B |
| 6001 | InvalidCollectFeeMode | Pool not configured for quote-only fees |
| 6002 | InvalidStreamAccount | Stream account not owned by Streamflow |
| 6003 | StreamflowContractDeserializationError | Failed to parse Streamflow contract |
| 6004 | HonoraryPositionFeeClaimError | Failed to claim fees from position |
| 6005 | DistributionAlreadyExecuted | Daily distribution already completed |
| 6006 | DailyCapExceeded | Distribution exceeds daily cap |
| 6007 | InsufficientFundsForDistribution | Not enough fees to distribute |

## Development

### Build
```bash
anchor build
```

### Test
```bash
anchor test
```

### Deploy
```bash
anchor deploy --provider.cluster mainnet
```

## Constants

```rust
// Seeds
POLICY_SEED: b"policy"
PROGRESS_SEED: b"progress"
TREASURY_SEED: b"treasury"
VAULT_SEED: b"vault"
INVESTOR_FEE_POS_OWNER_SEED: b"inv_fee_pos_owner"

// Limits
MAX_INVESTORS_PER_PAGE: usize = 10
SECONDS_PER_DAY: i64 = 86400
```

## License

See LICENSE file for details.

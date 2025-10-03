# Program Implementation Guide

## Technical Implementation Details

### Core Components

#### 1. Helper Functions (`helpers.rs`)

##### `validate_quote_only_position`
Validates that a DAMM V2 pool is properly configured for quote-only fee collection.

**Implementation**:
- Deserializes DAMM V2 pool account data (skipping 8-byte discriminator)
- Checks `collect_fee_mode == COLLECT_FEE_MODE_ONLY_B (1)`
- Verifies pool's token B mint matches provided quote mint
- Ensures quote mint has valid supply

**Error Cases**:
- `InvalidCollectFeeMode`: Pool not set to quote-only
- `InvalidQuoteMint`: Token B doesn't match expected quote mint

##### `claim_honorary_position_fees`
Performs CPI call to DAMM V2 to claim accumulated fees.

**Implementation**:
1. Reads position account to get pending fees
2. Sums `fee_a_pending + fee_b_pending` for total claim amount
3. Constructs CPI accounts structure with all required DAMM V2 accounts
4. Executes `claim_position_fee` instruction via `invoke_signed`
5. Emits `QuoteFeesClaimed` event

**Key Accounts**:
- Pool authority (DAMM V2 PDA)
- Pool state
- Position account
- Token vaults (A & B)
- Treasury ATAs (A & B)
- Token mints (A & B)
- Position NFT account
- Token programs

**Error Cases**:
- `HonoraryPositionFeeClaimError`: CPI call failed or invalid position data

##### `fetch_locked_amounts_from_page`
Fetches locked token amounts from Streamflow contracts for a page of investors.

**Implementation**:
1. Iterates through investor stream info in page parameters
2. For each stream:
   - Retrieves stream account from remaining accounts
   - Validates account key matches expected stream pubkey
   - Calls `calculate_locked_from_stream_data`
   - Accumulates locked amount
3. Returns vector of (locked_amount, investor_ata) tuples and total

**Pagination**:
- Handles one page of investors at a time
- Page number and investor list provided in parameters
- Remaining accounts contain stream metadata in order

**Error Cases**:
- `InvalidStreamAccount`: Stream pubkey mismatch or wrong owner

##### `calculate_locked_from_stream_data`
Calculates locked amount from a Streamflow contract.

**Implementation**:
1. Validates account owned by Streamflow program
2. Borrows account data and skips 8-byte discriminator
3. Deserializes `StreamflowContract` structure
4. Calls `calculate_streamflow_available_amount` to get available tokens
5. Returns `net_deposited - available`

**Streamflow Contract Fields**:
```rust
sender: Pubkey
recipient: Pubkey
mint: Pubkey
escrow_tokens: Pubkey
start_time: u64
end_time: u64
net_amount_deposited: u64
total_withdrawn_amount: u64
cliff_time: u64
cliff_amount: u64
[boolean flags]
stream_name: [u8; 64]
withdraw_frequency: u64
last_withdrawn_at: u64
```

##### `calculate_streamflow_available_amount`
Implements Streamflow's vesting logic.

**Algorithm**:
```
if current_time < start_time:
    available = 0
    
else if current_time < cliff_time:
    available = cliff_amount
    
else if current_time >= end_time:
    available = net_deposited - withdrawn
    
else:
    // Linear vesting between cliff and end
    vesting_duration = end_time - cliff_time
    elapsed = current_time - cliff_time
    remaining_after_cliff = net_deposited - cliff_amount
    vested_since_cliff = (remaining_after_cliff * elapsed) / duration
    available = cliff_amount + vested_since_cliff - withdrawn
```

**Key Considerations**:
- Handles pre-start, cliff, post-end, and active vesting periods
- Uses 128-bit arithmetic to prevent overflow
- Subtracts already withdrawn amounts
- Saturating operations prevent underflow

##### `transfer_tokens`
Helper for PDA-signed token transfers.

**Implementation**:
- Creates `Transfer` CPI context
- Uses provided signer seeds
- Calls `anchor_spl::token::transfer`

#### 2. Instruction: `initialize_honorary_position`

**Flow**:
1. Validate pool configuration via `validate_quote_only_position`
2. Initialize `PolicyState`:
   - Store vault, quote mint, pool state pubkeys
   - Set creator ATA destination
   - Set investor fee share (basis points)
   - Set daily distribution cap
3. Initialize `ProgressState`:
   - Set last_distribution_ts = 0
   - Set total_distributed = 0
4. Emit `HonoraryPositionInitialized` event

**State Initialization**:
```rust
PolicyState {
    vault: params.vault,
    quote_mint: quote_mint.key(),
    pool_state: pool_state.key(),
    creator_quote_ata: params.creator_quote_ata,
    investor_fee_share_bps: params.investor_fee_share_bps,
    daily_cap: params.daily_cap,
}

ProgressState {
    last_distribution_ts: 0,
    total_distributed: 0,
}
```

**Constraints**:
- `investor_fee_share_bps` must be ≤ 10,000 (100%)
- Pool must be quote-only configuration
- Quote mint must match pool's token B

#### 3. Instruction: `crank_distribute_fees`

**Flow**:

1. **Daily Check**:
   ```rust
   if current_time - last_distribution < SECONDS_PER_DAY:
       return DistributionAlreadyExecuted
   ```

2. **Claim Fees**:
   - Call `claim_honorary_position_fees` with all DAMM V2 accounts
   - Fees claimed into `program_quote_treasury`

3. **Fetch Locked Amounts**:
   ```rust
   (locked_amounts, total_locked) = fetch_locked_amounts_from_page(
       page_params,
       remaining_accounts,
       current_time
   )
   ```

4. **Calculate Distributions**:
   ```rust
   available = program_quote_treasury.amount
   investor_pool = min(
       available * investor_fee_share_bps / 10000,
       daily_cap
   )
   
   for (locked, investor_ata) in locked_amounts:
       investor_share = (investor_pool * locked) / total_locked
       transfer(program_treasury -> investor_ata, investor_share)
   ```

5. **Creator Remainder**:
   ```rust
   remainder = available - total_distributed_to_investors
   transfer(program_treasury -> creator_ata, remainder)
   ```

6. **Update State**:
   ```rust
   progress_pda.last_distribution_ts = current_time
   progress_pda.total_distributed += total_distributed
   ```

7. **Emit Events**:
   - `InvestorFeesDistributed`
   - `CreatorRemainder`

**Pagination Handling**:
- If multiple pages exist, only processes provided page
- Locked amounts calculated per page
- Distributions proportional to page's locked amounts
- TODO: Full multi-page support would require state tracking

**Safety Checks**:
- Daily cap enforcement
- Zero-locked amount handling (skip investor)
- Sufficient funds validation
- Saturation arithmetic throughout

### Data Structures

#### DAMM V2 Structures

```rust
#[repr(C)]
struct DammV2Pool {
    pool_fees: [u8; 64],
    token_a_mint: Pubkey,
    token_b_mint: Pubkey,
    token_a_vault: Pubkey,
    token_b_vault: Pubkey,
    whitelisted_vault: Pubkey,
    partner: Pubkey,
    liquidity: u128,
    _padding: u128,
    protocol_a_fee: u64,
    protocol_b_fee: u64,
    partner_a_fee: u64,
    partner_b_fee: u64,
    _reserved: [u8; 800],
    collect_fee_mode: u8,
}

#[repr(C)]
struct DammV2Position {
    pool: Pubkey,
    nft_mint: Pubkey,
    fee_a_per_token_checkpoint: [u8; 32],
    fee_b_per_token_checkpoint: [u8; 32],
    fee_a_pending: u64,
    fee_b_pending: u64,
    unlocked_liquidity: u128,
    vested_liquidity: u128,
    permanent_locked_liquidity: u128,
}
```

**Notes**:
- Structures match on-chain layout exactly
- `_reserved` field approximates offset to `collect_fee_mode`
- Fee checkpoints are U256 (32 bytes)

#### Streamflow Structure

```rust
#[repr(C)]
struct StreamflowContract {
    sender: Pubkey,
    recipient: Pubkey,
    mint: Pubkey,
    escrow_tokens: Pubkey,
    start_time: u64,
    end_time: u64,
    net_amount_deposited: u64,
    total_withdrawn_amount: u64,
    cliff_time: u64,
    cliff_amount: u64,
    cancelable_by_sender: bool,
    cancelable_by_recipient: bool,
    automatic_withdrawal: bool,
    transferable_by_sender: bool,
    transferable_by_recipient: bool,
    can_topup: bool,
    stream_name: [u8; 64],
    withdraw_frequency: u64,
    last_withdrawn_at: u64,
    pausable: bool,
    can_update_rate: bool,
    _reserved: [u8; 32],
}
```

**Notes**:
- Matches Streamflow's actual on-chain contract layout
- Boolean fields are 1 byte each
- Reserved space for future fields

### CPI Implementation

#### DAMM V2 CPI

```rust
#[derive(Accounts)]
pub struct DammV2ClaimPositionFee<'info> {
    pub pool_authority: AccountInfo<'info>,
    pub pool: AccountInfo<'info>,
    pub position: AccountInfo<'info>,
    pub token_a_account: AccountInfo<'info>,
    pub token_b_account: AccountInfo<'info>,
    pub token_a_vault: AccountInfo<'info>,
    pub token_b_vault: AccountInfo<'info>,
    pub token_a_mint: AccountInfo<'info>,
    pub token_b_mint: AccountInfo<'info>,
    pub position_nft_account: AccountInfo<'info>,
    pub owner: AccountInfo<'info>,
    pub token_a_program: AccountInfo<'info>,
    pub token_b_program: AccountInfo<'info>,
}
```

**Instruction Construction**:
```rust
let ix = Instruction {
    program_id: DAMM_V2_PROGRAM_ID,
    accounts: vec![
        AccountMeta::new_readonly(pool_authority.key(), false),
        AccountMeta::new(pool.key(), false),
        AccountMeta::new(position.key(), false),
        AccountMeta::new(token_a_account.key(), false),
        AccountMeta::new(token_b_account.key(), false),
        AccountMeta::new(token_a_vault.key(), false),
        AccountMeta::new(token_b_vault.key(), false),
        AccountMeta::new_readonly(token_a_mint.key(), false),
        AccountMeta::new_readonly(token_b_mint.key(), false),
        AccountMeta::new(position_nft_account.key(), false),
        AccountMeta::new_readonly(owner.key(), true),
        AccountMeta::new_readonly(token_a_program.key(), false),
        AccountMeta::new_readonly(token_b_program.key(), false),
    ],
    data: vec![0xd4, 0x8c, 0x20, 0x4e, 0x47, 0x8f, 0x4b, 0x6a],
};

invoke_signed(&ix, &account_infos, signer_seeds)?;
```

### Testing Considerations

#### Unit Tests
- Vesting calculation edge cases
- Locked amount computation
- Proportional distribution math
- Daily cap enforcement

#### Integration Tests
- Full initialization flow
- Complete distribution cycle
- Multi-page processing
- Error handling scenarios

#### Mainnet Validation
- Verify DAMM V2 pool configurations
- Test with actual Streamflow contracts
- Monitor gas costs per distribution
- Validate event emissions

### Optimization Notes

1. **Account Data Reading**:
   - Use `try_borrow_data()` for one-time reads
   - Minimize account data copies

2. **Math Operations**:
   - Use 128-bit intermediates for multiplication
   - Saturating operations prevent panics
   - Integer division for proportional splits

3. **CPI Efficiency**:
   - Single CPI call to DAMM V2 per distribution
   - Batch investor transfers in single instruction

4. **State Management**:
   - Minimal state updates (only progress)
   - Policy state is read-only after init

### Future Enhancements

1. **Multi-Page Support**:
   - Add page counter to ProgressState
   - Track per-page distribution status
   - Support resumable distributions

2. **Dynamic Fee Sharing**:
   - Allow updating investor_fee_share_bps
   - Governance-controlled adjustments

3. **Advanced Caps**:
   - Per-investor caps
   - Rolling window caps
   - Emergency pause mechanism

4. **Metrics & Monitoring**:
   - Distribution history tracking
   - Per-investor cumulative totals
   - Fee accrual rate analytics

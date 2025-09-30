# Meteora Permissionless Fee Routing

A Solana smart contract built with Anchor that implements permissionless fee routing for Meteora DAMM v2 pools. This system allows for quote-only fee collection and distribution to investors based on their locked token allocations tracked via Streamflow.

## 🎯 Overview

This project implements the specification from the Star bounty for a permissionless fee routing system with the following key features:

### Honorary Fee Position
- Creates a quote-only LP position in Meteora DAMM v2 pools
- Owned by a program-derived address (PDA)
- Accrues trading fees exclusively in the quote token
- Independent of creator's LP positions

### 24-Hour Distribution Crank
- Permissionless execution (anyone can call)
- Enforced 24-hour time gate between distributions
- Supports pagination for processing large investor sets
- Idempotent and resumable design
- Pro-rata distribution based on locked balances from Streamflow

## 🏗️ Architecture

### Program Structure
```
src/
├── lib.rs              # Main program logic
├── instructions/       # Instruction handlers
├── state/             # Account state definitions
├── errors/            # Custom error definitions
└── events/            # Event definitions
```

### Key PDAs
1. **Policy PDA**: `[b"policy", vault_pubkey]` - Configuration storage
2. **Progress PDA**: `[b"progress", vault_pubkey]` - Daily progress tracking
3. **Treasury PDA**: `[b"treasury", vault_pubkey]` - Treasury authority
4. **Fee Position Owner PDA**: `[b"vault", vault_pubkey, b"investor_fee_pos_owner"]` - LP position owner

## 📋 Instructions

### 1. `initialize_honorary_position`
Initializes the honorary LP position and sets up fee routing infrastructure.

**Parameters:**
```rust
pub struct InitHonoraryParams {
    pub vault: Pubkey,                    // Vault identifier for PDA derivation
    pub creator_quote_ata: Pubkey,        // Creator's quote token account
    pub investor_fee_share_bps: u64,      // Investor share (basis points, max 10,000)
    pub daily_cap: Option<u64>,           // Optional daily distribution cap
    pub min_payout_lamports: u64,         // Minimum payout threshold
    pub y0_total_allocation: u64,         // Total investor allocation at TGE
}
```

**Key Validations:**
- Ensures pool configuration will only accrue quote fees
- Validates quote mint compatibility
- Creates program-owned treasury ATA

### 2. `crank_distribute_fees`
Executes the daily fee distribution process.

**Parameters:**
```rust
pub struct PageParams {
    pub page_start: u64,                                    // Starting index for pagination
    pub page_size: u64,                                     // Number of investors in this page
    pub is_final_page: bool,                                 // Whether this is the last page
    pub investor_streams: Vec<InvestorAccountMeta>,          // Investor stream data
}
```

**Process Flow:**
1. Enforces 24-hour gate using Unix timestamps
2. Claims fees from honorary position into program treasury
3. Fetches locked balances from Streamflow contracts
4. Calculates eligible investor share based on locked percentage
5. Distributes pro-rata to investors meeting minimum payout threshold
6. Applies daily caps and handles dust accumulation
7. Routes remainder to creator on final page completion

### 3. `initialize_vault_pdas`
Helper instruction to pre-initialize Policy and Progress PDAs.

## 🧮 Distribution Mathematics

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

## 🏪 State Accounts

### PolicyState
Stores configuration and policy parameters:
```rust
pub struct PolicyState {
    pub vault: Pubkey,                      // Vault identifier
    pub quote_mint: Pubkey,                 // Quote token mint
    pub pool_state: Pubkey,                 // DAMM v2 pool state
    pub creator_quote_ata: Pubkey,          // Creator's quote ATA
    pub honorary_position: Pubkey,          // Honorary LP position
    pub investor_fee_share_bps: u64,        // Investor fee share (bps)
    pub daily_cap: Option<u64>,             // Optional daily cap
    pub min_payout_lamports: u64,           // Minimum payout threshold
    pub y0_total_allocation: u64,           // Total allocation at TGE
}
```

### ProgressState
Tracks daily distribution progress:
```rust
pub struct ProgressState {
    pub last_distribution_ts: i64,         // Last distribution timestamp
    pub current_day_cursor: u64,           // Current page cursor
    pub current_day_distributed: u64,      // Amount distributed today
    pub carry_over_dust: u64,              // Accumulated dust from small payouts
    pub is_day_complete: bool,             // Whether day is complete
}
```

## 🎪 Events

### HonoraryPositionInitialized
```rust
pub struct HonoraryPositionInitialized {
    pub vault: Pubkey,
    pub honorary_position: Pubkey,
    pub quote_mint: Pubkey,
    pub pool_state: Pubkey,
}
```

### QuoteFeesClaimed
```rust
pub struct QuoteFeesClaimed {
    pub amount: u64,
    pub honorary_position: Pubkey,
}
```

### InvestorPayoutPage
```rust
pub struct InvestorPayoutPage {
    pub page_start: u64,
    pub page_size: u64,
    pub total_distributed: u64,
    pub remaining_balance: u64,
}
```

### CreatorPayoutDayClosed
```rust
pub struct CreatorPayoutDayClosed {
    pub creator_payout: u64,
    pub total_day_distributed: u64,
}
```

## ⚠️ Error Codes

| Code | Error | Description |
|------|-------|-------------|
| 6000 | `TooEarlyForNextDistribution` | 24-hour gate not satisfied |
| 6001 | `BaseFeeDetected` | Pool would accrue base fees (not allowed) |
| 6002 | `InvalidQuoteMint` | Quote mint doesn't match pool configuration |
| 6003 | `PayoutBelowThreshold` | Payout amount below minimum threshold |
| 6004 | `DailyCExceeded` | Distribution would exceed daily cap |

## 🔧 Development Setup

### Prerequisites
- Rust 1.70+
- Solana CLI 1.16+
- Anchor CLI 0.31+
- Node.js 18+

### Installation
```bash
# Clone the repository
git clone <repository-url>
cd meteora-permissionless-fee-routing

# Install dependencies
yarn install

# Build the program
anchor build

# Run tests
anchor test
```

### Environment Variables
```bash
# .env file
RPC_URL=https://api.devnet.solana.com
WALLET_PATH=~/.config/solana/id.json
```

## 🧪 Testing

The test suite covers:
- Honorary position initialization and validation
- Quote-only enforcement mechanisms
- 24-hour gate timing constraints
- Pro-rata distribution calculations
- Pagination and resumability
- Edge cases (zero locked amounts, dust handling, caps)

```bash
# Run all tests
anchor test

# Run specific test file
anchor test -- --grep "initialize"

# Run with detailed logs
ANCHOR_LOG=true anchor test
```

## 🚀 Deployment

### Devnet Deployment
```bash
# Configure for devnet
solana config set --url devnet
anchor deploy --provider.cluster devnet
```

### Mainnet Deployment
```bash
# Configure for mainnet
solana config set --url mainnet-beta
anchor deploy --provider.cluster mainnet-beta
```

### Program ID Update
After deployment, update the program ID in:
- `programs/program/src/lib.rs` - `declare_id!` macro
- `Anchor.toml` - program addresses
- Client code and scripts

## 🔐 Security Considerations

### Critical Validations
1. **Quote-Only Enforcement**: Validates pool configuration to reject base fees
2. **PDA Security**: Uses deterministic seeds for all PDAs
3. **Time-based Gates**: Unix timestamp validation for 24-hour enforcement
4. **Math Precision**: Floor-based calculations prevent precision attacks
5. **Access Control**: Proper account ownership and signer checks

### Audit Recommendations
- [ ] External security audit of mathematical calculations
- [ ] Stress testing with large investor sets
- [ ] Integration testing with real Meteora pools
- [ ] Streamflow integration validation
- [ ] Economic attack vector analysis

## 📊 Monitoring & Analytics

### On-chain Data
- Monitor Policy and Progress PDAs for state changes
- Track event emissions for audit trails
- Monitor treasury balance accumulation

### Metrics to Track
- Daily distribution amounts
- Investor participation rates
- Dust accumulation patterns
- Crank execution frequency
- Gas cost optimization

## 🤝 Integration Guide

### For Star Platform
1. Deploy the program to desired network
2. Initialize honorary positions for each fundraising vault
3. Set up automated crank execution (recommended: serverless functions)
4. Monitor distribution events for accounting
5. Integrate with existing Streamflow token streaming

### For Other Platforms
1. Fork and customize the program for specific needs
2. Modify PDA derivation seeds for isolation
3. Adjust distribution mathematics as needed
4. Implement custom validation logic
5. Add platform-specific events and errors

## 📚 Additional Resources

- [Anchor Documentation](https://anchor-lang.com/)
- [Meteora DAMM v2 Documentation](https://docs.meteora.ag/)
- [Streamflow Documentation](https://docs.streamflow.finance/)
- [Solana Program Library](https://spl.solana.com/)

## 🐛 Known Issues & Limitations

1. **Streamflow Integration**: Currently mocked - requires actual integration
2. **CP-AMM Integration**: Position creation logic needs real implementation
3. **Fee Claiming**: CPI calls to Meteora need actual program interaction
4. **Testing Coverage**: Real pool integration tests needed

## 🛣️ Roadmap

### Phase 1: Core Implementation ✅
- [x] Basic program structure
- [x] Honorary position initialization
- [x] Distribution crank logic
- [x] State management
- [x] Event system

### Phase 2: Integration
- [ ] Real Meteora DAMM v2 integration
- [ ] Streamflow locked balance queries
- [ ] Comprehensive testing on devnet
- [ ] Gas optimization

### Phase 3: Production
- [ ] Security audit
- [ ] Mainnet deployment
- [ ] Monitoring infrastructure
- [ ] Documentation and examples

### Phase 4: Enhancement
- [ ] Multi-pool support
- [ ] Advanced distribution strategies
- [ ] Governance integration
- [ ] Cross-chain compatibility

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Star team for the comprehensive specification
- Meteora team for DAMM v2 architecture
- Streamflow team for token streaming infrastructure
- Anchor framework developers
- Solana ecosystem contributors

---

Built with ❤️ for the Solana ecosystem
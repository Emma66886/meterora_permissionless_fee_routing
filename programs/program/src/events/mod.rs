use anchor_lang::prelude::*;

#[event]
pub struct HonoraryPositionInitialized {
    pub vault: Pubkey,
    pub honorary_position: Pubkey,
    pub quote_mint: Pubkey,
    pub pool_state: Pubkey,
}

#[event]
pub struct QuoteFeesClaimed {
    pub amount: u64,
    pub honorary_position: Pubkey,
}

#[event]
pub struct InvestorPayoutPage {
    pub page_start: u64,
    pub page_size: u64,
    pub total_distributed: u64,
    pub remaining_balance: u64,
}

#[event]
pub struct CreatorPayoutDayClosed {
    pub creator_payout: u64,
    pub total_day_distributed: u64,
}
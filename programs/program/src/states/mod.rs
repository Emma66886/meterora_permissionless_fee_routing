use anchor_lang::prelude::*;

#[account]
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

#[account]
pub struct ProgressState {
    pub last_distribution_ts: i64,
    pub current_day_cursor: u64,
    pub current_day_distributed: u64,
    pub carry_over_dust: u64,
    pub is_day_complete: bool,
}

// Parameter structs
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InitHonoraryParams {
    pub vault: Pubkey,
    pub creator_quote_ata: Pubkey,
    pub investor_fee_share_bps: u64,
    pub daily_cap: Option<u64>,
    pub min_payout_lamports: u64,
    pub y0_total_allocation: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct PageParams {
    pub page_start: u64,
    pub page_size: u64,
    pub is_final_page: bool,
    pub investor_streams: Vec<InvestorAccountMeta>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InvestorAccountMeta {
    pub stream_pubkey: Pubkey,
    pub investor_quote_ata: Pubkey,
}
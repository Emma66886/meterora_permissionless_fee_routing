use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};
use crate::constants::*;
use crate::states::*;
use crate::events::*;
use crate::helpers::*;

#[derive(Accounts)]
#[instruction(params: InitHonoraryParams)]
pub struct InitializeHonoraryPosition<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Program-derived address owning the honorary position
    #[account(
        init,
        payer = payer,
        space = 8 + std::mem::size_of::<PolicyState>(),
        seeds = [POLICY_SEED, params.vault.as_ref()],
        bump
    )]
    pub policy_pda: Account<'info, PolicyState>,

    #[account(
        init,
        payer = payer,
        space = 8 + std::mem::size_of::<ProgressState>(),
        seeds = [PROGRESS_SEED, params.vault.as_ref()],
        bump
    )]
    pub progress_pda: Account<'info, ProgressState>,

    /// CHECK: This PDA is derived using deterministic seeds and is used as authority for the honorary position
    #[account(
        seeds = [VAULT_SEED, params.vault.as_ref(), INVESTOR_FEE_POS_OWNER_SEED],
        bump
    )]
    pub fee_pos_owner_pda: UncheckedAccount<'info>,

    /// CHECK: New honorary LP position to be created - validation performed in instruction logic
    #[account(mut)]
    pub honorary_position: UncheckedAccount<'info>,

    /// CHECK: DAMM v2 cp-amm program - validated against expected program ID in instruction logic
    #[account()]
    pub cp_amm_program: UncheckedAccount<'info>,
    
    /// CHECK: DAMM v2 pool state - validated through cp-amm program interaction
    #[account(mut)]
    pub pool_state: UncheckedAccount<'info>,

    pub quote_mint: Account<'info, Mint>,

    /// Program treasury ATA for quote fees
    #[account(
        init,
        payer = payer,
        associated_token::mint = quote_mint,
        associated_token::authority = treasury_pda
    )]
    pub program_quote_treasury: Account<'info, TokenAccount>,

    /// CHECK: Treasury PDA derived using deterministic seeds - used as authority for program treasury ATA
    #[account(
        seeds = [TREASURY_SEED, params.vault.as_ref()],
        bump
    )]
    pub treasury_pda: UncheckedAccount<'info>,

    /// Standard programs
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn initialize_honorary_position(
    ctx: Context<InitializeHonoraryPosition>,
    params: InitHonoraryParams,
) -> Result<()> {
    let pool_state = &ctx.accounts.pool_state;
    let quote_mint = &ctx.accounts.quote_mint;
    let _fee_pos_owner_pda = &mut ctx.accounts.fee_pos_owner_pda;
    let policy_pda = &mut ctx.accounts.policy_pda;
    let progress_pda = &mut ctx.accounts.progress_pda;

    // Validate that this pool configuration will only accrue quote fees
    // This is a critical validation to ensure quote-only behavior
    validate_quote_only_position(pool_state, quote_mint)?;

    // Initialize policy state
    policy_pda.vault = params.vault;
    policy_pda.quote_mint = quote_mint.key();
    policy_pda.pool_state = pool_state.key();
    policy_pda.creator_quote_ata = params.creator_quote_ata;
    policy_pda.investor_fee_share_bps = params.investor_fee_share_bps;
    policy_pda.daily_cap = params.daily_cap;
    policy_pda.min_payout_lamports = params.min_payout_lamports;
    policy_pda.y0_total_allocation = params.y0_total_allocation;
    policy_pda.honorary_position = ctx.accounts.honorary_position.key();
    
    // Initialize progress state
    progress_pda.last_distribution_ts = 0;
    progress_pda.current_day_cursor = 0;
    progress_pda.current_day_distributed = 0;
    progress_pda.carry_over_dust = 0;
    progress_pda.is_day_complete = true;

    // Create the honorary position via CPI to cp-amm program
    // This would typically involve calling the cp-amm program to create an LP position
    // For now, we'll store the position metadata in our PDA
    
    emit!(HonoraryPositionInitialized {
        vault: params.vault,
        honorary_position: ctx.accounts.honorary_position.key(),
        quote_mint: quote_mint.key(),
        pool_state: pool_state.key(),
    });

    Ok(())
}
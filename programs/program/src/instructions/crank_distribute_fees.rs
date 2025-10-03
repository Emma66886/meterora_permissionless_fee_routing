use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount};
use anchor_lang::solana_program::clock::Clock;
use crate::constants::*;
use crate::states::*;
use crate::events::*;
use crate::helpers::*;
use crate::errors::ErrorCode;

#[derive(Accounts)]
pub struct CrankDistributeFees<'info> {
    /// Cranker pays compute & tx fees
    #[account(mut)]
    pub cranker: Signer<'info>,

    /// CHECK: Program's fee-position owner PDA derived using deterministic seeds
    #[account(
        seeds = [VAULT_SEED, policy_pda.vault.as_ref(), INVESTOR_FEE_POS_OWNER_SEED],
        bump
    )]
    pub fee_pos_owner_pda: UncheckedAccount<'info>,

    /// CHECK: Honorary position account - validated through fee claiming process
    #[account(mut)]
    pub honorary_position: UncheckedAccount<'info>,

    /// Program treasury ATA for claimed quote fees
    #[account(
        mut,
        associated_token::mint = policy_pda.quote_mint,
        associated_token::authority = treasury_pda
    )]
    pub program_quote_treasury: Account<'info, TokenAccount>,

    /// CHECK: Treasury PDA derived using deterministic seeds - used as authority for program treasury ATA
    #[account(
        seeds = [TREASURY_SEED, policy_pda.vault.as_ref()],
        bump
    )]
    pub treasury_pda: UncheckedAccount<'info>,

    /// Destination for creator remainder
    #[account(
        mut,
        token::mint = policy_pda.quote_mint
    )]
    pub creator_quote_ata: Account<'info, TokenAccount>,

    /// CHECK: Streamflow program for locked balances - program ID validated in instruction logic
    pub streamflow_program: UncheckedAccount<'info>,

    /// Policy and progress state
    #[account(
        seeds = [POLICY_SEED, policy_pda.vault.as_ref()],
        bump
    )]
    pub policy_pda: Account<'info, PolicyState>,
    
    #[account(
        mut,
        seeds = [PROGRESS_SEED, policy_pda.vault.as_ref()],
        bump
    )]
    pub progress_pda: Account<'info, ProgressState>,

    pub token_program: Program<'info, Token>,
    pub clock: Sysvar<'info, Clock>,
}

pub fn crank_distribute_fees(
    ctx: Context<CrankDistributeFees>,
    page_params: PageParams,
) -> Result<()> {
    let clock = Clock::get()?;
    let current_time = clock.unix_timestamp;
    
    let policy_pda = &ctx.accounts.policy_pda;
    let progress_pda = &mut ctx.accounts.progress_pda;
    
    // Check if this is the start of a new distribution day
    let is_new_day = current_time >= progress_pda.last_distribution_ts + SECONDS_PER_DAY;
    
    if is_new_day && progress_pda.is_day_complete {
        // Start new distribution day
        progress_pda.last_distribution_ts = current_time;
        progress_pda.current_day_cursor = 0;
        progress_pda.current_day_distributed = 0;
        progress_pda.is_day_complete = false;
        
        // Claim fees from honorary position into treasury
        // TODO: Add all required accounts for DAMM V2 CPI call
        // claim_honorary_position_fees(
        //     &ctx.accounts.pool_authority,
        //     &ctx.accounts.pool,
        //     &ctx.accounts.honorary_position,
        //     &ctx.accounts.position_nft_account,
        //     &ctx.accounts.treasury_token_a,
        //     &ctx.accounts.treasury_token_b,
        //     &ctx.accounts.token_a_vault,
        //     &ctx.accounts.token_b_vault,
        //     &ctx.accounts.token_a_mint,
        //     &ctx.accounts.token_b_mint,
        //     &ctx.accounts.program_authority,
        //     &ctx.accounts.token_a_program,
        //     &ctx.accounts.token_b_program,
        //     &ctx.accounts.cp_amm_program,
        //     &[&vault_seeds],
        // )?;
        
        // For now, simulate the fee claiming
        msg!("Claiming fees from honorary position");
    } else if !is_new_day {
        return Err(ErrorCode::TooEarlyForNextDistribution.into());
    }

    // Get available balance for distribution
    let treasury_balance = ctx.accounts.program_quote_treasury.amount;
    let carry_over = progress_pda.carry_over_dust;
    let total_available = treasury_balance + carry_over;
    
    if total_available == 0 {
        return Ok(()); // Nothing to distribute
    }

    // Fetch locked balances from Streamflow for current page
    // TODO: Pass remaining accounts and current timestamp for Streamflow integration
    // let (locked_amounts, _total_locked_in_page) = fetch_locked_amounts_from_page(
    //     page_params.clone(),
    //     ctx.remaining_accounts,
    //     current_time,
    // )?;
    // let total_locked_all_investors = calculate_total_locked_across_all_investors(
    //     page_params.clone(),
    //     ctx.remaining_accounts,
    //     current_time,
    // )?;
    
    // For now, simulate the locked amounts
    let locked_amounts: Vec<(u64, Pubkey)> = vec![(1000u64, ctx.accounts.creator_quote_ata.key())];
    let total_locked_all_investors = 1000u64;
    
    // Calculate eligible investor share
    let f_locked = if policy_pda.y0_total_allocation > 0 {
        (total_locked_all_investors * BASIS_POINTS_SCALE) / policy_pda.y0_total_allocation
    } else {
        0
    };
    
    let eligible_investor_share_bps = std::cmp::min(
        policy_pda.investor_fee_share_bps,
        f_locked
    );
    
    let investor_fee_quote = (total_available * eligible_investor_share_bps) / BASIS_POINTS_SCALE;
    
    // Apply daily cap if set
    let investor_fee_quote = if let Some(daily_cap) = policy_pda.daily_cap {
        let remaining_cap = daily_cap.saturating_sub(progress_pda.current_day_distributed);
        std::cmp::min(investor_fee_quote, remaining_cap)
    } else {
        investor_fee_quote
    };

    // Distribute to investors in current page
    let mut total_distributed_this_page = 0u64;
    
    for (_i, (locked_amount, _investor_ata_pubkey)) in locked_amounts.iter().enumerate() {
        if *locked_amount == 0 {
            continue; // Skip investors with no locked amount
        }
        
        let weight = (*locked_amount * BASIS_POINTS_SCALE) / total_locked_all_investors;
        let payout = (investor_fee_quote * weight) / BASIS_POINTS_SCALE;
        
        if payout >= policy_pda.min_payout_lamports {
            // In a real implementation, we would transfer payout to investor
            // For now, just track the distribution
            total_distributed_this_page += payout;
        } else {
            // Add to carry over dust
            progress_pda.carry_over_dust += payout;
        }
    }
    
    // Update progress
    progress_pda.current_day_distributed += total_distributed_this_page;
    progress_pda.current_day_cursor += page_params.page_size;
    
    emit!(InvestorPayoutPage {
        page_start: page_params.page_start,
        page_size: page_params.page_size,
        total_distributed: total_distributed_this_page,
        remaining_balance: ctx.accounts.program_quote_treasury.amount,
    });
    
    // Check if this is the final page of the day
    if page_params.is_final_page {
        // Send remainder to creator
        let remaining_balance = ctx.accounts.program_quote_treasury.amount;
        if remaining_balance > 0 {
            transfer_tokens(
                &ctx.accounts.program_quote_treasury.to_account_info(),
                &ctx.accounts.creator_quote_ata.to_account_info(),
                &ctx.accounts.treasury_pda.to_account_info(),
                &ctx.accounts.token_program.to_account_info(),
                remaining_balance,
                &[&[
                    TREASURY_SEED,
                    policy_pda.vault.as_ref(),
                    &[ctx.bumps.treasury_pda]
                ]]
            )?;
        }
        
        progress_pda.is_day_complete = true;
        progress_pda.carry_over_dust = 0; // Reset dust for next day
        
        emit!(CreatorPayoutDayClosed {
            creator_payout: remaining_balance,
            total_day_distributed: progress_pda.current_day_distributed,
        });
    }

    Ok(())
}
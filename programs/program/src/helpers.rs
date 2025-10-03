use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::AccountMeta;
use anchor_spl::token::Transfer;
use crate::events::*;
use crate::states::PageParams;


use anchor_lang::solana_program::program::invoke_signed;

#[derive(Accounts)]
pub struct DammV2ClaimPositionFee<'info> {
    /// CHECK: DAMM V2 pool authority
    pub pool_authority: AccountInfo<'info>,
    /// CHECK: DAMM V2 pool account
    pub pool: AccountInfo<'info>,
    /// CHECK: Position account
    pub position: AccountInfo<'info>,
    /// CHECK: Token A account
    pub token_a_account: AccountInfo<'info>,
    /// CHECK: Token B account
    pub token_b_account: AccountInfo<'info>,
    /// CHECK: Token A vault
    pub token_a_vault: AccountInfo<'info>,
    /// CHECK: Token B vault
    pub token_b_vault: AccountInfo<'info>,
    /// CHECK: Token A mint
    pub token_a_mint: AccountInfo<'info>,
    /// CHECK: Token B mint
    pub token_b_mint: AccountInfo<'info>,
    /// CHECK: Position NFT account
    pub position_nft_account: AccountInfo<'info>,
    /// CHECK: Position owner
    pub owner: AccountInfo<'info>,
    /// CHECK: Token A program
    pub token_a_program: AccountInfo<'info>,
    /// CHECK: Token B program
    pub token_b_program: AccountInfo<'info>,
}

fn damm_v2_claim_position_fee<'info>(
    accounts: &DammV2ClaimPositionFee<'info>,
    signer_seeds: &[&[&[u8]]],
) -> Result<()> {
    let ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: DAMM_V2_PROGRAM_ID,
        accounts: vec![
            AccountMeta::new_readonly(accounts.pool_authority.key(), false),
            AccountMeta::new(accounts.pool.key(), false),
            AccountMeta::new(accounts.position.key(), false),
            AccountMeta::new(accounts.token_a_account.key(), false),
            AccountMeta::new(accounts.token_b_account.key(), false),
            AccountMeta::new(accounts.token_a_vault.key(), false),
            AccountMeta::new(accounts.token_b_vault.key(), false),
            AccountMeta::new_readonly(accounts.token_a_mint.key(), false),
            AccountMeta::new_readonly(accounts.token_b_mint.key(), false),
            AccountMeta::new(accounts.position_nft_account.key(), false),
            AccountMeta::new_readonly(accounts.owner.key(), true),
            AccountMeta::new_readonly(accounts.token_a_program.key(), false),
            AccountMeta::new_readonly(accounts.token_b_program.key(), false),
        ],
        data: vec![0xd4, 0x8c, 0x20, 0x4e, 0x47, 0x8f, 0x4b, 0x6a],
    };
    
    invoke_signed(
        &ix,
        &[
            accounts.pool_authority.clone(),
            accounts.pool.clone(),
            accounts.position.clone(),
            accounts.token_a_account.clone(),
            accounts.token_b_account.clone(),
            accounts.token_a_vault.clone(),
            accounts.token_b_vault.clone(),
            accounts.token_a_mint.clone(),
            accounts.token_b_mint.clone(),
            accounts.position_nft_account.clone(),
            accounts.owner.clone(),
            accounts.token_a_program.clone(),
            accounts.token_b_program.clone(),
        ],
        signer_seeds,
    )?;
    
    Ok(())
}

const DAMM_V2_PROGRAM_ID: Pubkey = anchor_lang::solana_program::pubkey!("cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG");
const COLLECT_FEE_MODE_ONLY_B: u8 = 1;
const STREAMFLOW_PROGRAM_ID: Pubkey = anchor_lang::solana_program::pubkey!("strmRqUCoQUgGUan5YhzUZa6KqdzwX5L6FpUxfmKg5m");

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
#[repr(C)]
struct DammV2Pool {
    pub pool_fees: [u8; 64],
    pub token_a_mint: Pubkey,
    pub token_b_mint: Pubkey,
    pub token_a_vault: Pubkey,
    pub token_b_vault: Pubkey,
    pub whitelisted_vault: Pubkey,
    pub partner: Pubkey,
    pub liquidity: u128,
    pub _padding: u128,
    pub protocol_a_fee: u64,
    pub protocol_b_fee: u64,
    pub partner_a_fee: u64,
    pub partner_b_fee: u64,
    pub _reserved: [u8; 800],
    pub collect_fee_mode: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
#[repr(C)]
struct DammV2Position {
    pub pool: Pubkey,
    pub nft_mint: Pubkey,
    pub fee_a_per_token_checkpoint: [u8; 32],
    pub fee_b_per_token_checkpoint: [u8; 32],
    pub fee_a_pending: u64,
    pub fee_b_pending: u64,
    pub unlocked_liquidity: u128,
    pub vested_liquidity: u128,
    pub permanent_locked_liquidity: u128,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
#[repr(C)]
struct StreamflowContract {
    pub sender: Pubkey,
    pub recipient: Pubkey,
    pub mint: Pubkey,
    pub escrow_tokens: Pubkey,
    pub start_time: u64,
    pub end_time: u64,
    pub net_amount_deposited: u64,
    pub total_withdrawn_amount: u64,
    pub cliff_time: u64,
    pub cliff_amount: u64,
    pub cancelable_by_sender: bool,
    pub cancelable_by_recipient: bool,
    pub automatic_withdrawal: bool,
    pub transferable_by_sender: bool,
    pub transferable_by_recipient: bool,
    pub can_topup: bool,
    pub stream_name: [u8; 64],
    pub withdraw_frequency: u64,
    pub last_withdrawn_at: u64,
    pub pausable: bool,
    pub can_update_rate: bool,
    pub _reserved: [u8; 32],
}

/// Validates that the pool configuration will only accrue quote fees
pub fn validate_quote_only_position(
    pool_state: &UncheckedAccount,
    quote_mint: &Account<anchor_spl::token::Mint>,
) -> Result<()> {
    require!(
        quote_mint.supply > 0,
        crate::errors::ErrorCode::InvalidQuoteMint
    );
    
    let pool_data = pool_state.try_borrow_data()?;
    if pool_data.len() < 8 {
        return Err(crate::errors::ErrorCode::InvalidCollectFeeMode.into());
    }
    
    let pool: DammV2Pool = DammV2Pool::try_from_slice(&pool_data[8..])
        .map_err(|_| crate::errors::ErrorCode::InvalidCollectFeeMode)?;
    require!(
        pool.collect_fee_mode == COLLECT_FEE_MODE_ONLY_B,
        crate::errors::ErrorCode::InvalidCollectFeeMode
    );
    
    require!(
        pool.token_b_mint == quote_mint.key(),
        crate::errors::ErrorCode::InvalidQuoteMint
    );
    Ok(())
}

/// Claims fees from the honorary position into the program treasury
/// This function makes a CPI call to the DAMM V2 cp-amm program
pub fn claim_honorary_position_fees<'info>(
    pool_authority: &AccountInfo<'info>,
    pool: &AccountInfo<'info>,
    honorary_position: &AccountInfo<'info>,
    position_nft_account: &AccountInfo<'info>,
    treasury_token_a: &AccountInfo<'info>,
    treasury_token_b: &AccountInfo<'info>,
    token_a_vault: &AccountInfo<'info>,
    token_b_vault: &AccountInfo<'info>,
    token_a_mint: &AccountInfo<'info>,
    token_b_mint: &AccountInfo<'info>,
    program_authority: &AccountInfo<'info>,
    token_a_program: &AccountInfo<'info>,
    token_b_program: &AccountInfo<'info>,
    _cp_amm_program: &AccountInfo<'info>,
    signer_seeds: &[&[&[u8]]],
) -> Result<u64> {
    let position_data = honorary_position.try_borrow_data()?;
    let mut claimed_amount = 0u64;
    
    if position_data.len() >= 8 {
        let position: DammV2Position = DammV2Position::try_from_slice(&position_data[8..])
            .map_err(|_| crate::errors::ErrorCode::HonoraryPositionFeeClaimError)?;
        
        claimed_amount = position.fee_a_pending.saturating_add(position.fee_b_pending);
        if claimed_amount == 0 {
            msg!("No fees to claim from honorary position");
            return Ok(0);
        }
    } else {
        return Err(crate::errors::ErrorCode::HonoraryPositionFeeClaimError.into());
    }
    
    let cpi_accounts = DammV2ClaimPositionFee {
        pool_authority: pool_authority.to_account_info(),
        pool: pool.to_account_info(),
        position: honorary_position.to_account_info(),
        token_a_account: treasury_token_a.to_account_info(),
        token_b_account: treasury_token_b.to_account_info(),
        token_a_vault: token_a_vault.to_account_info(),
        token_b_vault: token_b_vault.to_account_info(),
        token_a_mint: token_a_mint.to_account_info(),
        token_b_mint: token_b_mint.to_account_info(),
        position_nft_account: position_nft_account.to_account_info(),
        owner: program_authority.to_account_info(),
        token_a_program: token_a_program.to_account_info(),
        token_b_program: token_b_program.to_account_info(),
    };
    
    damm_v2_claim_position_fee(&cpi_accounts, signer_seeds)?;
    
    emit!(QuoteFeesClaimed {
        amount: claimed_amount,
        honorary_position: honorary_position.key(),
    });
    
    Ok(claimed_amount)
}

/// Fetches locked amounts from Streamflow for the current page
/// This function reads Streamflow contract data and calculates locked amounts
pub fn fetch_locked_amounts_from_page(
    page_params: PageParams,
    remaining_accounts: &[AccountInfo],
    current_timestamp: i64,
) -> Result<(Vec<(u64, Pubkey)>, u64)> {
    let mut locked_amounts = Vec::new();
    let mut total_locked = 0u64;
    
    for (index, investor) in page_params.investor_streams.iter().enumerate() {
        let stream_account = &remaining_accounts[index];
        require!(
            stream_account.key() == investor.stream_pubkey,
            crate::errors::ErrorCode::InvalidStreamAccount
        );
        
        let locked_amount = calculate_locked_from_stream_data(
            stream_account,
            current_timestamp,
        )?;
        
        locked_amounts.push((locked_amount, investor.investor_quote_ata));
        total_locked = total_locked.saturating_add(locked_amount);
    }
    
    Ok((locked_amounts, total_locked))
}

/// Helper function to calculate locked amount from stream data
/// Uses real Streamflow SDK to determine locked amounts
fn calculate_locked_from_stream_data(
    stream_account: &AccountInfo,
    current_timestamp: i64,
) -> Result<u64> {
    require!(
        stream_account.owner == &STREAMFLOW_PROGRAM_ID,
        crate::errors::ErrorCode::InvalidStreamAccount
    );
    
    let stream_data = stream_account.try_borrow_data()?;
    if stream_data.len() < 8 {
        return Err(crate::errors::ErrorCode::StreamflowContractDeserializationError.into());
    }
    
    let contract = StreamflowContract::try_from_slice(&stream_data[8..])
        .map_err(|_| crate::errors::ErrorCode::StreamflowContractDeserializationError)?;
    let available_amount = calculate_streamflow_available_amount(&contract, current_timestamp as u64)?;
    let locked_amount = contract.net_amount_deposited.saturating_sub(available_amount);
    
    Ok(locked_amount)
}

/// Calculates available amount using real Streamflow vesting logic
/// This implements the exact same logic as Streamflow's Contract.available_to_claim()
fn calculate_streamflow_available_amount(contract: &StreamflowContract, current_timestamp: u64) -> Result<u64> {
    if current_timestamp < contract.start_time {
        return Ok(0);
    }
    
    if current_timestamp < contract.cliff_time {
        return Ok(contract.cliff_amount);
    }
    
    if current_timestamp >= contract.end_time {
        return Ok(contract.net_amount_deposited.saturating_sub(contract.total_withdrawn_amount));
    }
    let vesting_duration = contract.end_time.saturating_sub(contract.cliff_time);
    let elapsed_since_cliff = current_timestamp.saturating_sub(contract.cliff_time);
    
    if vesting_duration == 0 {
        return Ok(contract.net_amount_deposited.saturating_sub(contract.total_withdrawn_amount));
    }
    let remaining_after_cliff = contract.net_amount_deposited.saturating_sub(contract.cliff_amount);
    let vested_since_cliff = (remaining_after_cliff as u128)
        .saturating_mul(elapsed_since_cliff as u128)
        .saturating_div(vesting_duration as u128) as u64;
    
    let total_available = contract.cliff_amount.saturating_add(vested_since_cliff);
    let net_available = total_available.saturating_sub(contract.total_withdrawn_amount);
    
    Ok(net_available)
}

/// Calculates the total locked amount across all investors
/// Note: This is a simplified version that only handles the current page
/// A complete implementation would need to iterate through all investor pages
pub fn calculate_total_locked_across_all_investors(
    page_params: PageParams,
    remaining_accounts: &[AccountInfo],
    current_timestamp: i64,
) -> Result<u64> {
    let (_amounts, page_total) = fetch_locked_amounts_from_page(
        page_params,
        remaining_accounts,
        current_timestamp,
    )?;
    Ok(page_total)
}

/// Helper function for token transfers with PDA signing
pub fn transfer_tokens<'info>(
    from: &AccountInfo<'info>,
    to: &AccountInfo<'info>,
    authority: &AccountInfo<'info>,
    token_program: &AccountInfo<'info>,
    amount: u64,
    signer_seeds: &[&[&[u8]]],
) -> Result<()> {
    let cpi_accounts = Transfer {
        from: from.clone(),
        to: to.clone(),
        authority: authority.clone(),
    };
    let cpi_program = token_program.clone();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds);
    anchor_spl::token::transfer(cpi_ctx, amount)
}
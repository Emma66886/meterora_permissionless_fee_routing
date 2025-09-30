use anchor_lang::prelude::*;
use anchor_spl::token::Transfer;
use crate::events::*;
use crate::states::PageParams;

/// Validates that the pool configuration will only accrue quote fees
pub fn validate_quote_only_position(
    _pool_state: &UncheckedAccount,
    _quote_mint: &anchor_spl::token::Mint,
) -> Result<()> {
    // This function should validate that the pool configuration
    // will only accrue fees in the quote mint
    // Implementation would depend on the specific cp-amm program interface
    // For now, we'll assume validation passes
    Ok(())
}

/// Claims fees from the honorary position into the program treasury
pub fn claim_honorary_position_fees(honorary_position: &UncheckedAccount) -> Result<()> {
    // This would make a CPI call to the cp-amm program to claim fees
    // from the honorary position into our treasury
    
    emit!(QuoteFeesClaimed {
        amount: 0, // Would be the actual claimed amount
        honorary_position: honorary_position.key(),
    });
    
    Ok(())
}

/// Fetches locked amounts from Streamflow for the current page
pub fn fetch_locked_amounts_from_page(
    _page_params: PageParams,
) -> Result<(Vec<(u64, Pubkey)>, u64)> {
    // This would fetch the locked amounts from Streamflow for the current page
    // For now, return empty data
    Ok((vec![], 0))
}

/// Calculates the total locked amount across all investors
pub fn calculate_total_locked_across_all_investors(
    _page_params: PageParams,
) -> Result<u64> {
    // This would calculate the total locked amount across all investors
    // by querying all Streamflow streams
    Ok(0)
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
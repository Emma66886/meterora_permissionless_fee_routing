use anchor_lang::prelude::*;
use crate::constants::*;
use crate::states::*;

#[derive(Accounts)]
#[instruction(vault: Pubkey)]
pub struct InitializeVaultPdas<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        space = 8 + std::mem::size_of::<PolicyState>(),
        seeds = [POLICY_SEED, vault.as_ref()],
        bump
    )]
    pub policy_pda: Account<'info, PolicyState>,

    #[account(
        init,
        payer = payer,
        space = 8 + std::mem::size_of::<ProgressState>(),
        seeds = [PROGRESS_SEED, vault.as_ref()],
        bump
    )]
    pub progress_pda: Account<'info, ProgressState>,

    pub system_program: Program<'info, System>,
}

pub fn initialize_vault_pdas(
    ctx: Context<InitializeVaultPdas>,
    vault: Pubkey,
) -> Result<()> {
    let policy_pda = &mut ctx.accounts.policy_pda;
    let progress_pda = &mut ctx.accounts.progress_pda;
    
    // Initialize with default values - will be set properly in initialize_honorary_position
    policy_pda.vault = vault;
    progress_pda.last_distribution_ts = 0;
    progress_pda.is_day_complete = true;
    
    Ok(())
}
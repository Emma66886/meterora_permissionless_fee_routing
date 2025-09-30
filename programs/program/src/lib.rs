use anchor_lang::prelude::*;

declare_id!("9yyXVXKAAcepMrhGqZJVH3HzcJJtomAk8gjg9YbYHCLo");

// Module declarations
pub mod constants;
pub mod errors;
pub mod helpers;
pub mod events;
pub mod states;
pub mod instructions;

// Re-exports for convenience
pub use constants::*;
pub use helpers::*;
pub use events::*;
pub use states::*;
pub use instructions::*;

#[program]
pub mod meteora_permissionless_fee_routing {
    use super::*;

    /// Initialize the honorary fee position that will accrue quote-only fees
    pub fn initialize_honorary_position(
        ctx: Context<InitializeHonoraryPosition>,
        params: InitHonoraryParams,
    ) -> Result<()> {
        instructions::initialize_honorary_position::initialize_honorary_position(ctx, params)
    }

    /// Initialize policy and progress PDAs for a vault
    pub fn initialize_vault_pdas(
        ctx: Context<InitializeVaultPdas>,
        vault: Pubkey,
    ) -> Result<()> {
        instructions::initialize_vault_pdas::initialize_vault_pdas(ctx, vault)
    }

    /// Crank the daily fee distribution to investors
    pub fn crank_distribute_fees(
        ctx: Context<CrankDistributeFees>,
        page_params: PageParams,
    ) -> Result<()> {
        instructions::crank_distribute_fees::crank_distribute_fees(ctx, page_params)
    }
}



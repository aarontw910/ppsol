#![allow(clippy::result_large_err)]

use anchor_lang::prelude::*;

mod constants;
mod errors;
mod instructions;
mod state;
mod utils;

// Set the correct key here
declare_id!("65SZGF88XGA5FoWquSQBgEVkHBSrMZ9Po7BwgnYte1Bf");

#[program]
pub mod pumpfun {
    pub use super::instructions::*;
    use super::*;

    pub fn change_admin(
        ctx: Context<ChangeAdmin>, 
        admin: Pubkey
    ) -> Result<()> {
        instructions::change_admin(ctx, admin)
    }

    pub fn change_settings(
        ctx: Context<ChangeSettings>, 
        vault: Pubkey, 
        dev: Pubkey, 
        fee_x_10000: u16,
        dev_fee_x_10000: u16,
        launch_sol_threshold: u64,
        default_virtual_sol: u16,
    ) -> Result<()> {
        instructions::change_settings(
            ctx, 
            vault, 
            dev, 
            fee_x_10000, 
            dev_fee_x_10000, 
            launch_sol_threshold,
            default_virtual_sol
        )
    }

    pub fn initialize(
        ctx: Context<Initialize>, 
        vault: Pubkey, 
        dev: Pubkey, 
        fee_x_10000: u16,
        dev_fee_x_10000: u16,
        launch_sol_threshold: u64,
        default_virtual_sol: u16,
    ) -> Result<()> {
        instructions::initialize(
            ctx, 
            vault, 
            dev, 
            fee_x_10000, 
            dev_fee_x_10000, 
            launch_sol_threshold,
            default_virtual_sol
        )
    }

    pub fn create_token_pool(
        ctx: Context<CreateTokenPool>, 
        // id: u64,
        id: String,
        name: String,
        symbol: String,
        uri: String,
        token_amount: u64
    ) -> Result<()> {
        instructions::create_token_pool(ctx, id, name, symbol, uri, token_amount)
    }

    pub fn swap_exact_sols_for_tokens<'info>(
        ctx: Context<'_, '_, '_, 'info, SwapExactSolsForTokens<'info>>,
        input_amount: u64,
        min_output_amount: u64,
    ) -> Result<()> {
        instructions::swap_exact_sols_for_tokens(ctx, input_amount, min_output_amount)
    }

    pub fn swap_exact_tokens_for_sols(
        ctx: Context<SwapExactTokensForSols>,
        input_amount: u64,
        min_output_amount: u64,
    ) -> Result<()> {
        instructions::swap_exact_tokens_for_sols(ctx, input_amount, min_output_amount)
    }

    pub fn withdraw_sols_tokens(
        ctx: Context<WithdrawSolsTokens>
    ) -> Result<()> {
        instructions::withdraw_sols_tokens(ctx)
    }
}

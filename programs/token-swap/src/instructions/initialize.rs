use anchor_lang::prelude::*;

use crate::{
    constants::GLOBAL_CONFIG_SEED,
    state::VaultFeeInfo
};

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        space = 8 + VaultFeeInfo::INIT_SPACE,
        payer = payer,
        seeds = [
            GLOBAL_CONFIG_SEED,
        ],
        bump
    )]
    pub vault_fee_info: Account<'info, VaultFeeInfo>,
    pub system_program: Program<'info, System>,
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
    let vault_fee_info = &mut ctx.accounts.vault_fee_info;
    vault_fee_info.vault = vault;
    vault_fee_info.dev = dev;
    vault_fee_info.swap_fee_x_10000 = fee_x_10000;
    vault_fee_info.dev_swap_fee_x_10000 = dev_fee_x_10000;
    vault_fee_info.launch_sol_threshold = launch_sol_threshold;
    vault_fee_info.default_virtual_sol = default_virtual_sol;
    vault_fee_info.admin = ctx.accounts.payer.key();
    vault_fee_info.bump = ctx.bumps.vault_fee_info;

    Ok(())
}

use anchor_lang::prelude::*;

use crate::{
    constants::GLOBAL_CONFIG_SEED,
    state::VaultFeeInfo,
};

#[derive(Accounts)]
pub struct ChangeSettings<'info> {
    #[account(
        mut,
        address = vault_fee_info.admin
    )]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [
            GLOBAL_CONFIG_SEED,
        ],
        bump = vault_fee_info.bump,
    )]
    pub vault_fee_info: Box<Account<'info, VaultFeeInfo>>,

    pub system_program: Program<'info, System>,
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

    let vault_fee_info = &mut ctx.accounts.vault_fee_info;
    vault_fee_info.vault = vault;
    vault_fee_info.dev = dev;
    vault_fee_info.swap_fee_x_10000 = fee_x_10000;
    vault_fee_info.dev_swap_fee_x_10000 = dev_fee_x_10000;
    vault_fee_info.launch_sol_threshold = launch_sol_threshold;
    vault_fee_info.default_virtual_sol = default_virtual_sol;

    Ok(())
}

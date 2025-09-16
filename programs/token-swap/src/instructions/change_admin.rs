use anchor_lang::prelude::*;

use crate::{
    constants::GLOBAL_CONFIG_SEED,
    state::VaultFeeInfo
};

#[derive(Accounts)]
pub struct ChangeAdmin<'info> {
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

pub fn change_admin(
    ctx: Context<ChangeAdmin>, 
    admin: Pubkey
) -> Result<()> {
    ctx.accounts.vault_fee_info.admin = admin;

    Ok(())
}

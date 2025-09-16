use anchor_lang::prelude::*;
use crate::utils::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, Token, TokenAccount, Transfer},
};

use crate::{
    constants::*,
    state::*
};

pub fn withdraw_sols_tokens(
    ctx: Context<WithdrawSolsTokens>
) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let native_authority_bump = pool.pool_native_account_bump;

    let native_signer_seeds : [&[&[u8]]; 1] = [&[
        ctx.accounts.spl_token_mint.to_account_info().key.as_ref(),
        ctx.accounts.vault_fee_info.admin.as_ref(),
        POOL_NATIVE_ACCOUNT_SEED,
        &[native_authority_bump],
    ]];

    transfer_native_to_account(
        ctx.accounts.pool_native_account.to_account_info(),
        ctx.accounts.admin.to_account_info(),
        ctx.accounts.pool_native_account.lamports(),
        ctx.accounts.system_program.to_account_info(),
        Some(&native_signer_seeds)
    )?;

    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.pool_token_account.to_account_info(),
                to: ctx.accounts.admin_token_account.to_account_info(),
                authority: ctx.accounts.pool_native_account.to_account_info(),
            },
            &native_signer_seeds
        ),
        ctx.accounts.pool_token_account.amount,
    )?;

    msg!(
        "log_id: {}, cmmType: {}, from: {}, spl_token: {}, pool_id: {}", 
        pool.log_id,
        EVENT_END_POOL,
        *ctx.accounts.payer.key,
        ctx.accounts.spl_token_mint.key(),
        pool.id
    );
    pool.log_id = pool.log_id + 1;

    Ok(())
}

#[derive(Accounts)]
pub struct WithdrawSolsTokens<'info> {
    #[account(
        seeds = [
            // pool.id.as_ref(),
            // &pool.id.to_le_bytes(),
            pool.id.as_bytes(),
            CREATE_TOKEN_POOL_SEED
        ],
        bump = pool.spl_token_mint_bump,
        mint::decimals = 9
    )]
    pub spl_token_mint: Box<Account<'info, Mint>>,

    #[account(
        mut,
        seeds = [
            pool.admin.key().as_ref(),
            spl_token_mint.key().as_ref(),
            PUMP_POOL_SEED,
        ],
        bump = pool.bump,
    )]
    pub pool: Box<Account<'info, PumpPool>>,

    #[account(
        seeds = [
            GLOBAL_CONFIG_SEED,
        ],
        bump = vault_fee_info.bump,
    )]
    pub vault_fee_info: Box<Account<'info, VaultFeeInfo>>,

    /// CHECK: This account will be set when initialize
    #[account(
        mut,
        address = vault_fee_info.admin
    )]
    pub admin: AccountInfo<'info>,

    #[account(
        mut,
        associated_token::mint = spl_token_mint,
        associated_token::authority = pool_native_account,
    )]
    pub pool_token_account: Box<Account<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = spl_token_mint,
        associated_token::authority = admin,
    )]
    pub admin_token_account: Box<Account<'info, TokenAccount>>,

    /// CHECK: This account will be create when create swap pool
    #[account(
        mut,
        seeds=[
            spl_token_mint.key().as_ref(),
            // pool.admin.as_ref(),
            vault_fee_info.admin.as_ref(),
            POOL_NATIVE_ACCOUNT_SEED
        ],
        bump = pool.pool_native_account_bump
    )]
    pub pool_native_account: AccountInfo<'info>,
    
    #[account(
        mut,
        address = vault_fee_info.admin
    )]
    pub payer: Signer<'info>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>
}
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, Token, TokenAccount, Transfer},
};

use fixed::types::I64F64;
use crate::utils::*;
use anchor_lang::solana_program::native_token::LAMPORTS_PER_SOL;

use crate::{
    constants::*,
    errors::*,
    state::*
};

pub fn swap_exact_sols_for_tokens<'info>(
    ctx: Context<'_, '_, '_, 'info, SwapExactSolsForTokens<'info>>,
    input_amount: u64,
    min_output_amount: u64
) -> Result<()> {
    let input = input_amount;
    let pool = &mut ctx.accounts.pool;
    let vault_fee_info = &ctx.accounts.vault_fee_info;

    if ctx.accounts.pool_native_account.lamports() > vault_fee_info.launch_sol_threshold {
        return err!(CustomError::Ready2Launch);
    }

    let fee = input / 10000 * vault_fee_info.swap_fee_x_10000 as u64;
    let dev_fee = input / 10000 * vault_fee_info.dev_swap_fee_x_10000 as u64;
    let taxed_input = input - fee - dev_fee;

    let pool_token_account = &ctx.accounts.pool_token_account;
    let f_lamports_per = I64F64::from_num(LAMPORTS_PER_SOL);
    let f_pool_token_amount = I64F64::from_num(pool_token_account.amount) / f_lamports_per;
    let f_sol_amount = I64F64::from_num(pool.sol_amount) / f_lamports_per;
    let f_taxed_input = I64F64::from_num(taxed_input) / f_lamports_per;

    let output = f_taxed_input
        .checked_mul(f_pool_token_amount)
        .unwrap()
        .checked_div(
            f_sol_amount.checked_add(f_taxed_input)
            .unwrap()
        )
        .unwrap()
        .to_num::<u64>();

    if output < min_output_amount {
        return err!(CustomError::OutputTooSmall);
    }

    // Compute the invariant before the trade
    let invariant = f_pool_token_amount * f_sol_amount;

    let native_bump = pool.pool_native_account_bump;

    let native_signer_seeds : [&[&[u8]]; 1] = [&[
        ctx.accounts.spl_token_mint.to_account_info().key.as_ref(),
        ctx.accounts.vault_fee_info.admin.as_ref(),
        POOL_NATIVE_ACCOUNT_SEED,
        &[native_bump],
    ]];

    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: pool_token_account.to_account_info(),
                to: ctx.accounts.trader_token_account.to_account_info(),
                authority: ctx.accounts.pool_native_account.to_account_info(),
            },
            &native_signer_seeds,
        ),
        output * LAMPORTS_PER_SOL,
    )?;
    
    transfer_native_to_account(
        ctx.accounts.trader.to_account_info(),
        ctx.accounts.vault.to_account_info(),
        fee,
        ctx.accounts.system_program.to_account_info(),
        None
    )?;

    transfer_native_to_account(
        ctx.accounts.trader.to_account_info(),
        ctx.accounts.dev.to_account_info(),
        dev_fee,
        ctx.accounts.system_program.to_account_info(),
        None
    )?;

    transfer_native_to_account(
        ctx.accounts.trader.to_account_info(),
        ctx.accounts.pool_native_account.to_account_info(),
        taxed_input,
        ctx.accounts.system_program.to_account_info(),
        None
    )?;
    
    pool.sol_amount = pool.sol_amount + taxed_input;

    ctx.accounts.pool_token_account.reload()?;
    let new_invariant = (I64F64::from_num(ctx.accounts.pool_token_account.amount) / f_lamports_per)
        .checked_mul(I64F64::from_num(pool.sol_amount) / f_lamports_per)
        .unwrap();
    if invariant > new_invariant {
        return err!(CustomError::InvariantViolated);
    }

    msg!(
        "log_id: {}, cmmType: {}, from: {}, spl_token: {}, pool_id: {}, input_amount: {}, output_amount: {}, remain_token_amount: {}, remain_sol_amount: {}, direction: {}", 
        pool.log_id,
        EVENT_SWAP_TOKEN,
        *ctx.accounts.trader.key,
        ctx.accounts.spl_token_mint.key(),
        pool.id,
        I64F64::from_num(input_amount) / f_lamports_per,
        output,
        I64F64::from_num(ctx.accounts.pool_token_account.amount) / f_lamports_per,
        I64F64::from_num(ctx.accounts.pool_native_account.lamports()) / f_lamports_per,
        true
    );
    pool.log_id = pool.log_id + 1;

    if ctx.accounts.pool_native_account.lamports() >= vault_fee_info.launch_sol_threshold {
        msg!(
            "log_id: {}, cmmType: {}, from: {}, spl_token: {}, pool_id: {}, remain_token_amount: {}, remain_sol_amount: {}", 
            pool.log_id,
            EVENT_READY_2_LAUNCH,
            *ctx.accounts.trader.key,
            ctx.accounts.spl_token_mint.key(),
            pool.id,
            I64F64::from_num(ctx.accounts.pool_token_account.amount) / f_lamports_per,
            I64F64::from_num(ctx.accounts.pool_native_account.lamports()) / f_lamports_per + I64F64::from_num(vault_fee_info.default_virtual_sol)
        );
        pool.log_id = pool.log_id + 1;
    }

    Ok(())
}

#[derive(Accounts)]
pub struct SwapExactSolsForTokens<'info> {
    /// The account doing the swap
    #[account(mut)]
    pub trader: Signer<'info>,

    #[account(
        seeds = [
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
        address = vault_fee_info.vault
    )]
    pub vault: AccountInfo<'info>,

    /// CHECK: This account will be set when initialize
    #[account(
        mut,
        address = vault_fee_info.dev
    )]
    pub dev: AccountInfo<'info>,

    #[account(
        init_if_needed,
        payer = trader,
        associated_token::mint = spl_token_mint,
        associated_token::authority = trader,
    )]
    pub trader_token_account: Box<Account<'info, TokenAccount>>,

    #[account(
        mut,
        associated_token::mint = spl_token_mint,
        associated_token::authority = pool_native_account,
    )]
    pub pool_token_account: Box<Account<'info, TokenAccount>>,

    /// CHECK: This account will be create when create swap pool
    #[account(
        mut,
        seeds=[
            spl_token_mint.key().as_ref(),
            vault_fee_info.admin.as_ref(),
            POOL_NATIVE_ACCOUNT_SEED
        ],
        bump = pool.pool_native_account_bump
    )]
    pub pool_native_account: AccountInfo<'info>,

    pub rent: Sysvar<'info, Rent>, 
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

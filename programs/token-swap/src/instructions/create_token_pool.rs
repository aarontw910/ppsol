use anchor_lang::prelude::*;
use anchor_spl::token::spl_token::instruction::AuthorityType;
use anchor_lang::solana_program::native_token::LAMPORTS_PER_SOL;

use crate::{
    constants::*,
    state::*
};

use anchor_spl::{
    associated_token::AssociatedToken,
    metadata::{
        create_metadata_accounts_v3, mpl_token_metadata::types::DataV2,
        CreateMetadataAccountsV3, Metadata,
    },
    token::{self, mint_to, Mint, MintTo, Token, TokenAccount},
};
use fixed::types::I64F64;

#[derive(Accounts)]
#[instruction(id: String)]
pub struct CreateTokenPool<'info> {
    #[account(mut)]
    pub payer: Signer<'info>, 

    /// CHECK: Validate address by deriving pda
    #[account(
        mut,
        seeds = [b"metadata", token_metadata_program.key().as_ref(), spl_token_mint.key().as_ref()],
        bump,
        seeds::program = token_metadata_program.key(),
    )]
    pub metadata_account: UncheckedAccount<'info>,

    /// CHECK: This account will be create when create swap pool
    #[account(
        mut,
        seeds=[
            spl_token_mint.key().as_ref(),
            vault_fee_info.admin.as_ref(),
            POOL_NATIVE_ACCOUNT_SEED
        ],
        bump
    )]
    pub pool_native_account: AccountInfo<'info>,

    #[account(
        init,
        seeds = [
            // &id.to_le_bytes(),
            id.as_bytes(),
            CREATE_TOKEN_POOL_SEED
        ],
        bump,
        payer = payer,
        mint::decimals = 9,
        mint::authority = payer,
        mint::freeze_authority = payer
    )]
    pub spl_token_mint: Box<Account<'info, Mint>>,

    #[account(
        init,
        payer = payer,
        // space = PumpPool::LEN,
        space = 8 + PumpPool::INIT_SPACE,
        seeds = [
            payer.key().as_ref(),
            spl_token_mint.key().as_ref(),
            PUMP_POOL_SEED,
        ],
        bump,
    )]
    pub pool: Box<Account<'info, PumpPool>>,

    #[account(
        seeds = [
            GLOBAL_CONFIG_SEED,
        ],
        bump = vault_fee_info.bump,
    )]
    pub vault_fee_info: Box<Account<'info, VaultFeeInfo>>,

    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = spl_token_mint,
        associated_token::authority = pool_native_account,
    )]
    pub pool_token_account: Box<Account<'info, TokenAccount>>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>, 
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_metadata_program: Program<'info, Metadata>,
}

pub fn create_token_pool(
    ctx: Context<CreateTokenPool>, 
    id: String,
    name: String,
    symbol: String,
    uri: String,
    token_amount: u64
) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    pool.id = id;
    pool.admin = ctx.accounts.payer.key();
    pool.sol_amount = ctx.accounts.vault_fee_info.default_virtual_sol as u64 * LAMPORTS_PER_SOL;
    pool.bump = ctx.bumps.pool;
    pool.spl_token_mint_bump = ctx.bumps.spl_token_mint;
    pool.pool_native_account_bump = ctx.bumps.pool_native_account;

    mint_to(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.spl_token_mint.to_account_info(),
                to: ctx.accounts.pool_token_account.to_account_info(),
                authority: ctx.accounts.payer.to_account_info(),
            },
        ),
        token_amount * LAMPORTS_PER_SOL,
    )?;

    msg!(
        "log_id: {}, cmmType: {}, from: {}, spl_token: {}, name: {}, symbol: {}, pool_id: {}, pool: {}, token_amount: {}, sol_amount: {}", 
        pool.log_id,
        EVENT_CREATE_POOL,
        *ctx.accounts.payer.key,
        ctx.accounts.spl_token_mint.key(),
        name,
        symbol,
        &pool.id,
        pool.key(),
        token_amount,
        I64F64::from_num(pool.sol_amount) / I64F64::from_num(LAMPORTS_PER_SOL)
    );
    pool.log_id = pool.log_id + 1;

    // Cross Program Invocation (CPI)
    // Invoking the create_metadata_account_v3 instruction on the token metadata program
    create_metadata_accounts_v3(
        CpiContext::new(
            ctx.accounts.token_metadata_program.to_account_info(),
            CreateMetadataAccountsV3 {
                metadata: ctx.accounts.metadata_account.to_account_info(),
                mint: ctx.accounts.spl_token_mint.to_account_info(),
                mint_authority: ctx.accounts.payer.to_account_info(),
                update_authority: ctx.accounts.payer.to_account_info(),
                payer: ctx.accounts.payer.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
        ),
        DataV2 {
            name: name,
            symbol: symbol,
            uri: uri,
            seller_fee_basis_points: 0,
            creators: None,
            collection: None,
            uses: None,
        },
        false, // Is mutable
        true,  // Update authority is signer
        None,  // Collection details
    )?;
    
    token::set_authority(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            token::SetAuthority {
                current_authority: ctx.accounts.payer.to_account_info(),
                account_or_mint: ctx.accounts.spl_token_mint.to_account_info(),
            },
        ),
        AuthorityType::MintTokens,
        None,
    )?;
    token::set_authority(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            token::SetAuthority {
                current_authority: ctx.accounts.payer.to_account_info(),
                account_or_mint: ctx.accounts.spl_token_mint.to_account_info(),
            },
        ),
        AuthorityType::FreezeAccount,
        None,
    )?;

    let pool_native_account_bump = ctx.bumps.pool_native_account;
    let signers_seeds : [&[&[u8]]; 1] = [&[
        ctx.accounts.spl_token_mint.to_account_info().key.as_ref(),
        ctx.accounts.vault_fee_info.admin.as_ref(),
        // b"pool_native_account_seed".as_ref(),
        POOL_NATIVE_ACCOUNT_SEED,
        &[pool_native_account_bump],
    ]];
    
    let lamports = ctx.accounts.rent.minimum_balance(0);
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.payer.to_account_info().key,
            ctx.accounts.pool_native_account.to_account_info().key,
            lamports,
            0 as u64,
            ctx.accounts.system_program.to_account_info().key,
        ),
        &[
            ctx.accounts.payer.to_account_info(),
            ctx.accounts.pool_native_account.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &signers_seeds
    )?;

    Ok(())
}

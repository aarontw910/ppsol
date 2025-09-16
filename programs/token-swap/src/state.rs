use anchor_lang::prelude::*;

#[account]
// #[derive(Default)]
#[derive(InitSpace)]
pub struct PumpPool {
    /// The primary key of the AMM
    // pub id: u64, // 8
    #[max_len(12)]
    pub id: String, // 12

    /// Account that has admin authority over the AMM
    pub admin: Pubkey, // 32

    pub sol_amount: u64, // 8

    pub bump: u8, // 1

    pub spl_token_mint_bump: u8, // 1

    pub pool_native_account_bump: u8, // 1

    pub log_id: u64, // 8
}

#[account]
#[derive(InitSpace)]
pub struct VaultFeeInfo {
    pub vault: Pubkey, // 32

    pub dev: Pubkey, // 32

    pub admin: Pubkey, // 32

    pub swap_fee_x_10000: u16, // 2

    pub dev_swap_fee_x_10000: u16, // 2

    pub launch_sol_threshold: u64, // 8

    pub default_virtual_sol: u16, // 2

    pub bump: u8, // 1
}
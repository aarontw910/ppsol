use anchor_lang::prelude::*;

#[constant]
pub const CREATE_TOKEN_POOL_SEED: &[u8] = b"create_token_pool";

#[constant]
pub const PUMP_POOL_SEED: &[u8] = b"pool";

#[constant]
pub const GLOBAL_CONFIG_SEED: &[u8] = b"initialize";

#[constant]
pub const POOL_NATIVE_ACCOUNT_SEED: &[u8] = b"pool_native_account_seed";

#[constant]
pub const EVENT_CREATE_POOL: u16 = 1;
#[constant]
pub const EVENT_SWAP_TOKEN: u16 = 2;
#[constant]
pub const EVENT_READY_2_LAUNCH: u16 = 3;
#[constant]
pub const EVENT_END_POOL: u16 = 4;
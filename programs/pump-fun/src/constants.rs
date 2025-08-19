use anchor_lang::prelude::*;

#[constant]
pub const GLOBAL_STATE_SEED: &[u8] = b"global_state";

#[constant]
pub const TOKEN_LAUNCH_SEED: &[u8] = b"token_launch";

#[constant]
pub const BONDING_CURVE_SEED: &[u8] = b"bonding_curve";

#[constant]
pub const USER_POSITION_SEED: &[u8] = b"user_position";

#[constant]
pub const VAULT_SEED: &[u8] = b"vault";

pub const MAX_NAME_LENGTH: usize = 64;
pub const MAX_SYMBOL_LENGTH: usize = 16;
pub const MAX_URI_LENGTH: usize = 200;

pub const DEFAULT_TOTAL_SUPPLY: u64 = 1_000_000_000 * 1_000_000; // 1 billion tokens (6 decimals)
pub const DEFAULT_GRADUATION_THRESHOLD: u64 = 85_000_000_000; // 85 SOL
pub const DEFAULT_CREATION_FEE: u64 = 2_000_000; // 0.002 SOL
pub const DEFAULT_TRADING_FEE_BPS: u16 = 100; // 1%
pub const DEFAULT_GRADUATION_FEE_BPS: u16 = 100; // 1%

pub const VIRTUAL_SOL_RESERVES: u64 = 30_000_000_000; // 30 SOL
pub const VIRTUAL_TOKEN_RESERVES: u64 = 1_073_000_000 * 1_000_000; // 1.073 billion tokens

pub const INITIAL_LIQUIDITY_TOKEN_AMOUNT: u64 = 793_100_000 * 1_000_000; // 793.1 million tokens
pub const INITIAL_LIQUIDITY_SOL_AMOUNT: u64 = 85_000_000_000; // 85 SOL

pub const BASIS_POINTS_DENOMINATOR: u64 = 10_000;

pub const SOL_DECIMALS: u8 = 9;
pub const TOKEN_DECIMALS: u8 = 6;
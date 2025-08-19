use anchor_lang::prelude::*;

#[account]
pub struct TokenLaunch {
    pub creator: Pubkey,
    pub mint: Pubkey,
    pub metadata: Pubkey,
    pub bonding_curve: Pubkey,
    pub total_supply: u64,
    pub current_supply: u64,
    pub virtual_sol_reserves: u64,
    pub virtual_token_reserves: u64,
    pub real_sol_reserves: u64,
    pub real_token_reserves: u64,
    pub is_graduated: bool,
    pub creation_time: i64,
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub bump: u8,
}

impl TokenLaunch {
    pub const LEN: usize = 8 + // discriminator
        32 + // creator
        32 + // mint
        32 + // metadata
        32 + // bonding_curve
        8 + // total_supply
        8 + // current_supply
        8 + // virtual_sol_reserves
        8 + // virtual_token_reserves
        8 + // real_sol_reserves
        8 + // real_token_reserves
        1 + // is_graduated
        8 + // creation_time
        4 + 64 + // name (max 64 chars)
        4 + 16 + // symbol (max 16 chars)
        4 + 200 + // uri (max 200 chars)
        1; // bump
}

#[account]
pub struct BondingCurve {
    pub token_launch: Pubkey,
    pub total_supply: u64,
    pub sol_collected: u64,
    pub tokens_sold: u64,
    pub price_per_token: u64,
    pub graduation_threshold: u64,
    pub curve_type: CurveType,
    pub k_value: u64,
    pub bump: u8,
}

impl BondingCurve {
    pub const LEN: usize = 8 + // discriminator
        32 + // token_launch
        8 + // total_supply
        8 + // sol_collected
        8 + // tokens_sold
        8 + // price_per_token
        8 + // graduation_threshold
        1 + // curve_type
        8 + // k_value
        1; // bump
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum CurveType {
    Linear,
    Exponential,
    ConstantProduct,
}

#[account]
pub struct GlobalState {
    pub authority: Pubkey,
    pub fee_recipient: Pubkey,
    pub creation_fee: u64,
    pub trading_fee_bps: u16,
    pub graduation_fee_bps: u16,
    pub total_tokens_created: u64,
    pub total_tokens_graduated: u64,
    pub total_volume: u64,
    pub bump: u8,
}

impl GlobalState {
    pub const LEN: usize = 8 + // discriminator
        32 + // authority
        32 + // fee_recipient
        8 + // creation_fee
        2 + // trading_fee_bps
        2 + // graduation_fee_bps
        8 + // total_tokens_created
        8 + // total_tokens_graduated
        8 + // total_volume
        1; // bump
}

#[account]
pub struct UserPosition {
    pub user: Pubkey,
    pub token_launch: Pubkey,
    pub tokens_owned: u64,
    pub sol_invested: u64,
    pub average_price: u64,
    pub last_trade_time: i64,
    pub bump: u8,
}

impl UserPosition {
    pub const LEN: usize = 8 + // discriminator
        32 + // user
        32 + // token_launch
        8 + // tokens_owned
        8 + // sol_invested
        8 + // average_price
        8 + // last_trade_time
        1; // bump
}
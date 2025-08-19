use anchor_lang::prelude::*;

declare_id!("8bUvRcruXDxim9Y5639xiL1ExHo3MqpD1Ebh9fwE64v9");

pub mod instructions;
pub mod state;
pub mod error;
pub mod constants;
pub mod utils;

use instructions::*;
use state::*;
use error::*;

#[program]
pub mod pump_fun {
    use super::*;

    pub fn create_token(
        ctx: Context<CreateToken>,
        name: String,
        symbol: String,
        uri: String,
    ) -> Result<()> {
        instructions::create_token(ctx, name, symbol, uri)
    }

    pub fn buy_tokens(
        ctx: Context<BuyTokens>,
        sol_amount: u64,
        min_tokens_out: u64,
    ) -> Result<()> {
        instructions::buy_tokens(ctx, sol_amount, min_tokens_out)
    }

    pub fn sell_tokens(
        ctx: Context<SellTokens>,
        token_amount: u64,
        min_sol_out: u64,
    ) -> Result<()> {
        instructions::sell_tokens(ctx, token_amount, min_sol_out)
    }

    pub fn graduate_token(
        ctx: Context<GraduateToken>,
    ) -> Result<()> {
        instructions::graduate_token(ctx)
    }

    pub fn initialize_global_state(
        ctx: Context<InitializeGlobalState>,
        creation_fee: Option<u64>,
        trading_fee_bps: Option<u16>,
        graduation_fee_bps: Option<u16>,
    ) -> Result<()> {
        instructions::initialize_global_state(ctx, creation_fee, trading_fee_bps, graduation_fee_bps)
    }
}

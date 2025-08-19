use anchor_lang::prelude::*;

declare_id!("8bUvRcruXDxim9Y5639xiL1ExHo3MqpD1Ebh9fwE64v9");

mod tests;
mod test_utils;
mod integration_tests;
mod boundary_tests;
mod coverage_analysis;

#[program]
pub mod pump_fun {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("PumpFun program initialized");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

#[account]
pub struct GlobalState {
    pub authority: Pubkey,
    pub fee_recipient: Pubkey,
    pub creation_fee: u64,
    pub trading_fee_bps: u16,
    pub total_tokens_created: u64,
}

#[error_code]
pub enum PumpFunError {
    #[msg("Unauthorized access")]
    Unauthorized,
    #[msg("Invalid amount")]
    InvalidAmount,
}
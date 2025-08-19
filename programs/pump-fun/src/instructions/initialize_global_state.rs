use anchor_lang::prelude::*;
use crate::state::*;
use crate::constants::*;

#[derive(Accounts)]
pub struct InitializeGlobalState<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    
    #[account(
        init,
        payer = authority,
        space = GlobalState::LEN,
        seeds = [GLOBAL_STATE_SEED],
        bump
    )]
    pub global_state: Account<'info, GlobalState>,
    
    pub fee_recipient: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn initialize_global_state(
    ctx: Context<InitializeGlobalState>,
    creation_fee: Option<u64>,
    trading_fee_bps: Option<u16>,
    graduation_fee_bps: Option<u16>,
) -> Result<()> {
    let global_state = &mut ctx.accounts.global_state;
    
    global_state.authority = ctx.accounts.authority.key();
    global_state.fee_recipient = ctx.accounts.fee_recipient.key();
    global_state.creation_fee = creation_fee.unwrap_or(DEFAULT_CREATION_FEE);
    global_state.trading_fee_bps = trading_fee_bps.unwrap_or(DEFAULT_TRADING_FEE_BPS);
    global_state.graduation_fee_bps = graduation_fee_bps.unwrap_or(DEFAULT_GRADUATION_FEE_BPS);
    global_state.total_tokens_created = 0;
    global_state.total_tokens_graduated = 0;
    global_state.total_volume = 0;
    global_state.bump = ctx.bumps.global_state;
    
    msg!("Global state initialized successfully");
    
    Ok(())
}
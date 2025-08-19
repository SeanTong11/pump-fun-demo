use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use anchor_spl::associated_token::AssociatedToken;
use crate::state::*;
use crate::error::*;
use crate::constants::*;
use crate::utils::*;

#[derive(Accounts)]
pub struct SellTokens<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,
    
    #[account(
        mut,
        seeds = [TOKEN_LAUNCH_SEED, token_launch.mint.as_ref()],
        bump = token_launch.bump,
        constraint = !token_launch.is_graduated @ PumpFunError::TokenAlreadyGraduated
    )]
    pub token_launch: Account<'info, TokenLaunch>,
    
    #[account(
        mut,
        seeds = [BONDING_CURVE_SEED, token_launch.key().as_ref()],
        bump = bonding_curve.bump
    )]
    pub bonding_curve: Account<'info, BondingCurve>,
    
    #[account(
        seeds = [GLOBAL_STATE_SEED],
        bump = global_state.bump
    )]
    pub global_state: Account<'info, GlobalState>,
    
    #[account(
        mut,
        token::mint = token_launch.mint,
        token::authority = token_launch,
    )]
    pub token_vault: Account<'info, TokenAccount>,
    
    #[account(
        mut,
        token::mint = token_launch.mint,
        token::authority = seller,
        constraint = seller_token_account.amount >= token_amount @ PumpFunError::InsufficientTokenBalance
    )]
    pub seller_token_account: Account<'info, TokenAccount>,
    
    #[account(
        mut,
        seeds = [USER_POSITION_SEED, seller.key().as_ref(), token_launch.key().as_ref()],
        bump = user_position.bump,
        constraint = user_position.tokens_owned >= token_amount @ PumpFunError::InsufficientTokenBalance
    )]
    pub user_position: Account<'info, UserPosition>,
    
    /// CHECK: This account will provide the SOL payment
    #[account(mut)]
    pub sol_vault: AccountInfo<'info>,
    
    /// CHECK: Fee recipient from global state
    #[account(mut)]
    pub fee_recipient: AccountInfo<'info>,
    
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn sell_tokens(
    ctx: Context<SellTokens>,
    token_amount: u64,
    min_sol_out: u64,
) -> Result<()> {
    require!(token_amount > 0, PumpFunError::InvalidAmount);
    
    let token_launch = &mut ctx.accounts.token_launch;
    let bonding_curve = &mut ctx.accounts.bonding_curve;
    let global_state = &ctx.accounts.global_state;
    let user_position = &mut ctx.accounts.user_position;
    
    // 计算可得到的 SOL 数量
    let sol_out = BondingCurveCalculator::calculate_sell_price(
        token_launch.virtual_sol_reserves,
        token_launch.virtual_token_reserves,
        token_amount,
    )?;
    
    // 计算交易费用
    let (sol_after_fee, fee) = apply_fee(sol_out, global_state.trading_fee_bps)?;
    
    // 检查滑点保护
    require!(sol_after_fee >= min_sol_out, PumpFunError::SlippageExceeded);
    
    // 检查 SOL 库存是否足够
    require!(
        sol_out <= token_launch.real_sol_reserves,
        PumpFunError::InsufficientSolBalance
    );
    
    // 转移代币到 vault
    let cpi_accounts = Transfer {
        from: ctx.accounts.seller_token_account.to_account_info(),
        to: ctx.accounts.token_vault.to_account_info(),
        authority: ctx.accounts.seller.to_account_info(),
    };
    
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    
    token::transfer(cpi_ctx, token_amount)?;
    
    // 转移 SOL 给卖家（扣除费用）
    **ctx.accounts.sol_vault.try_borrow_mut_lamports()? = ctx.accounts.sol_vault.lamports()
        .checked_sub(sol_after_fee)
        .ok_or(PumpFunError::InsufficientSolBalance)?;
    
    **ctx.accounts.seller.try_borrow_mut_lamports()? = ctx.accounts.seller.lamports()
        .checked_add(sol_after_fee)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    // 转移交易费用
    if fee > 0 {
        **ctx.accounts.sol_vault.try_borrow_mut_lamports()? = ctx.accounts.sol_vault.lamports()
            .checked_sub(fee)
            .ok_or(PumpFunError::InsufficientSolBalance)?;
        
        **ctx.accounts.fee_recipient.try_borrow_mut_lamports()? = ctx.accounts.fee_recipient.lamports()
            .checked_add(fee)
            .ok_or(PumpFunError::MathematicalOverflow)?;
    }
    
    // 更新联合曲线状态
    token_launch.virtual_sol_reserves = token_launch.virtual_sol_reserves
        .checked_sub(sol_out)
        .ok_or(PumpFunError::MathematicalUnderflow)?;
    
    token_launch.virtual_token_reserves = token_launch.virtual_token_reserves
        .checked_add(token_amount)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    token_launch.real_sol_reserves = token_launch.real_sol_reserves
        .checked_sub(sol_out)
        .ok_or(PumpFunError::MathematicalUnderflow)?;
    
    token_launch.real_token_reserves = token_launch.real_token_reserves
        .checked_add(token_amount)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    token_launch.current_supply = token_launch.current_supply
        .checked_sub(token_amount)
        .ok_or(PumpFunError::MathematicalUnderflow)?;
    
    // 更新联合曲线数据
    bonding_curve.sol_collected = bonding_curve.sol_collected
        .checked_sub(sol_out)
        .ok_or(PumpFunError::MathematicalUnderflow)?;
    
    bonding_curve.tokens_sold = bonding_curve.tokens_sold
        .checked_sub(token_amount)
        .ok_or(PumpFunError::MathematicalUnderflow)?;
    
    bonding_curve.price_per_token = BondingCurveCalculator::calculate_current_price(
        token_launch.virtual_sol_reserves,
        token_launch.virtual_token_reserves,
    )?;
    
    // 更新用户持仓
    user_position.tokens_owned = user_position.tokens_owned
        .checked_sub(token_amount)
        .ok_or(PumpFunError::MathematicalUnderflow)?;
    
    // 按比例减少投资金额
    if user_position.tokens_owned == 0 {
        user_position.sol_invested = 0;
        user_position.average_price = 0;
    } else {
        let remaining_ratio = user_position.tokens_owned
            .checked_mul(1_000_000)
            .ok_or(PumpFunError::MathematicalOverflow)?
            .checked_div(user_position.tokens_owned.checked_add(token_amount).ok_or(PumpFunError::MathematicalOverflow)?)
            .ok_or(PumpFunError::DivisionByZero)?;
        
        user_position.sol_invested = user_position.sol_invested
            .checked_mul(remaining_ratio)
            .ok_or(PumpFunError::MathematicalOverflow)?
            .checked_div(1_000_000)
            .ok_or(PumpFunError::DivisionByZero)?;
    }
    
    user_position.last_trade_time = Clock::get()?.unix_timestamp;
    
    msg!(
        "Tokens sold: {} tokens for {} SOL (after fee)",
        token_amount,
        sol_after_fee
    );
    
    Ok(())
}
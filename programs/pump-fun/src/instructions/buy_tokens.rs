use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use anchor_spl::associated_token::AssociatedToken;
use crate::state::*;
use crate::error::*;
use crate::constants::*;
use crate::utils::*;

#[derive(Accounts)]
pub struct BuyTokens<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    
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
        init_if_needed,
        payer = buyer,
        associated_token::mint = token_launch.mint,
        associated_token::authority = buyer,
    )]
    pub buyer_token_account: Account<'info, TokenAccount>,
    
    #[account(
        init_if_needed,
        payer = buyer,
        space = UserPosition::LEN,
        seeds = [USER_POSITION_SEED, buyer.key().as_ref(), token_launch.key().as_ref()],
        bump
    )]
    pub user_position: Account<'info, UserPosition>,
    
    /// CHECK: This account will receive the SOL payment
    #[account(mut)]
    pub sol_vault: AccountInfo<'info>,
    
    /// CHECK: Fee recipient from global state
    #[account(mut)]
    pub fee_recipient: AccountInfo<'info>,
    
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn buy_tokens(
    ctx: Context<BuyTokens>,
    sol_amount: u64,
    min_tokens_out: u64,
) -> Result<()> {
    require!(sol_amount > 0, PumpFunError::InvalidAmount);
    
    let token_launch = &mut ctx.accounts.token_launch;
    let bonding_curve = &mut ctx.accounts.bonding_curve;
    let global_state = &ctx.accounts.global_state;
    let user_position = &mut ctx.accounts.user_position;
    
    // 计算交易费用
    let (sol_after_fee, fee) = apply_fee(sol_amount, global_state.trading_fee_bps)?;
    
    // 计算可购买的代币数量
    let tokens_to_buy = BondingCurveCalculator::calculate_tokens_from_sol(
        token_launch.virtual_sol_reserves,
        token_launch.virtual_token_reserves,
        sol_after_fee,
    )?;
    
    // 检查滑点保护
    require!(tokens_to_buy >= min_tokens_out, PumpFunError::SlippageExceeded);
    
    // 检查代币库存是否足够
    require!(
        tokens_to_buy <= token_launch.real_token_reserves,
        PumpFunError::InsufficientTokenBalance
    );
    
    // 转移 SOL 到系统（包括费用）
    let transfer_sol_instruction = anchor_lang::solana_program::system_instruction::transfer(
        &ctx.accounts.buyer.key(),
        &ctx.accounts.sol_vault.key(),
        sol_after_fee,
    );
    
    anchor_lang::solana_program::program::invoke(
        &transfer_sol_instruction,
        &[
            ctx.accounts.buyer.to_account_info(),
            ctx.accounts.sol_vault.to_account_info(),
        ],
    )?;
    
    // 转移交易费用
    if fee > 0 {
        let transfer_fee_instruction = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.buyer.key(),
            &global_state.fee_recipient,
            fee,
        );
        
        anchor_lang::solana_program::program::invoke(
            &transfer_fee_instruction,
            &[
                ctx.accounts.buyer.to_account_info(),
                ctx.accounts.fee_recipient.to_account_info(),
            ],
        )?;
    }
    
    // 转移代币给买家
    let cpi_accounts = Transfer {
        from: ctx.accounts.token_vault.to_account_info(),
        to: ctx.accounts.buyer_token_account.to_account_info(),
        authority: token_launch.to_account_info(),
    };
    
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    
    token::transfer(
        cpi_ctx.with_signer(&[&[
            TOKEN_LAUNCH_SEED,
            token_launch.mint.as_ref(),
            &[token_launch.bump],
        ]]),
        tokens_to_buy,
    )?;
    
    // 更新联合曲线状态
    token_launch.virtual_sol_reserves = token_launch.virtual_sol_reserves
        .checked_add(sol_after_fee)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    token_launch.virtual_token_reserves = token_launch.virtual_token_reserves
        .checked_sub(tokens_to_buy)
        .ok_or(PumpFunError::MathematicalUnderflow)?;
    
    token_launch.real_sol_reserves = token_launch.real_sol_reserves
        .checked_add(sol_after_fee)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    token_launch.real_token_reserves = token_launch.real_token_reserves
        .checked_sub(tokens_to_buy)
        .ok_or(PumpFunError::MathematicalUnderflow)?;
    
    token_launch.current_supply = token_launch.current_supply
        .checked_add(tokens_to_buy)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    // 更新联合曲线数据
    bonding_curve.sol_collected = bonding_curve.sol_collected
        .checked_add(sol_after_fee)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    bonding_curve.tokens_sold = bonding_curve.tokens_sold
        .checked_add(tokens_to_buy)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    bonding_curve.price_per_token = BondingCurveCalculator::calculate_current_price(
        token_launch.virtual_sol_reserves,
        token_launch.virtual_token_reserves,
    )?;
    
    // 更新或初始化用户持仓
    if user_position.user == Pubkey::default() {
        user_position.user = ctx.accounts.buyer.key();
        user_position.token_launch = token_launch.key();
        user_position.tokens_owned = tokens_to_buy;
        user_position.sol_invested = sol_amount;
        user_position.average_price = bonding_curve.price_per_token;
        user_position.bump = ctx.bumps.user_position;
    } else {
        // 更新平均价格
        let total_investment = user_position.sol_invested
            .checked_add(sol_amount)
            .ok_or(PumpFunError::MathematicalOverflow)?;
        
        let total_tokens = user_position.tokens_owned
            .checked_add(tokens_to_buy)
            .ok_or(PumpFunError::MathematicalOverflow)?;
        
        user_position.tokens_owned = total_tokens;
        user_position.sol_invested = total_investment;
        user_position.average_price = if total_tokens > 0 {
            total_investment.checked_mul(1_000_000)
                .ok_or(PumpFunError::MathematicalOverflow)?
                .checked_div(total_tokens)
                .ok_or(PumpFunError::DivisionByZero)?
        } else {
            0
        };
    }
    
    user_position.last_trade_time = Clock::get()?.unix_timestamp;
    
    msg!(
        "Tokens purchased: {} tokens for {} SOL (after fee)",
        tokens_to_buy,
        sol_after_fee
    );
    
    Ok(())
}
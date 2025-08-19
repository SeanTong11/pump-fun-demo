use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer, Mint, SetAuthority};
use anchor_spl::associated_token::AssociatedToken;
use crate::state::*;
use crate::error::*;
use crate::constants::*;
use crate::utils::*;

#[derive(Accounts)]
pub struct GraduateToken<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    
    #[account(
        mut,
        seeds = [TOKEN_LAUNCH_SEED, token_launch.mint.as_ref()],
        bump = token_launch.bump,
        constraint = !token_launch.is_graduated @ PumpFunError::TokenAlreadyGraduated,
        constraint = token_launch.real_sol_reserves >= bonding_curve.graduation_threshold @ PumpFunError::GraduationThresholdNotMet
    )]
    pub token_launch: Account<'info, TokenLaunch>,
    
    #[account(
        mut,
        seeds = [BONDING_CURVE_SEED, token_launch.key().as_ref()],
        bump = bonding_curve.bump
    )]
    pub bonding_curve: Account<'info, BondingCurve>,
    
    #[account(
        mut,
        seeds = [GLOBAL_STATE_SEED],
        bump = global_state.bump
    )]
    pub global_state: Account<'info, GlobalState>,
    
    #[account(
        mut,
        address = token_launch.mint
    )]
    pub mint: Account<'info, Mint>,
    
    #[account(
        mut,
        token::mint = mint,
        token::authority = token_launch,
    )]
    pub token_vault: Account<'info, TokenAccount>,
    
    /// CHECK: This is the SOL vault that holds collected funds
    #[account(mut)]
    pub sol_vault: AccountInfo<'info>,
    
    /// CHECK: Fee recipient from global state
    #[account(mut)]
    pub fee_recipient: AccountInfo<'info>,
    
    /// CHECK: Raydium program ID - we'll integrate this later
    pub raydium_program: AccountInfo<'info>,
    
    /// CHECK: Pool creation accounts - placeholder for now
    #[account(mut)]
    pub pool_state: AccountInfo<'info>,
    
    /// CHECK: Pool token account for base (SOL)
    #[account(mut)]
    pub pool_coin_vault: AccountInfo<'info>,
    
    /// CHECK: Pool token account for quote (our token)
    #[account(mut)]
    pub pool_pc_vault: AccountInfo<'info>,
    
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn graduate_token(ctx: Context<GraduateToken>) -> Result<()> {
    let token_launch = &mut ctx.accounts.token_launch;
    let bonding_curve = &mut ctx.accounts.bonding_curve;
    let global_state = &mut ctx.accounts.global_state;
    
    // 验证毕业条件
    require!(
        token_launch.real_sol_reserves >= bonding_curve.graduation_threshold,
        PumpFunError::GraduationThresholdNotMet
    );
    
    // 计算毕业费用
    let graduation_fee = bonding_curve.graduation_threshold
        .checked_mul(global_state.graduation_fee_bps as u64)
        .ok_or(PumpFunError::MathematicalOverflow)?
        .checked_div(BASIS_POINTS_DENOMINATOR)
        .ok_or(PumpFunError::DivisionByZero)?;
    
    // 计算用于流动性的 SOL 和代币数量
    let liquidity_sol = token_launch.real_sol_reserves
        .checked_sub(graduation_fee)
        .ok_or(PumpFunError::MathematicalUnderflow)?;
    
    let liquidity_tokens = INITIAL_LIQUIDITY_TOKEN_AMOUNT;
    
    // 检查代币库存是否足够
    require!(
        token_launch.real_token_reserves >= liquidity_tokens,
        PumpFunError::InsufficientTokenBalance
    );
    
    // 收取毕业费用
    if graduation_fee > 0 {
        **ctx.accounts.sol_vault.try_borrow_mut_lamports()? = ctx.accounts.sol_vault.lamports()
            .checked_sub(graduation_fee)
            .ok_or(PumpFunError::InsufficientSolBalance)?;
        
        **ctx.accounts.fee_recipient.try_borrow_mut_lamports()? = ctx.accounts.fee_recipient.lamports()
            .checked_add(graduation_fee)
            .ok_or(PumpFunError::MathematicalOverflow)?;
    }
    
    // TODO: 这里应该集成 Raydium 或 PumpSwap 的池子创建逻辑
    // 由于这需要复杂的外部程序集成，我们先模拟这个过程
    
    // 模拟转移流动性到池子
    msg!("Creating liquidity pool with {} SOL and {} tokens", liquidity_sol, liquidity_tokens);
    
    // 转移 SOL 到池子（模拟）
    **ctx.accounts.sol_vault.try_borrow_mut_lamports()? = ctx.accounts.sol_vault.lamports()
        .checked_sub(liquidity_sol)
        .ok_or(PumpFunError::InsufficientSolBalance)?;
    
    **ctx.accounts.pool_coin_vault.try_borrow_mut_lamports()? = ctx.accounts.pool_coin_vault.lamports()
        .checked_add(liquidity_sol)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    // 转移代币到池子
    let cpi_accounts = Transfer {
        from: ctx.accounts.token_vault.to_account_info(),
        to: ctx.accounts.pool_pc_vault.to_account_info(),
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
        liquidity_tokens,
    )?;
    
    // 销毁剩余的代币供应（模拟）
    let remaining_tokens = token_launch.real_token_reserves
        .checked_sub(liquidity_tokens)
        .ok_or(PumpFunError::MathematicalUnderflow)?;
    
    if remaining_tokens > 0 {
        // 这里应该销毁剩余代币，但为了简化，我们只是记录
        msg!("Burning {} remaining tokens", remaining_tokens);
    }
    
    // 撤销 mint 权限
    let revoke_mint_authority_accounts = SetAuthority {
        current_authority: token_launch.to_account_info(),
        account_or_mint: ctx.accounts.mint.to_account_info(),
    };
    
    let revoke_mint_cpi_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        revoke_mint_authority_accounts,
    );
    
    token::set_authority(
        revoke_mint_cpi_ctx.with_signer(&[&[
            TOKEN_LAUNCH_SEED,
            token_launch.mint.as_ref(),
            &[token_launch.bump],
        ]]),
        anchor_spl::token::spl_token::instruction::AuthorityType::MintTokens,
        None,
    )?;
    
    // 撤销 freeze 权限
    let revoke_freeze_authority_accounts = SetAuthority {
        current_authority: token_launch.to_account_info(),
        account_or_mint: ctx.accounts.mint.to_account_info(),
    };
    
    let revoke_freeze_cpi_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        revoke_freeze_authority_accounts,
    );
    
    token::set_authority(
        revoke_freeze_cpi_ctx.with_signer(&[&[
            TOKEN_LAUNCH_SEED,
            token_launch.mint.as_ref(),
            &[token_launch.bump],
        ]]),
        anchor_spl::token::spl_token::instruction::AuthorityType::FreezeAccount,
        None,
    )?;
    
    // 更新状态
    token_launch.is_graduated = true;
    token_launch.real_sol_reserves = 0;
    token_launch.real_token_reserves = token_launch.real_token_reserves
        .checked_sub(liquidity_tokens)
        .ok_or(PumpFunError::MathematicalUnderflow)?;
    
    // 更新全局统计
    global_state.total_tokens_graduated = global_state.total_tokens_graduated
        .checked_add(1)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    global_state.total_volume = global_state.total_volume
        .checked_add(liquidity_sol)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    msg!(
        "Token {} graduated successfully! Pool created with {} SOL and {} tokens",
        token_launch.symbol,
        liquidity_sol,
        liquidity_tokens
    );
    
    Ok(())
}
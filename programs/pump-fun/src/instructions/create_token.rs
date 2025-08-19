use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, MintTo};
use anchor_spl::associated_token::AssociatedToken;
use crate::state::*;
use crate::error::*;
use crate::constants::*;

#[derive(Accounts)]
#[instruction(name: String, symbol: String, uri: String)]
pub struct CreateToken<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    
    #[account(
        seeds = [GLOBAL_STATE_SEED],
        bump = global_state.bump
    )]
    pub global_state: Account<'info, GlobalState>,
    
    #[account(
        init,
        payer = creator,
        mint::decimals = TOKEN_DECIMALS,
        mint::authority = token_launch,
        mint::freeze_authority = token_launch,
    )]
    pub mint: Account<'info, Mint>,
    
    #[account(
        init,
        payer = creator,
        space = TokenLaunch::LEN,
        seeds = [TOKEN_LAUNCH_SEED, mint.key().as_ref()],
        bump
    )]
    pub token_launch: Account<'info, TokenLaunch>,
    
    #[account(
        init,
        payer = creator,
        space = BondingCurve::LEN,
        seeds = [BONDING_CURVE_SEED, token_launch.key().as_ref()],
        bump
    )]
    pub bonding_curve: Account<'info, BondingCurve>,
    
    #[account(
        init,
        payer = creator,
        associated_token::mint = mint,
        associated_token::authority = token_launch,
    )]
    pub token_vault: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn create_token(
    ctx: Context<CreateToken>,
    name: String,
    symbol: String,
    uri: String,
) -> Result<()> {
    // 验证输入参数
    require!(name.len() <= MAX_NAME_LENGTH, PumpFunError::NameTooLong);
    require!(symbol.len() <= MAX_SYMBOL_LENGTH, PumpFunError::SymbolTooLong);
    require!(uri.len() <= MAX_URI_LENGTH, PumpFunError::InvalidUri);
    require!(!name.is_empty() && !symbol.is_empty(), PumpFunError::InvalidAmount);

    let token_launch = &mut ctx.accounts.token_launch;
    let bonding_curve = &mut ctx.accounts.bonding_curve;
    let global_state = &mut ctx.accounts.global_state;
    
    // 收取创建费用
    let creation_fee = global_state.creation_fee;
    let fee_recipient = global_state.fee_recipient;
    
    if creation_fee > 0 {
        let transfer_instruction = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.creator.key(),
            &fee_recipient,
            creation_fee,
        );
        
        anchor_lang::solana_program::program::invoke(
            &transfer_instruction,
            &[
                ctx.accounts.creator.to_account_info(),
                ctx.accounts.global_state.to_account_info(),
            ],
        )?;
    }
    
    // 获取必要的密钥
    let bonding_curve_key = ctx.accounts.bonding_curve.key();
    let token_launch_key = ctx.accounts.token_launch.key();
    let mint_key = ctx.accounts.mint.key();
    let creator_key = ctx.accounts.creator.key();
    let token_launch_bump = ctx.bumps.token_launch;
    let bonding_curve_bump = ctx.bumps.bonding_curve;
    
    // 初始化 TokenLaunch 状态
    token_launch.creator = creator_key;
    token_launch.mint = mint_key;
    token_launch.metadata = Pubkey::default(); // 暂时设为默认值
    token_launch.bonding_curve = bonding_curve_key;
    token_launch.total_supply = DEFAULT_TOTAL_SUPPLY;
    token_launch.current_supply = 0;
    token_launch.virtual_sol_reserves = VIRTUAL_SOL_RESERVES;
    token_launch.virtual_token_reserves = VIRTUAL_TOKEN_RESERVES;
    token_launch.real_sol_reserves = 0;
    token_launch.real_token_reserves = DEFAULT_TOTAL_SUPPLY;
    token_launch.is_graduated = false;
    token_launch.creation_time = Clock::get()?.unix_timestamp;
    token_launch.name = name.clone();
    token_launch.symbol = symbol.clone();
    token_launch.uri = uri.clone();
    token_launch.bump = token_launch_bump;
    
    // 初始化 BondingCurve 状态
    bonding_curve.token_launch = token_launch_key;
    bonding_curve.total_supply = DEFAULT_TOTAL_SUPPLY;
    bonding_curve.sol_collected = 0;
    bonding_curve.tokens_sold = 0;
    bonding_curve.price_per_token = 0;
    bonding_curve.graduation_threshold = DEFAULT_GRADUATION_THRESHOLD;
    bonding_curve.curve_type = CurveType::ConstantProduct;
    bonding_curve.k_value = VIRTUAL_SOL_RESERVES
        .checked_mul(VIRTUAL_TOKEN_RESERVES)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    bonding_curve.bump = bonding_curve_bump;
    
    // 更新全局统计
    global_state.total_tokens_created = global_state.total_tokens_created
        .checked_add(1)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    // 铸造初始代币供应量到 vault
    let cpi_accounts = MintTo {
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.token_vault.to_account_info(),
        authority: ctx.accounts.token_launch.to_account_info(),
    };
    
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    
    token::mint_to(
        cpi_ctx.with_signer(&[&[
            TOKEN_LAUNCH_SEED,
            mint_key.as_ref(),
            &[token_launch_bump],
        ]]),
        DEFAULT_TOTAL_SUPPLY,
    )?;
    
    msg!("Token created successfully: {} ({})", name, symbol);
    
    Ok(())
}
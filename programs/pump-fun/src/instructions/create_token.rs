use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};
use anchor_spl::metadata::{
    create_metadata_accounts_v3, mpl_token_metadata::types::DataV2, CreateMetadataAccountsV3,
    Metadata,
};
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
        token::mint = mint,
        token::authority = token_launch,
    )]
    pub token_vault: Account<'info, TokenAccount>,
    
    /// CHECK: This account is checked by the metadata program
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,
    
    pub token_program: Program<'info, Token>,
    
    pub token_metadata_program: Program<'info, Metadata>,
    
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
    if global_state.creation_fee > 0 {
        let transfer_instruction = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.creator.key(),
            &global_state.fee_recipient,
            global_state.creation_fee,
        );
        
        anchor_lang::solana_program::program::invoke(
            &transfer_instruction,
            &[
                ctx.accounts.creator.to_account_info(),
                ctx.accounts.global_state.to_account_info(),
            ],
        )?;
    }
    
    // 初始化 TokenLaunch 状态
    token_launch.creator = ctx.accounts.creator.key();
    token_launch.mint = ctx.accounts.mint.key();
    token_launch.metadata = ctx.accounts.metadata.key();
    token_launch.bonding_curve = ctx.accounts.bonding_curve.key();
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
    token_launch.bump = ctx.bumps.token_launch;
    
    // 初始化 BondingCurve 状态
    bonding_curve.token_launch = token_launch.key();
    bonding_curve.total_supply = DEFAULT_TOTAL_SUPPLY;
    bonding_curve.sol_collected = 0;
    bonding_curve.tokens_sold = 0;
    bonding_curve.price_per_token = 0;
    bonding_curve.graduation_threshold = DEFAULT_GRADUATION_THRESHOLD;
    bonding_curve.curve_type = CurveType::ConstantProduct;
    bonding_curve.k_value = VIRTUAL_SOL_RESERVES
        .checked_mul(VIRTUAL_TOKEN_RESERVES)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    bonding_curve.bump = ctx.bumps.bonding_curve;
    
    // 更新全局统计
    global_state.total_tokens_created = global_state.total_tokens_created
        .checked_add(1)
        .ok_or(PumpFunError::MathematicalOverflow)?;
    
    // 创建元数据
    let metadata_data = DataV2 {
        name: name.clone(),
        symbol: symbol.clone(),
        uri: uri.clone(),
        seller_fee_basis_points: 0,
        creators: None,
        collection: None,
        uses: None,
    };
    
    let metadata_ctx = CpiContext::new(
        ctx.accounts.token_metadata_program.to_account_info(),
        CreateMetadataAccountsV3 {
            metadata: ctx.accounts.metadata.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            mint_authority: ctx.accounts.token_launch.to_account_info(),
            update_authority: ctx.accounts.token_launch.to_account_info(),
            payer: ctx.accounts.creator.to_account_info(),
            system_program: ctx.accounts.system_program.to_account_info(),
            rent: ctx.accounts.rent.to_account_info(),
        },
    );
    
    create_metadata_accounts_v3(
        metadata_ctx.with_signer(&[&[
            TOKEN_LAUNCH_SEED,
            ctx.accounts.mint.key().as_ref(),
            &[token_launch.bump],
        ]]),
        metadata_data,
        true,
        true,
        None,
    )?;
    
    // 铸造初始代币供应量到 vault
    let cpi_accounts = token::MintTo {
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.token_vault.to_account_info(),
        authority: ctx.accounts.token_launch.to_account_info(),
    };
    
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    
    token::mint_to(
        cpi_ctx.with_signer(&[&[
            TOKEN_LAUNCH_SEED,
            ctx.accounts.mint.key().as_ref(),
            &[token_launch.bump],
        ]]),
        DEFAULT_TOTAL_SUPPLY,
    )?;
    
    msg!("Token created successfully: {} ({})", name, symbol);
    
    Ok(())
}
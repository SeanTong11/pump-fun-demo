use anchor_lang::prelude::*;
use crate::error::PumpFunError;
use crate::constants::*;

pub struct BondingCurveCalculator;

impl BondingCurveCalculator {
    pub fn calculate_buy_price(
        virtual_sol_reserves: u64,
        virtual_token_reserves: u64,
        tokens_to_buy: u64,
    ) -> Result<u64> {
        if tokens_to_buy == 0 {
            return Err(PumpFunError::InvalidAmount.into());
        }

        if tokens_to_buy >= virtual_token_reserves {
            return Err(PumpFunError::InsufficientTokenBalance.into());
        }

        let k = virtual_sol_reserves
            .checked_mul(virtual_token_reserves)
            .ok_or(PumpFunError::MathematicalOverflow)?;

        let new_token_reserves = virtual_token_reserves
            .checked_sub(tokens_to_buy)
            .ok_or(PumpFunError::MathematicalUnderflow)?;

        let new_sol_reserves = k
            .checked_div(new_token_reserves)
            .ok_or(PumpFunError::DivisionByZero)?;

        let sol_needed = new_sol_reserves
            .checked_sub(virtual_sol_reserves)
            .ok_or(PumpFunError::MathematicalUnderflow)?;

        Ok(sol_needed)
    }

    pub fn calculate_sell_price(
        virtual_sol_reserves: u64,
        virtual_token_reserves: u64,
        tokens_to_sell: u64,
    ) -> Result<u64> {
        if tokens_to_sell == 0 {
            return Err(PumpFunError::InvalidAmount.into());
        }

        let k = virtual_sol_reserves
            .checked_mul(virtual_token_reserves)
            .ok_or(PumpFunError::MathematicalOverflow)?;

        let new_token_reserves = virtual_token_reserves
            .checked_add(tokens_to_sell)
            .ok_or(PumpFunError::MathematicalOverflow)?;

        let new_sol_reserves = k
            .checked_div(new_token_reserves)
            .ok_or(PumpFunError::DivisionByZero)?;

        let sol_out = virtual_sol_reserves
            .checked_sub(new_sol_reserves)
            .ok_or(PumpFunError::MathematicalUnderflow)?;

        Ok(sol_out)
    }

    pub fn calculate_tokens_from_sol(
        virtual_sol_reserves: u64,
        virtual_token_reserves: u64,
        sol_amount: u64,
    ) -> Result<u64> {
        if sol_amount == 0 {
            return Err(PumpFunError::InvalidAmount.into());
        }

        let k = virtual_sol_reserves
            .checked_mul(virtual_token_reserves)
            .ok_or(PumpFunError::MathematicalOverflow)?;

        let new_sol_reserves = virtual_sol_reserves
            .checked_add(sol_amount)
            .ok_or(PumpFunError::MathematicalOverflow)?;

        let new_token_reserves = k
            .checked_div(new_sol_reserves)
            .ok_or(PumpFunError::DivisionByZero)?;

        let tokens_out = virtual_token_reserves
            .checked_sub(new_token_reserves)
            .ok_or(PumpFunError::MathematicalUnderflow)?;

        Ok(tokens_out)
    }

    pub fn calculate_current_price(
        virtual_sol_reserves: u64,
        virtual_token_reserves: u64,
    ) -> Result<u64> {
        if virtual_token_reserves == 0 {
            return Err(PumpFunError::DivisionByZero.into());
        }

        let price = virtual_sol_reserves
            .checked_mul(1_000_000) // Multiply by 10^6 for precision
            .ok_or(PumpFunError::MathematicalOverflow)?
            .checked_div(virtual_token_reserves)
            .ok_or(PumpFunError::DivisionByZero)?;

        Ok(price)
    }

    pub fn calculate_market_cap(
        total_supply: u64,
        virtual_sol_reserves: u64,
        virtual_token_reserves: u64,
    ) -> Result<u64> {
        let price = Self::calculate_current_price(virtual_sol_reserves, virtual_token_reserves)?;
        
        let market_cap = total_supply
            .checked_mul(price)
            .ok_or(PumpFunError::MathematicalOverflow)?
            .checked_div(1_000_000) // Divide by precision factor
            .ok_or(PumpFunError::DivisionByZero)?;

        Ok(market_cap)
    }
}

pub fn apply_fee(amount: u64, fee_bps: u16) -> Result<(u64, u64)> {
    let fee = amount
        .checked_mul(fee_bps as u64)
        .ok_or(PumpFunError::MathematicalOverflow)?
        .checked_div(BASIS_POINTS_DENOMINATOR)
        .ok_or(PumpFunError::DivisionByZero)?;
    
    let amount_after_fee = amount
        .checked_sub(fee)
        .ok_or(PumpFunError::MathematicalUnderflow)?;
    
    Ok((amount_after_fee, fee))
}
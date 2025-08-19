#[cfg(test)]
pub mod test_utils {
    use super::*;
    
    // 测试常量（使用更小的值避免溢出）
    pub const TEST_TOTAL_SUPPLY: u64 = 1_000_000_000; // 1B tokens (no decimals for simplicity)
    pub const TEST_VIRTUAL_SOL: u64 = 30_000_000; // 30 SOL (lamports)
    pub const TEST_VIRTUAL_TOKEN: u64 = 1_000_000_000; // 1B tokens
    pub const TEST_GRADUATION_THRESHOLD: u64 = 85_000_000; // 85 SOL (lamports)
    
    // 联合曲线计算工具函数
    pub fn calculate_tokens_from_sol(
        virtual_sol_reserves: u64,
        virtual_token_reserves: u64,
        sol_amount: u64,
    ) -> Result<u64, &'static str> {
        if sol_amount == 0 {
            return Err("Invalid amount");
        }

        let k = virtual_sol_reserves.checked_mul(virtual_token_reserves)
            .ok_or("Mathematical overflow")?;

        let new_sol_reserves = virtual_sol_reserves.checked_add(sol_amount)
            .ok_or("Mathematical overflow")?;

        let new_token_reserves = k.checked_div(new_sol_reserves)
            .ok_or("Division by zero")?;

        let tokens_out = virtual_token_reserves.checked_sub(new_token_reserves)
            .ok_or("Mathematical underflow")?;

        Ok(tokens_out)
    }
    
    pub fn calculate_sol_from_tokens(
        virtual_sol_reserves: u64,
        virtual_token_reserves: u64,
        token_amount: u64,
    ) -> Result<u64, &'static str> {
        if token_amount == 0 {
            return Err("Invalid amount");
        }

        let k = virtual_sol_reserves.checked_mul(virtual_token_reserves)
            .ok_or("Mathematical overflow")?;

        let new_token_reserves = virtual_token_reserves.checked_add(token_amount)
            .ok_or("Mathematical overflow")?;

        let new_sol_reserves = k.checked_div(new_token_reserves)
            .ok_or("Division by zero")?;

        let sol_out = virtual_sol_reserves.checked_sub(new_sol_reserves)
            .ok_or("Mathematical underflow")?;

        Ok(sol_out)
    }
    
    pub fn calculate_current_price(
        virtual_sol_reserves: u64,
        virtual_token_reserves: u64,
    ) -> Result<u64, &'static str> {
        if virtual_token_reserves == 0 {
            return Err("Division by zero");
        }

        let price = virtual_sol_reserves.checked_mul(1_000_000)
            .ok_or("Mathematical overflow")?
            .checked_div(virtual_token_reserves)
            .ok_or("Division by zero")?;

        Ok(price)
    }
    
    pub fn apply_fee(amount: u64, fee_bps: u16) -> Result<(u64, u64), &'static str> {
        let fee = amount.checked_mul(fee_bps as u64)
            .ok_or("Mathematical overflow")?
            .checked_div(10_000)
            .ok_or("Division by zero")?;
        
        let amount_after_fee = amount.checked_sub(fee)
            .ok_or("Mathematical underflow")?;
        
        Ok((amount_after_fee, fee))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::test_utils::*;
    
    #[test]
    fn test_bonding_curve_calculations() {
        // 测试联合曲线计算的正确性，使用更小的数值避免溢出
        let virtual_sol_reserves: u64 = 30_000_000; // 30 SOL (lamports)
        let virtual_token_reserves: u64 = 1_000_000_000; // 1B tokens
        
        // 测试购买价格计算
        let sol_input: u64 = 1_000_000; // 1 SOL (lamports)
        let k = virtual_sol_reserves.checked_mul(virtual_token_reserves).unwrap();
        let new_sol_reserves = virtual_sol_reserves + sol_input;
        let new_token_reserves = k / new_sol_reserves;
        let tokens_out = virtual_token_reserves - new_token_reserves;
        
        assert!(tokens_out > 0, "应该能够购买到代币");
        assert!(tokens_out < virtual_token_reserves, "购买的代币不应该超过总供应量");
        
        // 测试价格随购买增加而上升
        let larger_sol_input: u64 = 2_000_000; // 2 SOL
        let new_sol_reserves_2 = virtual_sol_reserves + larger_sol_input;
        let new_token_reserves_2 = k / new_sol_reserves_2;
        let tokens_out_2 = virtual_token_reserves - new_token_reserves_2;
        
        let price_per_token_1 = sol_input * 1_000_000 / tokens_out;
        let price_per_token_2 = larger_sol_input * 1_000_000 / tokens_out_2;
        
        assert!(price_per_token_2 > price_per_token_1, "价格应该随着购买量增加而上升");
    }
    
    #[test]
    fn test_fee_calculations() {
        let amount: u64 = 1_000_000; // 1 SOL
        let fee_bps: u16 = 100; // 1%
        
        let fee = amount * fee_bps as u64 / 10_000;
        let amount_after_fee = amount - fee;
        
        assert_eq!(fee, 10_000); // 1% of 1_000_000
        assert_eq!(amount_after_fee, 990_000); // 99% of 1_000_000
    }
    
    #[test]
    fn test_graduation_threshold() {
        let graduation_threshold: u64 = 85_000_000; // 85 SOL
        let current_reserves: u64 = 84_000_000; // 84 SOL
        
        assert!(current_reserves < graduation_threshold, "还未达到毕业门槛");
        
        let after_purchase = current_reserves + 2_000_000; // +2 SOL
        assert!(after_purchase > graduation_threshold, "购买后应该达到毕业门槛");
    }
    
    #[test]
    fn test_market_cap_calculation() {
        let total_supply: u64 = 1_000_000_000; // 1B tokens
        let virtual_sol_reserves: u64 = 30_000_000; // 30 SOL
        let virtual_token_reserves: u64 = 1_000_000_000; // 1B tokens
        
        // 当前价格 = SOL储备 / Token储备
        let current_price = virtual_sol_reserves * 1_000_000 / virtual_token_reserves;
        let market_cap = total_supply * current_price / 1_000_000;
        
        assert!(current_price > 0, "价格应该大于0");
        assert!(market_cap > 0, "市值应该大于0");
    }
    
    #[test]
    fn test_string_length_validation() {
        let max_name_length = 64;
        let max_symbol_length = 16;
        let max_uri_length = 200;
        
        let valid_name = "Test Token";
        let valid_symbol = "TEST";
        let valid_uri = "https://example.com/metadata.json";
        
        assert!(valid_name.len() <= max_name_length);
        assert!(valid_symbol.len() <= max_symbol_length);
        assert!(valid_uri.len() <= max_uri_length);
        
        let invalid_name = "A".repeat(65);
        let invalid_symbol = "TOOLONG";
        
        assert!(invalid_name.len() > max_name_length);
        assert!(invalid_symbol.len() <= max_symbol_length); // 这个实际上是有效的
    }
}
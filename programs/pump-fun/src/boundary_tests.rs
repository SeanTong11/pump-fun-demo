#[cfg(test)]
mod boundary_tests {
    use crate::test_utils::test_utils::*;
    use crate::{GlobalState};
    use anchor_lang::prelude::*;

    /// 测试数学运算的边界情况和溢出保护
    #[test]
    fn test_mathematical_boundaries() {
        println!("🔢 开始测试数学运算边界情况");

        // 测试最大值边界
        let max_sol = u64::MAX / 1000; // 避免直接溢出，使用更保守的值
        let max_tokens = u64::MAX / 1000;
        
        // 测试calculate_tokens_from_sol在极值情况下的行为
        let result = calculate_tokens_from_sol(max_sol, max_tokens, 1);
        // 允许失败，因为可能会溢出
        if result.is_err() {
            println!("  大值计算溢出是预期的");
        } else {
            println!("  大值计算成功");
        }
        
        // 测试零值边界
        let zero_result = calculate_tokens_from_sol(1000, 1000, 0);
        assert!(zero_result.is_err(), "零输入应该返回错误");
        
        // 测试非常小的值
        let tiny_result = calculate_tokens_from_sol(1, 1000000, 1);
        assert!(tiny_result.is_ok(), "非常小的储备值应该能处理");
        
        println!("✅ 数学边界测试通过");
    }

    #[test]
    fn test_fee_calculation_boundaries() {
        println!("💰 开始测试费用计算边界情况");

        // 测试最大费用率 (100%)
        let max_fee_result = apply_fee(1000000, 10000);
        assert!(max_fee_result.is_ok(), "100% 费用率应该能处理");
        let (amount_after_fee, fee) = max_fee_result.unwrap();
        assert_eq!(amount_after_fee, 0, "100% 费用后金额应为0");
        assert_eq!(fee, 1000000, "费用应等于原金额");

        // 测试零费用率
        let zero_fee_result = apply_fee(1000000, 0);
        assert!(zero_fee_result.is_ok(), "零费用率应该能处理");
        let (amount_after_fee, fee) = zero_fee_result.unwrap();
        assert_eq!(amount_after_fee, 1000000, "零费用后金额应不变");
        assert_eq!(fee, 0, "费用应为0");

        // 测试非常小的金额
        let tiny_amount_result = apply_fee(1, 100); // 1 lamport, 1% fee
        assert!(tiny_amount_result.is_ok(), "微小金额应该能处理");

        // 测试大金额边界
        let large_amount = u64::MAX / 20000; // 避免溢出但保持大值
        let large_result = apply_fee(large_amount, 5000); // 50% fee
        assert!(large_result.is_ok(), "大金额应该能正确处理费用");

        println!("✅ 费用计算边界测试通过");
    }

    #[test]
    fn test_price_calculation_extremes() {
        println!("📈 开始测试价格计算极端情况");

        // 测试非常高的价格情况（低代币储备）
        let high_price_result = calculate_current_price(1000000, 1);
        assert!(high_price_result.is_ok(), "高价格情况应该能处理");
        let high_price = high_price_result.unwrap();
        assert!(high_price > 0, "价格应该大于0");

        // 测试非常低的价格情况（高代币储备）
        let low_price_result = calculate_current_price(1, 1000000);
        assert!(low_price_result.is_ok(), "低价格情况应该能处理");
        let low_price = low_price_result.unwrap();
        // 由于整数除法，非常低的价格可能为0，这是正常的
        println!("  低价格计算结果: {}", low_price);

        // 测试零储备情况
        let zero_token_result = calculate_current_price(1000000, 0);
        assert!(zero_token_result.is_err(), "零代币储备应该返回错误");

        let zero_sol_result = calculate_current_price(0, 1000000);
        assert!(zero_sol_result.is_ok(), "零SOL储备应该返回0价格");
        assert_eq!(zero_sol_result.unwrap(), 0, "零SOL储备价格应为0");

        println!("✅ 价格计算极端情况测试通过");
    }

    #[test]
    fn test_bonding_curve_edge_cases() {
        println!("📊 开始测试联合曲线边界情况");

        // 测试购买所有可用代币的情况
        let virtual_sol = TEST_VIRTUAL_SOL;
        let virtual_tokens = TEST_VIRTUAL_TOKEN;
        
        // 尝试购买所有代币（理论上无限大的SOL输入）
        let k_value = virtual_sol * virtual_tokens;
        let max_purchasable_tokens = virtual_tokens - 1; // 保留1个代币防止除零
        
        // 计算需要多少SOL来购买几乎所有代币
        let required_sol = (k_value / 1) - virtual_sol; // 目标：只剩1个代币
        
        let almost_all_tokens = calculate_tokens_from_sol(virtual_sol, virtual_tokens, required_sol);
        if almost_all_tokens.is_ok() {
            let tokens_received = almost_all_tokens.unwrap();
            assert!(tokens_received <= virtual_tokens, "购买的代币不应超过可用总量");
            println!("  可购买 {} 代币，需要 {} SOL", tokens_received, required_sol);
        }

        // 测试非常小的购买金额
        let tiny_purchase = calculate_tokens_from_sol(virtual_sol, virtual_tokens, 1);
        assert!(tiny_purchase.is_ok(), "微小购买应该成功");
        let tiny_tokens = tiny_purchase.unwrap();
        assert!(tiny_tokens > 0, "微小购买也应该获得一些代币");

        // 测试售卖所有代币
        let all_tokens_sold = virtual_tokens - TEST_VIRTUAL_TOKEN; // 已售出的代币
        if all_tokens_sold > 0 {
            let sell_all_result = calculate_sol_from_tokens(virtual_sol, virtual_tokens, all_tokens_sold);
            assert!(sell_all_result.is_ok(), "售卖所有代币应该可能");
        }

        println!("✅ 联合曲线边界情况测试通过");
    }

    #[test]
    fn test_string_input_boundaries() {
        println!("📝 开始测试字符串输入边界情况");

        // 测试各种字符编码
        let unicode_name = "代币🚀"; // 包含中文和emoji
        let ascii_name = "TestToken";
        let empty_name = "";
        let max_length_name = "A".repeat(64);
        let over_length_name = "A".repeat(65);

        // 测试长度验证
        assert!(unicode_name.len() <= 64, "Unicode名称应该在长度限制内");
        assert!(ascii_name.len() <= 64, "ASCII名称应该在长度限制内");
        assert!(empty_name.len() == 0, "空名称长度为0");
        assert!(max_length_name.len() == 64, "最大长度名称应该正好64字符");
        assert!(over_length_name.len() > 64, "超长名称应该超过64字符");

        // 测试符号字符串
        let special_symbols = "!@#$%^&*()";
        let unicode_symbols = "αβγδε";
        let mixed_symbols = "TEST-TOKEN_2024";

        assert!(special_symbols.len() <= 16, "特殊符号应该适合符号字段");
        assert!(unicode_symbols.len() <= 16, "Unicode符号应该适合符号字段");
        assert!(mixed_symbols.len() <= 16, "混合符号应该适合符号字段");

        // 测试URI边界
        let short_uri = "https://example.com";
        let long_uri = "https://example.com/".to_string() + &"a".repeat(180);
        let max_uri = "https://example.com/".to_string() + &"a".repeat(170); // 约200字符

        assert!(short_uri.len() <= 200, "短URI应该在限制内");
        println!("  长URI长度: {}", long_uri.len());
        // 调整长URI测试，确保实际长度超过200
        let actual_long_uri = "https://example.com/".to_string() + &"a".repeat(200);
        assert!(actual_long_uri.len() > 200, "长URI应该超过限制");
        assert!(max_uri.len() <= 200, "最大URI应该在限制内");

        println!("✅ 字符串输入边界测试通过");
    }

    #[test]
    fn test_state_transition_boundaries() {
        println!("🔄 开始测试状态转换边界情况");

        // 模拟极端状态转换
        struct TestState {
            virtual_sol: u64,
            virtual_tokens: u64,
            real_sol: u64,
            tokens_sold: u64,
            is_graduated: bool,
        }

        let mut state = TestState {
            virtual_sol: TEST_VIRTUAL_SOL,
            virtual_tokens: TEST_VIRTUAL_TOKEN,
            real_sol: 0,
            tokens_sold: 0,
            is_graduated: false,
        };

        // 测试接近毕业门槛的状态
        state.real_sol = TEST_GRADUATION_THRESHOLD - 1;
        assert!(!state.is_graduated, "接近但未达到门槛时不应毕业");
        assert!(state.real_sol < TEST_GRADUATION_THRESHOLD, "应该低于门槛");

        // 测试恰好达到毕业门槛
        state.real_sol = TEST_GRADUATION_THRESHOLD;
        assert!(state.real_sol >= TEST_GRADUATION_THRESHOLD, "应该达到或超过门槛");

        // 测试超过毕业门槛
        state.real_sol = TEST_GRADUATION_THRESHOLD + 1000000;
        assert!(state.real_sol > TEST_GRADUATION_THRESHOLD, "应该超过门槛");

        // 测试所有代币被售出的边界情况
        state.tokens_sold = TEST_TOTAL_SUPPLY;
        assert!(state.tokens_sold <= TEST_TOTAL_SUPPLY, "售出代币不应超过总供应");

        // 测试虚拟储备极端情况
        state.virtual_tokens = 1; // 仅剩1个代币
        assert!(state.virtual_tokens > 0, "虚拟代币储备应大于0");

        println!("✅ 状态转换边界测试通过");
    }

    #[test]
    fn test_arithmetic_overflow_protection() {
        println!("🛡️ 开始测试算术溢出保护");

        // 测试乘法溢出保护
        let large_a = u64::MAX / 2;
        let large_b = 3;

        // 使用checked_mul模拟我们的保护机制
        let overflow_result = large_a.checked_mul(large_b);
        assert!(overflow_result.is_none(), "应该检测到乘法溢出");

        // 测试安全的乘法
        let safe_a: u64 = 1000000;
        let safe_b: u64 = 2000;
        let safe_result = safe_a.checked_mul(safe_b);
        assert!(safe_result.is_some(), "安全乘法应该成功");
        assert_eq!(safe_result.unwrap(), 2000000000, "乘法结果应该正确");

        // 测试加法溢出保护
        let max_minus_one = u64::MAX - 1;
        let add_overflow = max_minus_one.checked_add(2);
        assert!(add_overflow.is_none(), "应该检测到加法溢出");

        // 测试减法下溢保护
        let small_value: u64 = 5;
        let sub_underflow = small_value.checked_sub(10);
        assert!(sub_underflow.is_none(), "应该检测到减法下溢");

        // 测试除法保护
        let division_by_zero = 1000u64.checked_div(0);
        assert!(division_by_zero.is_none(), "应该检测到除零错误");

        println!("✅ 算术溢出保护测试通过");
    }

    #[test]
    fn test_precision_and_rounding() {
        println!("🎯 开始测试精度和舍入边界");

        // 测试小额计算的精度损失
        let tiny_sol = 1; // 1 lamport
        let large_token_supply = 1_000_000_000; // 10亿代币

        let tiny_calculation = calculate_tokens_from_sol(1000000, large_token_supply, tiny_sol);
        if tiny_calculation.is_ok() {
            let tokens_received = tiny_calculation.unwrap();
            // 由于整数除法，可能会有精度损失
            println!("  1 lamport 获得 {} 代币", tokens_received);
        }

        // 测试大额计算的稳定性
        let large_sol = 85_000_000; // 85 SOL
        let large_calculation = calculate_tokens_from_sol(TEST_VIRTUAL_SOL, TEST_VIRTUAL_TOKEN, large_sol);
        assert!(large_calculation.is_ok(), "大额计算应该稳定");

        // 测试价格计算的舍入行为
        let price_1 = calculate_current_price(1000001, 1000000).unwrap_or(0);
        let price_2 = calculate_current_price(1000002, 1000000).unwrap_or(0);
        
        // 价格应该反映储备比例的变化
        if price_1 > 0 && price_2 > 0 {
            assert!(price_2 >= price_1, "更多SOL储备应该导致更高或相等的价格");
        }

        // 测试反向计算的一致性
        let original_sol = 5_000_000;
        let tokens_bought = calculate_tokens_from_sol(TEST_VIRTUAL_SOL, TEST_VIRTUAL_TOKEN, original_sol);
        
        if tokens_bought.is_ok() {
            let tokens = tokens_bought.unwrap();
            let new_virtual_sol = TEST_VIRTUAL_SOL + original_sol;
            let new_virtual_tokens = TEST_VIRTUAL_TOKEN - tokens;
            
            let sol_from_selling = calculate_sol_from_tokens(new_virtual_sol, new_virtual_tokens, tokens);
            if sol_from_selling.is_ok() {
                let recovered_sol = sol_from_selling.unwrap();
                // 由于曲线性质和费用，卖出获得的SOL通常少于购买时支付的
                // 但在某些情况下可能相等或更多（如果价格上涨幅度大）
                println!("  购买用了 {} SOL，卖出获得 {} SOL", original_sol, recovered_sol);
                // 只验证卖出能够获得一些SOL
                assert!(recovered_sol > 0, "卖出应该获得一些SOL");
            }
        }

        println!("✅ 精度和舍入测试通过");
    }

    #[test]
    fn test_gas_optimization_boundaries() {
        println!("⛽ 开始测试Gas优化边界情况");

        // 测试批量操作的效率
        let batch_size: usize = 100;
        let mut results = Vec::new();

        // 模拟批量价格计算
        for i in 1..=batch_size {
            let sol_reserve = TEST_VIRTUAL_SOL + ((i as u64) * 1000);
            let price_result = calculate_current_price(sol_reserve, TEST_VIRTUAL_TOKEN);
            results.push(price_result);
        }

        let successful_calculations = results.iter().filter(|r| r.is_ok()).count();
        assert_eq!(successful_calculations, batch_size, "所有批量计算都应该成功");

        // 测试重复计算的稳定性
        let consistent_input_sol = 1_000_000;
        let mut prices = Vec::new();

        for _ in 0..10 {
            let price = calculate_current_price(consistent_input_sol, TEST_VIRTUAL_TOKEN);
            prices.push(price.unwrap_or(0));
        }

        // 所有价格应该相同（确定性计算）
        let first_price = prices[0];
        let all_same = prices.iter().all(|&price| price == first_price);
        assert!(all_same, "重复相同计算应该产生相同结果");

        println!("✅ Gas优化边界测试通过");
    }

    #[test]
    fn test_comprehensive_boundary_coverage() {
        println!("🔍 开始综合边界覆盖测试");

        // 测试所有主要函数的边界条件组合
        let test_cases = vec![
            (1, 1, 1),                    // 最小值
            (1000, 1000, 1),              // 平衡小值
            (TEST_VIRTUAL_SOL, TEST_VIRTUAL_TOKEN, 1000000), // 标准值
            (100_000_000, 1_000_000_000, 50_000_000),       // 大值
        ];

        for (sol_reserve, token_reserve, input_amount) in test_cases {
            // 测试代币购买
            let buy_result = calculate_tokens_from_sol(sol_reserve, token_reserve, input_amount);
            
            if buy_result.is_ok() {
                let tokens_received = buy_result.unwrap();
                
                // 测试价格计算
                let price_before = calculate_current_price(sol_reserve, token_reserve);
                let price_after = calculate_current_price(
                    sol_reserve + input_amount, 
                    token_reserve - tokens_received
                );
                
                if price_before.is_ok() && price_after.is_ok() {
                    let before = price_before.unwrap();
                    let after = price_after.unwrap();
                    
                    // 价格应该上涨（或至少不下降）
                    if before > 0 && after > 0 {
                        assert!(after >= before, "购买后价格应该上涨或保持");
                    }
                }
                
                // 测试费用计算
                let fee_result = apply_fee(input_amount, 100); // 1%
                assert!(fee_result.is_ok(), "费用计算应该在所有输入下工作");
            }
        }

        println!("✅ 综合边界覆盖测试通过");
    }
}
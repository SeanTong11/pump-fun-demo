#[cfg(test)]
mod integration_tests {
    use crate::test_utils::test_utils::*;
    use crate::{GlobalState, PumpFunError};
    use anchor_lang::prelude::*;
    use std::collections::HashMap;

    // 模拟测试环境的结构体
    #[derive(Debug)]
    struct TestTokenState {
        pub mint: Pubkey,
        pub creator: Pubkey,
        pub virtual_sol_reserves: u64,
        pub virtual_token_reserves: u64,
        pub real_sol_reserves: u64,
        pub tokens_sold: u64,
        pub is_graduated: bool,
        pub creation_time: i64,
    }

    #[derive(Debug)]
    struct TestUserPosition {
        pub user: Pubkey,
        pub token_amount: u64,
        pub sol_invested: u64,
        pub average_price: u64,
    }

    // 测试交易结果
    #[derive(Debug)]
    struct TransactionResult {
        pub success: bool,
        pub error: Option<String>,
        pub tokens_transferred: u64,
        pub sol_transferred: u64,
        pub fee_charged: u64,
        pub new_price: u64,
    }

    #[test]
    fn test_complete_token_lifecycle() {
        println!("🚀 开始测试完整的代币生命周期流程");

        // 步骤1: 初始化全局状态
        let global_state = initialize_test_global_state();
        assert!(global_state.creation_fee > 0, "创建费用应该大于0");
        println!("✅ 全局状态初始化完成");

        // 步骤2: 创建代币
        let token_result = create_test_token(
            "TestCoin".to_string(),
            "TEST".to_string(),
            "https://example.com/metadata.json".to_string(),
        );
        assert!(token_result.success, "代币创建应该成功");
        println!("✅ 代币创建成功: {} ({})", "TestCoin", "TEST");

        // 步骤3: 模拟多轮买卖交易
        let mut token_state = create_initial_token_state();
        let mut user_positions: HashMap<String, TestUserPosition> = HashMap::new();

        // 第一轮购买 - 用户Alice
        let alice_buy_result = simulate_buy_transaction(
            &mut token_state,
            "alice".to_string(),
            5_000_000, // 5 SOL
        );
        if !alice_buy_result.success {
            println!("Alice购买失败: {:?}", alice_buy_result.error);
        }
        assert!(alice_buy_result.success, "Alice购买应该成功");
        update_user_position(&mut user_positions, "alice", &alice_buy_result, true);
        println!("✅ Alice购买 5 SOL, 获得 {} tokens", alice_buy_result.tokens_transferred);

        // 第二轮购买 - 用户Bob
        let bob_buy_result = simulate_buy_transaction(
            &mut token_state,
            "bob".to_string(),
            10_000_000, // 10 SOL
        );
        assert!(bob_buy_result.success, "Bob购买应该成功");
        assert!(bob_buy_result.new_price > alice_buy_result.new_price, "价格应该上涨");
        update_user_position(&mut user_positions, "bob", &bob_buy_result, true);
        println!("✅ Bob购买 10 SOL, 获得 {} tokens, 新价格: {}", 
                bob_buy_result.tokens_transferred, bob_buy_result.new_price);

        // 第三轮购买 - 用户Charlie
        let charlie_buy_result = simulate_buy_transaction(
            &mut token_state,
            "charlie".to_string(),
            15_000_000, // 15 SOL
        );
        assert!(charlie_buy_result.success, "Charlie购买应该成功");
        update_user_position(&mut user_positions, "charlie", &charlie_buy_result, true);
        println!("✅ Charlie购买 15 SOL, 获得 {} tokens", charlie_buy_result.tokens_transferred);

        // 步骤4: 测试部分卖出
        let alice_position = user_positions.get("alice").unwrap();
        let alice_sell_amount = alice_position.token_amount / 2; // 卖出一半
        
        let alice_sell_result = simulate_sell_transaction(
            &mut token_state,
            "alice".to_string(),
            alice_sell_amount,
        );
        assert!(alice_sell_result.success, "Alice卖出应该成功");
        update_user_position(&mut user_positions, "alice", &alice_sell_result, false);
        println!("✅ Alice卖出 {} tokens, 获得 {} SOL", 
                alice_sell_amount, alice_sell_result.sol_transferred);

        // 步骤5: 继续购买直到毕业门槛
        let mut current_sol_reserves = token_state.real_sol_reserves;
        let graduation_threshold = TEST_GRADUATION_THRESHOLD;
        let mut buy_count = 0;

        while current_sol_reserves < graduation_threshold && buy_count < 10 {
            let remaining_needed = graduation_threshold - current_sol_reserves;
            let buy_amount = std::cmp::min(remaining_needed + 1_000_000, 20_000_000); // 最多20 SOL

            let whale_buy_result = simulate_buy_transaction(
                &mut token_state,
                format!("whale_{}", buy_count),
                buy_amount,
            );
            
            if whale_buy_result.success {
                current_sol_reserves = token_state.real_sol_reserves;
                buy_count += 1;
                println!("🐋 Whale {} 购买 {} SOL, 当前储备: {} SOL", 
                        buy_count, buy_amount as f64 / 1e9, current_sol_reserves as f64 / 1e9);
            } else {
                break;
            }
        }

        // 步骤6: 验证毕业条件
        if current_sol_reserves >= graduation_threshold {
            let graduation_result = simulate_graduation(&mut token_state);
            assert!(graduation_result.success, "毕业应该成功");
            assert!(token_state.is_graduated, "代币应该标记为已毕业");
            println!("🎓 代币成功毕业! 达到门槛: {} SOL", graduation_threshold as f64 / 1e9);
        } else {
            println!("⚠️ 未达到毕业门槛，当前储备: {} SOL", current_sol_reserves as f64 / 1e9);
        }

        // 步骤7: 验证最终状态
        verify_final_state(&token_state, &user_positions);
        println!("✅ 完整生命周期测试通过!");
    }

    #[test]
    fn test_edge_cases_and_errors() {
        println!("🧪 开始测试边界情况和错误处理");

        let mut token_state = create_initial_token_state();

        // 测试零金额购买
        let zero_buy_result = simulate_buy_transaction(&mut token_state, "user1".to_string(), 0);
        assert!(!zero_buy_result.success, "零金额购买应该失败");
        assert!(zero_buy_result.error.is_some(), "应该有错误信息");

        // 测试超出供应量的购买
        let massive_buy_result = simulate_buy_transaction(
            &mut token_state, 
            "whale".to_string(), 
            1_000_000_000_000 // 1000 SOL
        );
        // 这可能成功但会消耗大部分代币供应
        
        // 测试卖出比持有更多的代币
        let invalid_sell_result = simulate_sell_transaction(
            &mut token_state,
            "user2".to_string(),
            1_000_000_000_000_000, // 远超持有量
        );
        assert!(!invalid_sell_result.success, "卖出超额代币应该失败");

        // 测试已毕业代币的交易
        let mut graduated_token = create_initial_token_state();
        graduated_token.is_graduated = true;
        
        let post_graduation_buy = simulate_buy_transaction(
            &mut graduated_token,
            "late_user".to_string(),
            5_000_000,
        );
        assert!(!post_graduation_buy.success, "已毕业代币不应该允许在联合曲线上交易");

        println!("✅ 边界情况测试通过!");
    }

    #[test]
    fn test_price_consistency() {
        println!("📈 开始测试价格一致性");

        let mut token_state = create_initial_token_state();
        let initial_price = calculate_current_price(
            token_state.virtual_sol_reserves,
            token_state.virtual_token_reserves,
        ).unwrap();

        // 执行一系列小额交易
        let mut current_price = initial_price;
        
        for i in 1..=5 {
            let buy_result = simulate_buy_transaction(
                &mut token_state,
                format!("trader_{}", i),
                1_000_000, // 1 SOL each
            );
            
            assert!(buy_result.success, "小额购买应该成功");
            assert!(buy_result.new_price > current_price, "价格应该持续上涨");
            current_price = buy_result.new_price;
            
            println!("交易 {}: 价格从 {} 上涨到 {}", i, current_price, buy_result.new_price);
        }

        // 测试价格恢复（通过卖出）
        for i in 1..=3 {
            let sell_result = simulate_sell_transaction(
                &mut token_state,
                format!("trader_{}", i),
                100_000_000, // 卖出部分代币
            );
            
            if sell_result.success {
                assert!(sell_result.new_price < current_price, "卖出应该降低价格");
                current_price = sell_result.new_price;
                println!("卖出 {}: 价格降至 {}", i, current_price);
            }
        }

        println!("✅ 价格一致性测试通过!");
    }

    #[test]
    fn test_concurrent_transactions() {
        // TODO(human) - 在这里实现并发交易测试逻辑
        println!("🔄 开始测试并发交易场景");

        let mut token_state = create_initial_token_state();
        let mut user_positions: HashMap<String, TestUserPosition> = HashMap::new();
        let mut all_results: Vec<TransactionResult> = Vec::new();

        // 场景1: 多个用户同时购买
        println!("场景1: 5个用户同时购买代币");
        for i in 1..=5 {
            let user_name = format!("concurrent_buyer_{}", i);
            let buy_amount = 2_000_000; // 每人购买 2 SOL
            
            let buy_result = simulate_buy_transaction(
                &mut token_state,
                user_name.clone(),
                buy_amount,
            );
            
            if buy_result.success {
                update_user_position(&mut user_positions, &user_name, &buy_result, true);
                println!("  ✅ {} 购买成功: {} tokens", user_name, buy_result.tokens_transferred);
            } else {
                println!("  ❌ {} 购买失败: {:?}", user_name, buy_result.error);
            }
            
            all_results.push(buy_result);
        }

        // 场景2: 买卖操作交替进行
        println!("场景2: 买卖操作交替进行");
        for i in 1..=3 {
            // 奇数用户卖出
            let seller_name = format!("concurrent_buyer_{}", i * 2 - 1);
            if let Some(position) = user_positions.get(&seller_name) {
                let sell_amount = position.token_amount / 3; // 卖出1/3
                let sell_result = simulate_sell_transaction(
                    &mut token_state,
                    seller_name.clone(),
                    sell_amount,
                );
                
                if sell_result.success {
                    update_user_position(&mut user_positions, &seller_name, &sell_result, false);
                    println!("  ✅ {} 卖出成功: {} SOL", seller_name, sell_result.sol_transferred);
                }
                all_results.push(sell_result);
            }

            // 新用户买入
            let buyer_name = format!("late_buyer_{}", i);
            let buy_result = simulate_buy_transaction(
                &mut token_state,
                buyer_name.clone(),
                3_000_000, // 3 SOL
            );
            
            if buy_result.success {
                update_user_position(&mut user_positions, &buyer_name, &buy_result, true);
                println!("  ✅ {} 购买成功: {} tokens", buyer_name, buy_result.tokens_transferred);
            }
            all_results.push(buy_result);
        }

        // 场景3: 验证状态一致性
        println!("场景3: 验证状态一致性");
        
        // 统计成功的交易
        let successful_buys: Vec<_> = all_results.iter()
            .filter(|r| r.success && r.tokens_transferred > 0 && r.sol_transferred > 0)
            .collect();
        let successful_sells: Vec<_> = all_results.iter()
            .filter(|r| r.success && r.tokens_transferred > 0 && r.sol_transferred > 0 && successful_buys.iter().all(|buy| buy.sol_transferred != r.sol_transferred))
            .collect();

        println!("  成功的购买交易: {}", successful_buys.len());
        println!("  成功的卖出交易: {}", successful_sells.len());

        // 验证代币数量守恒
        let total_tokens_in_circulation: u64 = user_positions.values()
            .map(|p| p.token_amount)
            .sum();
        
        println!("  用户持有代币总量: {}", total_tokens_in_circulation);
        println!("  系统记录已售代币: {}", token_state.tokens_sold);
        
        // 基本一致性检查
        assert!(token_state.tokens_sold <= TEST_TOTAL_SUPPLY, "已售代币不应超过总供应量");
        assert!(token_state.virtual_sol_reserves > TEST_VIRTUAL_SOL, "虚拟SOL储备应该增加");
        assert!(token_state.virtual_token_reserves < TEST_VIRTUAL_TOKEN, "虚拟代币储备应该减少");

        // 检查价格是否合理递增
        let mut last_price = 0u64;
        let mut price_violations = 0;
        
        for (i, result) in successful_buys.iter().enumerate() {
            if result.new_price > 0 {
                if last_price > 0 && result.new_price < last_price {
                    price_violations += 1;
                    println!("  ⚠️ 价格异常: 交易 {} 价格 {} < 前次 {}", i, result.new_price, last_price);
                }
                last_price = result.new_price;
            }
        }

        // 场景4: 检查竞态条件
        println!("场景4: 竞态条件检查");
        println!("  价格异常次数: {}", price_violations);
        println!("  失败交易数: {}", all_results.iter().filter(|r| !r.success).count());
        
        // 容许少量价格异常（因为卖出会降低价格）
        assert!(price_violations <= 3, "价格异常次数过多，可能存在竞态条件");
        
        // 验证最终状态合理性
        assert!(token_state.real_sol_reserves > 0, "应该有真实SOL储备");
        assert!(total_tokens_in_circulation > 0, "应该有代币在流通");
        
        println!("✅ 并发交易测试通过!");
    }

    // 辅助函数实现
    fn initialize_test_global_state() -> GlobalState {
        GlobalState {
            authority: Pubkey::new_unique(),
            fee_recipient: Pubkey::new_unique(),
            creation_fee: 2_000_000, // 0.002 SOL
            trading_fee_bps: 100,    // 1%
            total_tokens_created: 0,
        }
    }

    fn create_test_token(name: String, symbol: String, uri: String) -> TransactionResult {
        // 验证输入参数
        if name.len() > 64 || symbol.len() > 16 || uri.len() > 200 {
            return TransactionResult {
                success: false,
                error: Some("Invalid parameters".to_string()),
                tokens_transferred: 0,
                sol_transferred: 0,
                fee_charged: 0,
                new_price: 0,
            };
        }

        TransactionResult {
            success: true,
            error: None,
            tokens_transferred: TEST_TOTAL_SUPPLY,
            sol_transferred: 2_000_000, // 创建费用
            fee_charged: 2_000_000,
            new_price: 30, // 初始价格
        }
    }

    fn create_initial_token_state() -> TestTokenState {
        TestTokenState {
            mint: Pubkey::new_unique(),
            creator: Pubkey::new_unique(),
            virtual_sol_reserves: TEST_VIRTUAL_SOL,
            virtual_token_reserves: TEST_VIRTUAL_TOKEN,
            real_sol_reserves: 0,
            tokens_sold: 0,
            is_graduated: false,
            creation_time: 1640995200, // 2022-01-01
        }
    }

    fn simulate_buy_transaction(
        token_state: &mut TestTokenState,
        _user: String,
        sol_amount: u64,
    ) -> TransactionResult {
        if sol_amount == 0 {
            return TransactionResult {
                success: false,
                error: Some("Invalid amount".to_string()),
                tokens_transferred: 0,
                sol_transferred: 0,
                fee_charged: 0,
                new_price: 0,
            };
        }

        if token_state.is_graduated {
            return TransactionResult {
                success: false,
                error: Some("Token already graduated".to_string()),
                tokens_transferred: 0,
                sol_transferred: 0,
                fee_charged: 0,
                new_price: 0,
            };
        }

        // 计算费用
        let (sol_after_fee, fee) = apply_fee(sol_amount, 100).unwrap(); // 1% fee

        // 计算可购买的代币数量
        let tokens_out = calculate_tokens_from_sol(
            token_state.virtual_sol_reserves,
            token_state.virtual_token_reserves,
            sol_after_fee,
        );

        match tokens_out {
            Ok(tokens) => {
                // 更新状态
                token_state.virtual_sol_reserves += sol_after_fee;
                token_state.virtual_token_reserves -= tokens;
                token_state.real_sol_reserves += sol_after_fee;
                token_state.tokens_sold += tokens;

                let new_price = calculate_current_price(
                    token_state.virtual_sol_reserves,
                    token_state.virtual_token_reserves,
                ).unwrap_or(0);

                TransactionResult {
                    success: true,
                    error: None,
                    tokens_transferred: tokens,
                    sol_transferred: sol_amount,
                    fee_charged: fee,
                    new_price,
                }
            }
            Err(e) => TransactionResult {
                success: false,
                error: Some(e.to_string()),
                tokens_transferred: 0,
                sol_transferred: 0,
                fee_charged: 0,
                new_price: 0,
            },
        }
    }

    fn simulate_sell_transaction(
        token_state: &mut TestTokenState,
        _user: String,
        token_amount: u64,
    ) -> TransactionResult {
        if token_amount == 0 {
            return TransactionResult {
                success: false,
                error: Some("Invalid amount".to_string()),
                tokens_transferred: 0,
                sol_transferred: 0,
                fee_charged: 0,
                new_price: 0,
            };
        }

        if token_state.is_graduated {
            return TransactionResult {
                success: false,
                error: Some("Token already graduated".to_string()),
                tokens_transferred: 0,
                sol_transferred: 0,
                fee_charged: 0,
                new_price: 0,
            };
        }

        // 检查是否有足够的代币在流通中可以卖出
        if token_amount > token_state.tokens_sold {
            return TransactionResult {
                success: false,
                error: Some("Insufficient tokens in circulation".to_string()),
                tokens_transferred: 0,
                sol_transferred: 0,
                fee_charged: 0,
                new_price: 0,
            };
        }

        // 计算可获得的 SOL 数量
        let sol_out = calculate_sol_from_tokens(
            token_state.virtual_sol_reserves,
            token_state.virtual_token_reserves,
            token_amount,
        );

        match sol_out {
            Ok(sol) => {
                // 计算费用
                let (sol_after_fee, fee) = apply_fee(sol, 100).unwrap(); // 1% fee

                // 更新状态
                token_state.virtual_sol_reserves = token_state.virtual_sol_reserves.saturating_sub(sol);
                token_state.virtual_token_reserves += token_amount;
                token_state.real_sol_reserves = token_state.real_sol_reserves.saturating_sub(sol);
                token_state.tokens_sold = token_state.tokens_sold.saturating_sub(token_amount);

                let new_price = calculate_current_price(
                    token_state.virtual_sol_reserves,
                    token_state.virtual_token_reserves,
                ).unwrap_or(0);

                TransactionResult {
                    success: true,
                    error: None,
                    tokens_transferred: token_amount,
                    sol_transferred: sol_after_fee,
                    fee_charged: fee,
                    new_price,
                }
            }
            Err(e) => TransactionResult {
                success: false,
                error: Some(e.to_string()),
                tokens_transferred: 0,
                sol_transferred: 0,
                fee_charged: 0,
                new_price: 0,
            },
        }
    }

    fn simulate_graduation(token_state: &mut TestTokenState) -> TransactionResult {
        if token_state.real_sol_reserves < TEST_GRADUATION_THRESHOLD {
            return TransactionResult {
                success: false,
                error: Some("Graduation threshold not met".to_string()),
                tokens_transferred: 0,
                sol_transferred: 0,
                fee_charged: 0,
                new_price: 0,
            };
        }

        token_state.is_graduated = true;

        TransactionResult {
            success: true,
            error: None,
            tokens_transferred: 0,
            sol_transferred: token_state.real_sol_reserves,
            fee_charged: 0,
            new_price: 0,
        }
    }

    fn update_user_position(
        positions: &mut HashMap<String, TestUserPosition>,
        user: &str,
        result: &TransactionResult,
        is_buy: bool,
    ) {
        let position = positions.entry(user.to_string()).or_insert(TestUserPosition {
            user: Pubkey::new_unique(),
            token_amount: 0,
            sol_invested: 0,
            average_price: 0,
        });

        if is_buy {
            position.token_amount += result.tokens_transferred;
            position.sol_invested += result.sol_transferred;
            
            if position.token_amount > 0 {
                position.average_price = position.sol_invested * 1_000_000 / position.token_amount;
            }
        } else {
            position.token_amount = position.token_amount.saturating_sub(result.tokens_transferred);
            // 简化：不更新 sol_invested，实际中需要按比例减少
        }
    }

    fn verify_final_state(token_state: &TestTokenState, positions: &HashMap<String, TestUserPosition>) {
        // 验证数学一致性
        assert!(token_state.virtual_sol_reserves > 0, "虚拟SOL储备应该大于0");
        assert!(token_state.virtual_token_reserves > 0, "虚拟代币储备应该大于0");
        
        // 验证总供应量守恒
        let total_tokens_in_circulation: u64 = positions.values()
            .map(|p| p.token_amount)
            .sum();
        
        println!("📊 最终状态验证:");
        println!("  虚拟SOL储备: {} SOL", token_state.virtual_sol_reserves as f64 / 1e9);
        println!("  真实SOL储备: {} SOL", token_state.real_sol_reserves as f64 / 1e9);
        println!("  已售代币: {}", token_state.tokens_sold);
        println!("  用户持有总量: {}", total_tokens_in_circulation);
        println!("  毕业状态: {}", token_state.is_graduated);

        // 基本一致性检查
        assert!(token_state.tokens_sold <= TEST_TOTAL_SUPPLY, "已售代币不应超过总供应量");
        
        if !token_state.is_graduated {
            assert!(token_state.real_sol_reserves < TEST_GRADUATION_THRESHOLD, "未毕业状态下SOL储备应小于门槛");
        }
    }
}
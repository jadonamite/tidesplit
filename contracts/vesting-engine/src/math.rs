use soroban_sdk::{Env};

pub fn calculate_linear_accrual(
    total_amount: i128,
    start_time: u64,
    end_time: u64,
    now: u64,
) -> i128 {
    if now <= start_time {
        return 0;
    }
    if now >= end_time {
        return total_amount;
    }
    
    let duration = (end_time - start_time) as i128;
    let elapsed = (now - start_time) as i128;
    
    // Use scale to prevent precision loss: (total * elapsed) / duration
    total_amount
        .checked_mul(elapsed)
        .unwrap()
        .checked_div(duration)
        .unwrap()
}

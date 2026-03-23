#![no_std]
use soroban_sdk::{contract, contractimpl, Env, symbol_short, Symbol};

mod math;

#[contract]
pub struct VestingEngine;

#[contractimpl]
impl VestingEngine {
    /// Returns the total amount accrued for a specific split share at the given timestamp.
    pub fn get_accrued(
        env: Env,
        total_deposit: i128,
        start_time: u64,
        end_time: u64,
        cliff_time: u64,
        share_bps: u32,
        now: u64,
    ) -> i128 {
        if now < cliff_time {
            return 0;
        }

        let total_share = (total_deposit * share_bps as i128) / 10_000;
        math::calculate_linear_accrual(total_share, start_time, end_time, now)
    }
}

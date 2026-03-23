#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Symbol, Vec, Address, panic_with_error};
mod storage_types;
use storage_types::{SplitEntry, DataKey};

#[contract]
pub struct SplitRegistry;

#[contractimpl]
impl SplitRegistry {
    pub fn init_splits(env: Env, splits: Vec<SplitEntry>) {
        let mut total_bps: u32 = 0;
        for entry in splits.iter() {
            total_bps += entry.share_bps;
        }
        if total_bps != 10_000 {
            panic!("Total basis points must equal 10000");
        }
        env.storage().persistent().set(&DataKey::Splits, &splits);
    }

    pub fn get_splits(env: Env) -> Vec<SplitEntry> {
        env.storage().persistent().get(&DataKey::Splits).unwrap_or(Vec::new(&env))
    }
}

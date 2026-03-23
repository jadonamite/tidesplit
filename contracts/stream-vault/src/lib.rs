#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Address, token};

#[contract]
pub struct StreamVault;

#[contractimpl]
impl StreamVault {
    pub fn deposit(env: Env, from: Address, token_addr: Address, amount: i128) {
        from.require_auth();
        let client = token::Client::new(&env, &token_addr);
        client.transfer(&from, &env.current_contract_address(), &amount);
    }

    pub fn release(env: Env, token_addr: Address, to: Address, amount: i128) {
        // In production, this would be guarded by the ClaimRouter's address
        let client = token::Client::new(&env, &token_addr);
        client.transfer(&env.current_contract_address(), &to, &amount);
    }
}

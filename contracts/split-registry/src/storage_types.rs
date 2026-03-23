use soroban_sdk::{contracttype, Address, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SplitEntry {
    pub recipient: Address,
    pub share_bps: u32, // Basis points (10000 = 100%)
}

#[contracttype]
pub enum DataKey {
    Config(Symbol),
    Splits,
}

#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Map};

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    // Cast vote
    pub fn vote(env: Env, address: Address, choice: i128) {
        let key = symbol_short!("votes");
        let mut votes_map: Map<Address, i128> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        votes_map.set(address.clone(), choice);
        env.storage().instance().set(&key, &votes_map);
    }

    // Get vote
    pub fn get_vote(env: Env, address: Address) -> i128 {
        let key = symbol_short!("votes");
        let votes_map: Map<Address, i128> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        votes_map.get(address).unwrap_or(0)
    }
}

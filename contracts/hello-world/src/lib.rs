#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, String};

#[contracttype]
#[derive(Clone)]
pub struct Policy {
    pub id: u64,
    pub holder: Address,
    pub vehicle_info: String,
    pub is_claimed: bool,
}

#[contracttype]
pub enum PolicyKey {
    Count,
    Record(u64),
}

#[contract]
pub struct CryptoFleetInsurance;

#[contractimpl]
impl CryptoFleetInsurance {
    pub fn create_policy(env: Env, holder: Address, vehicle_info: String) -> u64 {
        // fetch and increment policy counter safely
        let mut count: u64 = env.storage().instance().get(&PolicyKey::Count).unwrap_or(0);
        count = count.saturating_add(1);
        env.storage().instance().set(&PolicyKey::Count, &count);

        // build policy
        let p = Policy {
            id: count,
            holder,
            vehicle_info,
            is_claimed: false,
        };

        // store policy using typed key
        env.storage().instance().set(&PolicyKey::Record(count), &p);

        count
    }

    pub fn claim(env: Env, id: u64, caller: Address) {
        // load policy
        let mut p: Policy = env
            .storage()
            .instance()
            .get(&PolicyKey::Record(id))
            .expect("policy not found");

        // validation checks
        assert!(caller == p.holder, "not holder");
        assert!(!p.is_claimed, "already claimed");

        // update status and store
        p.is_claimed = true;
        env.storage().instance().set(&PolicyKey::Record(id), &p);
    }

    pub fn view_policy(env: Env, id: u64) -> Policy {
        env.storage()
            .instance()
            .get(&PolicyKey::Record(id))
            .expect("policy not found")
    }
}

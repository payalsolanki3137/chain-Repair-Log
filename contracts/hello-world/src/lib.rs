#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, String, Vec};

// -----------------------------------------------
// STORAGE KEYS
// -----------------------------------------------
#[contracttype]
pub enum RepairKey {
    Count,         // Stores total repair count
    ById(u64),     // Stores individual repair entries
}

// -----------------------------------------------
// DATA STRUCTURE
// -----------------------------------------------
#[contracttype]
#[derive(Clone)]
pub struct RepairEntry {
    pub repair_id: u64,
    pub device_owner: Address,
    pub device_name: String,
    pub description: String,
    pub repair_date: u64,
    pub technician: String,
    pub cost: u64,
}

// -----------------------------------------------
// CONTRACT
// -----------------------------------------------
#[contract]
pub struct ChainRepairLog;

#[contractimpl]
impl ChainRepairLog {
    // ---------------------------------------------------
    // ADD A NEW REPAIR ENTRY
    // ---------------------------------------------------
    pub fn add_repair_entry(
        env: Env,
        device_owner: Address,
        device_name: String,
        description: String,
        repair_date: u64,
        technician: String,
        cost: u64,
    ) -> u64 {
        // Get current repair count
        let mut repair_id: u64 = env
            .storage()
            .persistent()
            .get(&RepairKey::Count)
            .unwrap_or(0);

        repair_id += 1;

        let entry = RepairEntry {
            repair_id,
            device_owner,
            device_name,
            description,
            repair_date,
            technician,
            cost,
        };

        // Store the entry
        env.storage()
            .persistent()
            .set(&RepairKey::ById(repair_id), &entry);

        // Update count
        env.storage()
            .persistent()
            .set(&RepairKey::Count, &repair_id);

        repair_id
    }

    // ---------------------------------------------------
    // GET A SPECIFIC REPAIR ENTRY
    // ---------------------------------------------------
    pub fn get_repair_entry(env: Env, repair_id: u64) -> RepairEntry {
        env.storage()
            .persistent()
            .get(&RepairKey::ById(repair_id))
            .unwrap_or_else(|| panic!("Repair entry not found"))
    }

    // ---------------------------------------------------
    // GET ALL REPAIR IDS
    // ---------------------------------------------------
    pub fn get_all_repair_ids(env: Env) -> Vec<u64> {
        let total: u64 = env
            .storage()
            .persistent()
            .get(&RepairKey::Count)
            .unwrap_or(0);

        let mut ids = Vec::new(&env);

        for id in 1..=total {
            ids.push_back(id);
        }

        ids
    }
}

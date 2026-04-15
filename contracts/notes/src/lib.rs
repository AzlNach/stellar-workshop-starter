#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, Map, Symbol,
};

/// Device registered in the DePIN network.
///
/// Each device is owned by a Stellar address. The contract uses this mapping
/// to know where to send micro-rewards when valid data is ingested.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Device {
    pub id: u64,
    pub owner: Address,
}

/// Aggregate reward state for a wallet address.
///
/// In a production deployment, the *actual* token transfers (USDC/XLM) would
/// be executed by calling a Soroban token contract. This struct tracks the
/// logical reward balance that should be paid out to the owner.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewardBalance {
    pub amount: i128,
}

// Storage keys
const DEVICES: Symbol = symbol_short!("DEVICES");
const REWARDS: Symbol = symbol_short!("REWARDS");

#[contract]
pub struct NotesContract;

#[contractimpl]
impl NotesContract {
    /// Register a new IoT device and link it to an owner wallet address.
    pub fn register_device(env: Env, device_id: u64, owner: Address) {
        let mut devices: Map<u64, Device> = env
            .storage()
            .instance()
            .get(&DEVICES)
            .unwrap_or(Map::new(&env));

        let device = Device { id: device_id, owner };
        devices.set(device_id, device);

        env.storage().instance().set(&DEVICES, &devices);
    }

    /// Return the registered device by ID, if it exists.
    pub fn get_device(env: Env, device_id: u64) -> Option<Device> {
        let devices: Map<u64, Device> = env
            .storage()
            .instance()
            .get(&DEVICES)
            .unwrap_or(Map::new(&env));

        devices.get(device_id)
    }

    /// Ingest a single sensor reading and update the owner's reward balance.
    ///
    /// This function is intentionally simple: it only checks whether the
    /// device is registered and then increments the owner's logical reward
    /// balance by a fixed amount. A production implementation would also:
    /// - perform additional sanity checks on the values,
    /// - possibly de-duplicate readings,
    /// - and call a Soroban token contract to transfer USDC/XLM.
    pub fn ingest_data_and_reward(
        env: Env,
        device_id: u64,
        temperature: i32,
        humidity: i32,
        timestamp: i64,
    ) -> i128 {
        // Read device registry
        let devices: Map<u64, Device> = env
            .storage()
            .instance()
            .get(&DEVICES)
            .unwrap_or(Map::new(&env));

        let device = match devices.get(device_id) {
            Some(d) => d,
            None => {
                // No reward if the device is not registered.
                return 0;
            }
        };

        // Basic validation example: ensure sensor data is within a plausible range.
        // These bounds are arbitrary and can be tuned for the use case.
        if temperature < -50 || temperature > 100 || humidity < 0 || humidity > 100 {
            return 0;
        }

        let _ = timestamp; // Reserved for future use (ordering / anti-replay).

        // Load existing rewards map
        let mut rewards: Map<Address, RewardBalance> = env
            .storage()
            .instance()
            .get(&REWARDS)
            .unwrap_or(Map::new(&env));

        let mut current = rewards
            .get(device.owner.clone())
            .unwrap_or(RewardBalance { amount: 0 });

        // Simple fixed reward per valid reading.
        let reward_increment: i128 = 1;
        current.amount += reward_increment;

        rewards.set(device.owner.clone(), current.clone());
        env.storage().instance().set(&REWARDS, &rewards);

        // NOTE: A real-world deployment would call into a Soroban token
        // contract here to transfer `reward_increment` units from a rewards
        // pool account to `device.owner`.

        current.amount
    }

    /// Query the current logical reward balance for a wallet address.
    pub fn get_reward_balance(env: Env, owner: Address) -> i128 {
        let rewards: Map<Address, RewardBalance> = env
            .storage()
            .instance()
            .get(&REWARDS)
            .unwrap_or(Map::new(&env));

        rewards
            .get(owner)
            .unwrap_or(RewardBalance { amount: 0 })
            .amount
    }
}

mod test;













/* --- CONTOH SCRIPT ---

pub fn get_notes(env: Env) -> Vec<Note> {
    // 1. ambil data notes dari storage
    return env.storage().instance().get(&NOTE_DATA).unwrap_or(Vec::new(&env));
}

// Fungsi untuk membuat note baru
pub fn create_note(env: Env, title: String, content: String) -> String {
    // 1. ambil data notes dari storage
    let mut notes: Vec<Note> = env.storage().instance().get(&NOTE_DATA).unwrap_or(Vec::new(&env));
    
    // 2. Buat object note baru
    let note = Note {
        id: env.prng().gen::<u64>(),
        title: title,
        content: content,
    };
    
    // 3. tambahkan note baru ke notes lama
    notes.push_back(note);
    
    // 4. simpan notes ke storage
    env.storage().instance().set(&NOTE_DATA, &notes);
    
    return String::from_str(&env, "Notes berhasil ditambahkan");
}

// Fungsi untuk menghapus notes berdasarkan id
pub fn delete_note(env: Env, id: u64) -> String {
    // 1. ambil data notes dari storage 
    let mut notes: Vec<Note> = env.storage().instance().get(&NOTE_DATA).unwrap_or(Vec::new(&env));

    // 2. cari index note yang akan dihapus menggunakan perulangan
    for i in 0..notes.len() {
        if notes.get(i).unwrap().id == id {
            notes.remove(i);

            env.storage().instance().set(&NOTE_DATA, &notes);
            return String::from_str(&env, "Berhasil hapus notes");
        }
    }

    return String::from_str(&env, "Notes tidak ditemukan")
}


*/
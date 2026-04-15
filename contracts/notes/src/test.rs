#![cfg(test)]
extern crate std;

use super::*;
use soroban_sdk::{Address, Env, String};

#[test]
fn register_device_and_ingest_data_rewards_owner() {
	let env = Env::default();
	let contract_id = env.register(NotesContract, ());
	let client = NotesContractClient::new(&env, &contract_id);

	// Use a well-known placeholder Stellar address for tests.
	let owner_str = String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF");
	let owner = Address::from_string(&owner_str);
	let device_id: u64 = 1;

	client.register_device(&device_id, &owner);

	// First valid reading should yield a positive reward.
	let reward_after_first = client.ingest_data_and_reward(&device_id, &25, &60, &1_700_000_000);
	assert_eq!(reward_after_first, 1);

	// A second valid reading should accumulate rewards.
	let reward_after_second = client.ingest_data_and_reward(&device_id, &26, &55, &1_700_000_100);
	assert_eq!(reward_after_second, 2);

	let balance = client.get_reward_balance(&owner);
	assert_eq!(balance, 2);
}

#[test]
fn ingest_data_with_unregistered_device_yields_no_reward() {
	let env = Env::default();
	let contract_id = env.register(NotesContract, ());
	let client = NotesContractClient::new(&env, &contract_id);

	let device_id: u64 = 9999;
	let reward = client.ingest_data_and_reward(&device_id, &25, &50, &1_700_000_000);
	assert_eq!(reward, 0);
}

#[test]
fn ingest_data_with_invalid_values_yields_no_reward() {
	let env = Env::default();
	let contract_id = env.register(NotesContract, ());
	let client = NotesContractClient::new(&env, &contract_id);

	let owner_str = String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF");
	let owner = Address::from_string(&owner_str);
	let device_id: u64 = 2;
	client.register_device(&device_id, &owner);

	// Temperature too low
	let reward = client.ingest_data_and_reward(&device_id, &-100, &50, &1_700_000_000);
	assert_eq!(reward, 0);

	// Humidity too high
	let reward = client.ingest_data_and_reward(&device_id, &25, &200, &1_700_000_000);
	assert_eq!(reward, 0);

	let balance = client.get_reward_balance(&owner);
	assert_eq!(balance, 0);
}

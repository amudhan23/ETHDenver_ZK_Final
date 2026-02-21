#![no_main]
use risc0_zkvm::guest::env;
use alloy_primitives::{Address, B256, U256};
use alloy_sol_types::SolValue; // This handles the exact Solidity abi.encode format

risc0_zkvm::guest::entry!(main);

fn main() {
    // 1. Read the inputs sent from the host
    let request_id: U256 = env::read();
    let random_num: B256 = env::read();
    let participants: Vec<Address> = env::read();

    // 2. Execute the Sortition/Raffle Logic
    // For your MSCS demo, we do a simple modulo selection using the random bytes
    let rand_byte = random_num[0] as usize;
    let winner_index = rand_byte % participants.len();
    let winner = participants[winner_index];
    
    let winners = vec![winner];

    // 3. Encode the journal EXACTLY as Solidity expects: (uint256, bytes32, address[])
    let journal_tuple = (request_id, random_num, winners);
    let journal_encoded = journal_tuple.abi_encode();

    // 4. Commit the ABI-encoded bytes to the journal
    env::commit_slice(&journal_encoded);
}
use alloy_primitives::{address, B256, U256, Address};
use std::str::FromStr;
use methods::{METHODS_GUEST_ELF, METHODS_GUEST_ID};
use risc0_zkvm::{default_prover, ExecutorEnv, ProverOpts, VerifierContext};

fn main() {
    // 1. The exact data from your successful Base Sepolia deployment!
    let request_id = U256::from(1);
    let random_num = B256::from_str("0x519965fb69ebd412df060a5e3c3488202461cde1d2acce058108a5708b3ac967").unwrap();
    
    // Some dummy addresses for the raffle
    let participants: Vec<Address> = vec![
        address!("1111111111111111111111111111111111111111"),
        address!("2222222222222222222222222222222222222222"),
        address!("3333333333333333333333333333333333333333"),
    ];

    // 2. Load the inputs into the environment
    let env = ExecutorEnv::builder()
        .write(&request_id).unwrap()
        .write(&random_num).unwrap()
        .write(&participants).unwrap()
        .build()
        .unwrap();

    println!("Generating Groth16 ZK Proof... This will take a few minutes.");

    // 3. Generate the Groth16 SNARK proof (Required for on-chain Solidity verification)
    let opts = ProverOpts::groth16();
    let prover = default_prover();
    let receipt = prover
        .prove_with_ctx(
            env,
            &VerifierContext::default(),
            METHODS_GUEST_ELF, 
            &opts,
        )
        .unwrap()
        .receipt;

    // ==========================================
    // 4. LOCAL CRYPTOGRAPHIC VERIFICATION
    // ==========================================
    receipt.verify(METHODS_GUEST_ID).expect("❌ PROOF VERIFICATION FAILED");
    println!("✅ ZK-PROOF MATHEMATICALLY VERIFIED LOCALLY!");
    // ==========================================

    // 5. Extract the Journal and the Seal (Proof)
    let journal_hex = hex::encode(&receipt.journal.bytes);
    let seal_hex = hex::encode(receipt.inner.groth16().unwrap().seal.clone());

    println!("==================================================");
    println!("🎉 PROOF GENERATED SUCCESSFULLY 🎉");
    println!("==================================================");
    println!("JOURNAL_HEX:\n0x{}", journal_hex);
    println!("--------------------------------------------------");
    println!("SEAL_HEX:\n0x{}", seal_hex);
    println!("==================================================");

    // Use bytemuck to safely cast the u32 array into a u8 byte array for the hex encoder
    println!("IMAGE_ID: 0x{}", hex::encode(bytemuck::cast::<[u32; 8], [u8; 32]>(METHODS_GUEST_ID)));
}
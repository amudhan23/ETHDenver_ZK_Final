# ZK-Sortition: Trustless DAO Committee Selection (zkVM Logic)

This repository contains the core Zero-Knowledge Proof (ZKP) logic for **ZK-Sortition**, a protocol designed for mathematically fair and cryptographically verifiable committee selection in decentralized governance. This module is built using the **RISC Zero v3.0.5 zkVM**.

## 🚀 Overview

The ZK-Sortition protocol moves the computationally heavy selection logic off-chain to save on L2 gas costs while maintaining full trustlessness.
* **Mathematical Fairness**: Selection is governed by a secure Rust circuit rather than a centralized script.
* **ZK-Verification**: Generates a Groth16 SNARK proof that can be settled trustlessly on **Base Sepolia**.
* **EVM Interoperability**: Implements a custom journal format to solve the **Serde-vs-ABI** padding mismatch, ensuring seamless settlement on the EVM.

## 📂 Directory Structure

```text
zk-logic
├── host/src/main.rs      <-- [Prover Engine: Sets up environment and executes guest]
└── methods
    └── guest/src/main.rs <-- [Sortition Circuit: Core cryptographic logic for selection]
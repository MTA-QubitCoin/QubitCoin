# QubitCoin (QBC) Whitepaper v2.0 (v10.0 Engine)
**Author:** MTA | **Year:** 2026

## 1. Introduction
Bitcoin introduced digital scarcity, but failed at privacy and future-proofing. QubitCoin (QBC) is the next evolution: a private, quantum-resistant, and eco-friendly digital cash system.

## 2. Tokenomics
- **Total Supply:** 10,000,000 QBC (Hard Cap).
- **Block Time:** 3 Minutes.
- **Block Reward:** Starts at 5 QBC, halving every 210,000 blocks (~4 years).
- **Fees:** 100% to Miners/Validators. No burn mechanism.

## 3. QubitShield (Privacy Protocol - v10.0)
Unlike Bitcoin's transparent ledger, QubitCoin utilizes **Elliptic Curve Diffie-Hellman (ECDH)** combined with **AES-256-GCM** encryption.
- **Encryption:** When a transaction is created, the amount is encrypted using a shared secret derived from the sender's ephemeral key and the receiver's public key.
- **Decryption:** Only the receiver, possessing the corresponding private key, can derive the shared secret and decrypt the exact amount.
- **Result:** The blockchain only stores mathematical gibberish. Total financial privacy is guaranteed.

## 4. Hybrid Consensus (The 45-Year Plan)
- **Phase 1 (PoW):** CPU-only mining to ensure fair distribution.
- **Phase 2 (PoS):** After 10M coins are mined, the network transitions to Proof of Stake. Validators lock 1000 QBC to secure the network, earning transaction fees. Includes an "Emergency PoW Fallback" to prevent network death.

## 5. Roadmap
- [x] Phase 1: Core Engine & Tokenomics (Rust)
- [x] Phase 2: Web Wallet & P2P Networking
- [x] Phase 3: QubitShield Implementation & Decryption Proof (v10.0)
- [ ] Phase 4: Silent Launch & Mainnet Alpha

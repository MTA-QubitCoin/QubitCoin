use ed25519_dalek::{SigningKey, VerifyingKey, Signer};
use sha3::{Sha3_512, Digest};
use aes_gcm::{Aes256Gcm, Key, Nonce, KeyInit};
use aes_gcm::aead::Aead;
use std::io::{self, BufRead};
use std::time::{SystemTime, UNIX_EPOCH, Instant};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

// ==========================================
// 1. QUBITCOIN TOKENOMICS & GENESIS
// ==========================================
const MAX_SUPPLY: f64 = 10_000_000.0;
const INITIAL_REWARD: f64 = 5.0;
const HALVING_INTERVAL: u64 = 210_000;
const MINING_DIFFICULTY: u32 = 5; // 5 zeros (takes ~1-2 seconds on phone)
const GENESIS_MSG: &str = "Your money, your rules. No banks, no borders, no surveillance. The era of digital sovereignty is now. - MTA, 2026";

// ==========================================
// 2. CRYPTOGRAPHY & QUBITSHIELD (Privacy)
// ==========================================
struct Wallet {
    name: String,
    signing_key: SigningKey,
    verifying_key: VerifyingKey,
    x25519_secret: [u8; 32],
    x25519_public: [u8; 32],
}

impl Wallet {
    fn new(name: &str) -> Self {
        let mut secret_bytes = [0u8; 32];
        rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut secret_bytes);
        let mut x25519_bytes = [0u8; 32];
        rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut x25519_bytes);
        let x25519_public = x25519_dalek::x25519(x25519_bytes, x25519_dalek::X25519_BASEPOINT_BYTES);
        let signing_key = SigningKey::from_bytes(&secret_bytes);
        let verifying_key = signing_key.verifying_key();
        Wallet { name: name.to_string(), signing_key, verifying_key, x25519_secret: x25519_bytes, x25519_public }
    }
    fn get_address(&self) -> String { hex::encode(self.verifying_key.as_bytes()) }
    fn encrypt_amount(&self, receiver_x25519_pub: &[u8; 32], amount: f64) -> (Vec<u8>, [u8; 32]) {
        let mut ephemeral_secret = [0u8; 32];
        rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut ephemeral_secret);
        let ephemeral_public = x25519_dalek::x25519(ephemeral_secret, x25519_dalek::X25519_BASEPOINT_BYTES);
        let shared_secret = x25519_dalek::x25519(ephemeral_secret, *receiver_x25519_pub);
        let key = Key::<Aes256Gcm>::from(shared_secret);
        let cipher = Aes256Gcm::new(&key);
        let nonce = Nonce::from([0u8; 12]);
        let ciphertext = cipher.encrypt(&nonce, amount.to_string().as_bytes()).expect("Encryption failed!");
        (ciphertext, ephemeral_public)
    }
}

// ==========================================
// 3. TRANSACTION & BLOCK
// ==========================================
#[derive(Clone, Debug)]
struct Transaction {
    sender_address: String,
    receiver_address: String,
    encrypted_amount: Vec<u8>,
    ephemeral_pub_key: [u8; 32],
    signature: String,
}

impl Transaction {
    fn new(sender: &Wallet, receiver: &Wallet, amount: f64) -> Self {
        let data_to_sign = format!("{}{}{}", sender.get_address(), receiver.get_address(), amount);
        let signature = hex::encode(sender.signing_key.sign(data_to_sign.as_bytes()).to_bytes());
        let (encrypted_amount, ephemeral_pub_key) = sender.encrypt_amount(&receiver.x25519_public, amount);
        Transaction { sender_address: sender.get_address(), receiver_address: receiver.get_address(), encrypted_amount, ephemeral_pub_key, signature }
    }
    fn hash_tx(&self) -> String {
        let mut h = Sha3_512::new();
        h.update(self.sender_address.as_bytes());
        h.update(self.receiver_address.as_bytes());
        h.update(&self.encrypted_amount);
        h.update(&self.ephemeral_pub_key);
        hex::encode(h.finalize())
    }
}

fn calculate_merkle_root(txs: &[Transaction]) -> String {
    if txs.is_empty() { return "0".to_string(); }
    let mut hashes: Vec<String> = txs.iter().map(|t| t.hash_tx()).collect();
    while hashes.len() > 1 {
        if hashes.len() % 2 != 0 { hashes.push(hashes.last().unwrap().clone()); }
        let mut next = Vec::new();
        for i in (0..hashes.len()).step_by(2) {
            let mut h = Sha3_512::new();
            h.update(hashes[i].as_bytes());
            h.update(hashes[i+1].as_bytes());
            next.push(hex::encode(h.finalize()));
        }
        hashes = next;
    }
    hashes[0].clone()
}

#[derive(Clone)]
struct Block {
    index: u64, timestamp: u64, data: String, merkle_root: String,
    previous_hash: String, hash: String, nonce: u64,
}

impl Block {
    fn calculate_hash(&self) -> String {
        let mut h = Sha3_512::new();
        h.update(self.index.to_string().as_bytes());
        h.update(self.timestamp.to_string().as_bytes());
        h.update(self.data.as_bytes());
        h.update(self.merkle_root.as_bytes());
        h.update(self.previous_hash.as_bytes());
        h.update(self.nonce.to_string().as_bytes());
        hex::encode(h.finalize())
    }
    fn mine_block(&mut self, difficulty: u32) {
        let target = "0".repeat(difficulty as usize);
        loop {
            self.hash = self.calculate_hash();
            if self.hash.starts_with(&target) { return; }
            self.nonce += 1;
        }
    }
}

// ==========================================
// 4. MAIN: MULTI-THREADED BITCOIN ENGINE
// ==========================================
fn main() {
    println!("🚀 QubitCoin Core v11.0 (Real Bitcoin Engine)");
    println!("Architect: MTA | Continuous Mining | QubitShield\n");

    let mta_wallet = Wallet::new("MTA");
    let receiver_wallet = Wallet::new("Alice");

    // Genesis Block
    let genesis = Block {
        index: 0, timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
        data: GENESIS_MSG.to_string(), merkle_root: "0".to_string(),
        previous_hash: "0".to_string(), hash: "0".to_string(), nonce: 0,
    };
    let mut genesis_clone = genesis;
    genesis_clone.hash = genesis_clone.calculate_hash();

    // Shared State (Thread-safe)
    let chain = Arc::new(Mutex::new(vec![genesis_clone]));
    let mempool = Arc::new(Mutex::new(Vec::<Transaction>::new()));
    let running = Arc::new(AtomicBool::new(true));

    println!("👛 MTA Wallet: {}...", &mta_wallet.get_address()[..20]);
    println!("🕵️ QubitShield: ACTIVE | Difficulty: {} zeros\n", MINING_DIFFICULTY);

    // ==========================================
    // THREAD 1: THE MINING FACTORY (Never Stops)
    // ==========================================
    let c_clone = Arc::clone(&chain);
    let m_clone = Arc::clone(&mempool);
    let r_clone = Arc::clone(&running);

    let miner_handle = thread::spawn(move || {
        while r_clone.load(Ordering::Relaxed) {
            let start = Instant::now();
            
            // Lock mempool to get transactions
            let mut mempool_lock = m_clone.lock().unwrap();
            let txs = mempool_lock.clone();
            let merkle = calculate_merkle_root(&txs);
            let tx_count = txs.len();
            mempool_lock.clear(); // Clear mempool
            drop(mempool_lock);   // Release lock so CLI can add more

            // Lock chain to get last block
            let chain_lock = c_clone.lock().unwrap();
            let last_block = chain_lock.last().unwrap();
            let new_index = last_block.index + 1;
            let last_hash = last_block.hash.clone();
            drop(chain_lock);     // Release lock

            // Create and Mine Block
            let mut new_block = Block {
                index: new_index,
                timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
                data: if tx_count > 0 { format!("TXs: {} | Reward: {}", tx_count, INITIAL_REWARD) } else { format!("Empty Block | Reward: {}", INITIAL_REWARD) },
                merkle_root: merkle,
                previous_hash: last_hash,
                hash: String::new(),
                nonce: 0,
            };

            new_block.mine_block(MINING_DIFFICULTY);
            let time_taken = start.elapsed();

            // Add to chain
            let mut chain_lock = c_clone.lock().unwrap();
            chain_lock.push(new_block.clone());
            drop(chain_lock);

            println!("⛏️ Block #{} mined in {:?}! Hash: {}... | TXs: {}", 
                new_block.index, time_taken, &new_block.hash[..15], tx_count);
            
            // Small sleep to prevent 100% CPU overheating
            thread::sleep(std::time::Duration::from_millis(100));
        }
    });

    // ==========================================
    // THREAD 2: CLI MANAGER (Listens to You)
    // ==========================================
    let stdin = io::stdin();
    println!("\n--- QubitCoin Node Active ---");
    println!("Type 'send <amount>' to send to Alice");
    println!("Type 'chain' to view chain length");
    println!("Type 'exit' to stop the node\n");

    for line in stdin.lock().lines() {
        let input = line.unwrap().trim().to_string();
        if input.is_empty() { continue; }

        if input == "exit" {
            println!("🛑 Shutting down mining threads...");
            running.store(false, Ordering::Relaxed);
            break;
        } else if input == "chain" {
            let chain_lock = chain.lock().unwrap();
            println!("📊 Chain Length: {} blocks", chain_lock.len());
        } else if input.starts_with("send ") {
            let parts: Vec<&str> = input.split_whitespace().collect();
            if parts.len() == 2 {
                if let Ok(amount) = parts[1].parse::<f64>() {
                    let tx = Transaction::new(&mta_wallet, &receiver_wallet, amount);
                    println!("📩 Transaction queued in Mempool: {} QBC (Encrypted)", amount);
                    let mut mempool_lock = mempool.lock().unwrap();
                    mempool_lock.push(tx);
                } else {
                    println!("❌ Invalid amount.");
                }
            }
        } else {
            println!("❓ Unknown command. Try 'send 10', 'chain', or 'exit'.");
        }
    }

    // Wait for miner thread to finish cleanly
    let _ = miner_handle.join();
    println!("👋 QubitCoin Node stopped. Jai Hind!");
}

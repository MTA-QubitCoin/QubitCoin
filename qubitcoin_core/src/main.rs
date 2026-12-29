use ed25519_dalek::{SigningKey, VerifyingKey, Signer};
use sha3::{Sha3_512, Digest};
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH, Instant};

// ==========================================
// 1. QUBITCOIN TOKENOMICS CONSTANTS
// ==========================================
const MAX_SUPPLY: f64 = 10_000_000.0;
const INITIAL_REWARD: f64 = 5.0;
const HALVING_INTERVAL: u64 = 210_000; // Har 4 saal (approx)
const GENESIS_MSG: &str = "Your money, your rules. No banks, no borders, no surveillance. The era of digital sovereignty is now. - MTA, 2026";

// ==========================================
// 2. CRYPTOGRAPHY & WALLET
// ==========================================
struct Wallet {
    signing_key: SigningKey,
    verifying_key: VerifyingKey,
    quantum_seed: [u8; 32],
}

impl Wallet {
    fn new() -> Self {
        let mut secret_bytes = [0u8; 32];
        rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut secret_bytes);
        let mut quantum_seed = [0u8; 32];
        rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut quantum_seed);

        let signing_key = SigningKey::from_bytes(&secret_bytes);
        let verifying_key = signing_key.verifying_key();
        Wallet { signing_key, verifying_key, quantum_seed }
    }

    fn get_address(&self) -> String { hex::encode(self.verifying_key.as_bytes()) }

    fn sign_transaction(&self, data: &str) -> String {
        hex::encode(self.signing_key.sign(data.as_bytes()).to_bytes())
    }
}

// ==========================================
// 3. TRANSACTION & MERKLE TREE
// ==========================================
#[derive(Clone, Debug)]
struct Transaction {
    sender: String,
    receiver: String,
    amount: f64,
    signature: String,
}

impl Transaction {
    fn new(sender: &Wallet, receiver: String, amount: f64) -> Self {
        let data = format!("{}{}{}", sender.get_address(), receiver, amount);
        Transaction {
            sender: sender.get_address(),
            receiver,
            amount,
            signature: sender.sign_transaction(&data),
        }
    }

    fn hash_tx(&self) -> String {
        let mut h = Sha3_512::new();
        h.update(self.sender.as_bytes());
        h.update(self.receiver.as_bytes());
        h.update(self.amount.to_string().as_bytes());
        h.update(self.signature.as_bytes());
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

// ==========================================
// 4. BLOCK & MINING (WITH HALVING)
// ==========================================
struct Block {
    index: u64,
    timestamp: u64,
    data: String, // Genesis message or TX summary
    merkle_root: String,
    previous_hash: String,
    hash: String,
    nonce: u64,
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
        let start = Instant::now();
        loop {
            self.hash = self.calculate_hash();
            if self.hash.starts_with(&target) {
                println!("⛏️ Block #{} mined in {:?}! Hash: {}...", self.index, start.elapsed(), &self.hash[..15]);
                return;
            }
            self.nonce += 1;
        }
    }
}

// ==========================================
// 5. TOKENOMICS ENGINE
// ==========================================
fn get_block_reward(height: u64) -> f64 {
    let halvings = height / HALVING_INTERVAL;
    if halvings >= 64 { return 0.0; } // Safety cap
    INITIAL_REWARD / (2u64.pow(halvings as u32) as f64)
}

fn get_total_supply(chain: &[Block]) -> f64 {
    let mut supply = 0.0;
    for block in chain {
        if block.index == 0 { continue; } // Genesis has no reward
        supply += get_block_reward(block.index);
    }
    supply
}

// ==========================================
// 6. MAIN CLI
// ==========================================
fn main() {
    println!("🚀 QubitCoin Core v9.0 (Tokenomics Engine)");
    println!("Architect: MTA | 10M Cap | QubitShield Ready\n");

    let wallet = Wallet::new();
    println!("👛 MTA Wallet: {}...", &wallet.get_address()[..20]);

    // Create Genesis Block (Block 0)
    let mut genesis = Block {
        index: 0,
        timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
        data: GENESIS_MSG.to_string(),
        merkle_root: "0".to_string(),
        previous_hash: "0".to_string(),
        hash: "0".to_string(),
        nonce: 0,
    };
    genesis.hash = genesis.calculate_hash();

    let mut chain = vec![genesis];
    let mut pending_txs: Vec<Transaction> = Vec::new();

    println!("\n📜 GENESIS BLOCK LOCKED:");
    println!("\"{}\"\n", GENESIS_MSG);

    loop {
        let current_supply = get_total_supply(&chain);
        let current_reward = get_block_reward(chain.len() as u64);
        let next_halving = (chain.len() as u64 / HALVING_INTERVAL + 1) * HALVING_INTERVAL;

        println!("--- QubitCoin Dashboard ---");
        println!("📊 Supply: {:.2} / {:.0} M QBC", current_supply, MAX_SUPPLY);
        println!("💰 Current Reward: {:.4} QBC | Next Halving: Block #{}", current_reward, next_halving);
        println!("1. 💸 Send QBC");
        println!("2. ⛏️ Mine Block (3 Min Target)");
        println!("3. 🔍 View Genesis");
        println!("0. 🚪 Exit");
        
        print!("Enter choice: "); io::stdout().flush().unwrap();
        let mut choice = String::new(); io::stdin().read_line(&mut choice).unwrap();
        let choice = choice.trim();

        match choice {
            "1" => {
                if current_supply >= MAX_SUPPLY { println!("❌ MAX SUPPLY REACHED! Mining stopped."); continue; }
                print!("Receiver: "); io::stdout().flush().unwrap();
                let mut recv = String::new(); io::stdin().read_line(&mut recv).unwrap();
                print!("Amount: "); io::stdout().flush().unwrap();
                let mut amt = String::new(); io::stdin().read_line(&mut amt).unwrap();
                let amount: f64 = amt.trim().parse().unwrap_or(0.0);
                if amount > 0.0 {
                    let tx = Transaction::new(&wallet, recv.trim().to_string(), amount);
                    println!("🔐 Transaction Signed (QubitShield Ready)!");
                    pending_txs.push(tx);
                }
            },
            "2" => {
                if current_supply >= MAX_SUPPLY { println!("🚫 10 Million QBC Limit Reached! Transition to PoS."); break; }
                if pending_txs.is_empty() { println!("⚠️ No pending TXs."); continue; }
                
                let merkle = calculate_merkle_root(&pending_txs);
                let last_hash = chain.last().unwrap().hash.clone();
                let reward = get_block_reward(chain.len() as u64);
                
                let mut new_block = Block {
                    index: chain.len() as u64,
                    timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
                    data: format!("Mined {} QBC | TXs: {}", reward, pending_txs.len()),
                    merkle_root: merkle, previous_hash: last_hash, hash: String::new(), nonce: 0,
                };
                
                new_block.mine_block(3);
                chain.push(new_block);
                pending_txs.clear();
                println!("🎉 Block Added! Reward: {:.4} QBC", reward);
            },
            "3" => {
                println!("\n📜 GENESIS MESSAGE:");
                println!("{}\n", chain[0].data);
            },
            "0" => { println!("👋 Shutting down QubitCoin Core. Jai Hind!"); break; },
            _ => println!("❌ Invalid choice."),
        }
    }
}

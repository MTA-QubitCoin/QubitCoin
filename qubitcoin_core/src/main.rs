use sha3::{Sha3_512, Digest};
use std::time::{SystemTime, UNIX_EPOCH, Instant};

struct Block {
    index: u64,
    timestamp: u64,
    data: String,
    previous_hash: String,
    hash: String,
    nonce: u64,
}

impl Block {
    fn create_genesis() -> Self {
        let mut genesis = Block {
            index: 0,
            timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
            data: String::from("QubitCoin Genesis by MTA - Rust Core"),
            previous_hash: String::from("0"),
            hash: String::from("0"),
            nonce: 0,
        };
        genesis.hash = genesis.calculate_hash();
        genesis
    }

    fn calculate_hash(&self) -> String {
        let mut hasher = Sha3_512::new();
        hasher.update(self.index.to_string().as_bytes());
        hasher.update(self.timestamp.to_string().as_bytes());
        hasher.update(self.data.as_bytes());
        hasher.update(self.previous_hash.as_bytes());
        hasher.update(self.nonce.to_string().as_bytes());
        let result = hasher.finalize();
        hex::encode(result)
    }

    // ⛏️ PROOF OF WORK MINING LOGIC
    fn mine_block(&mut self, difficulty: u32) {
        let target = "0".repeat(difficulty as usize);
        let start = Instant::now(); // Timer start
        let mut hashes = 0u64;

        println!("⛏️ Mining Block #{} with difficulty {}...", self.index, difficulty);

        loop {
            self.hash = self.calculate_hash();
            hashes += 1;

            // Check if hash starts with required zeros
            if self.hash.starts_with(&target) {
                let duration = start.elapsed();
                println!("✅ Block Mined Successfully!");
                println!("⏱️ Time taken: {:?}", duration);
                println!("⚡ Total Hashes calculated: {}", hashes);
                return;
            }
            self.nonce += 1;
        }
    }

    fn print_block(&self) {
        println!("---------------------------------");
        println!("Block Index: {}", self.index);
        println!("Timestamp: {}", self.timestamp);
        println!("Data: {}", self.data);
        println!("Nonce: {}", self.nonce);
        println!("Hash: {}", self.hash);
        println!("---------------------------------");
    }
}

fn main() {
    println!("🚀 QubitCoin Rust Core Initialized!");
    println!("Architect: MTA | Language: Rust (Memory Safe)");
    println!("=========================================\n");
    
    // 1. Genesis Block
    let genesis = Block::create_genesis();
    println!("👉 Genesis Block Details:");
    genesis.print_block();
    
    // 2. Create Block 1
    let mut block1 = Block {
        index: 1,
        timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
        data: String::from("MTA sends 5 QBC to Alice (First Transaction)"),
        previous_hash: genesis.hash,
        hash: String::from("0"),
        nonce: 0,
    };

    // 3. Mine Block 1 (Difficulty 3)
    println!("\n👉 Starting Proof of Work Mining...");
    block1.mine_block(3);
    
    println!("\n👉 Mined Block #1 Details:");
    block1.print_block();
    
    println!("✅ Rust Core: SHA3-512 Hashing & Proof of Work Active!");
}

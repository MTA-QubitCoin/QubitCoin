use sha3::{Sha3_512, Digest};
use std::io;
use std::time::{SystemTime, UNIX_EPOCH, Instant};

// ==========================================
// 1. TRANSACTION & MERKLE TREE LOGIC
// ==========================================
#[derive(Clone, Debug)]
struct Transaction {
    sender: String,
    receiver: String,
    amount: f64,
}

impl Transaction {
    fn new(sender: String, receiver: String, amount: f64) -> Self {
        Transaction { sender, receiver, amount }
    }

    // Transaction ka individual hash
    fn hash_tx(&self) -> String {
        let mut hasher = Sha3_512::new();
        hasher.update(self.sender.as_bytes());
        hasher.update(self.receiver.as_bytes());
        hasher.update(self.amount.to_string().as_bytes());
        hex::encode(hasher.finalize())
    }
}

// 🌳 MERKLE TREE IMPLEMENTATION (Bitcoin Style)
fn calculate_merkle_root(transactions: &[Transaction]) -> String {
    if transactions.is_empty() {
        return "0".to_string();
    }

    // Step 1: Sabhi transactions ka hash nikalo
    let mut hashes: Vec<String> = transactions.iter().map(|tx| tx.hash_tx()).collect();

    // Step 2: Jab tak ek Root Hash na bache, pairs ko hash karte raho
    while hashes.len() > 1 {
        // Agar odd number hai, toh last hash ko duplicate kar do
        if hashes.len() % 2 != 0 {
            hashes.push(hashes.last().unwrap().clone());
        }
        
        let mut new_level = Vec::new();
        for i in (0..hashes.len()).step_by(2) {
            let mut hasher = Sha3_512::new();
            hasher.update(hashes[i].as_bytes());
            hasher.update(hashes[i + 1].as_bytes());
            new_level.push(hex::encode(hasher.finalize()));
        }
        hashes = new_level;
    }
    
    hashes[0].clone() // Yeh hai aapka Merkle Root!
}

// ==========================================
// 2. BLOCK STRUCTURE
// ==========================================
struct Block {
    index: u64,
    timestamp: u64,
    merkle_root: String, // Ab hum transactions ki jagah Merkle Root store karenge
    previous_hash: String,
    hash: String,
    nonce: u64,
}

impl Block {
    fn calculate_hash(&self) -> String {
        let mut hasher = Sha3_512::new();
        hasher.update(self.index.to_string().as_bytes());
        hasher.update(self.timestamp.to_string().as_bytes());
        hasher.update(self.merkle_root.as_bytes());
        hasher.update(self.previous_hash.as_bytes());
        hasher.update(self.nonce.to_string().as_bytes());
        hex::encode(hasher.finalize())
    }

    fn mine_block(&mut self, difficulty: u32) {
        let target = "0".repeat(difficulty as usize);
        let start = Instant::now();
        println!("⛏️ Mining Block #{}...", self.index);
        
        loop {
            self.hash = self.calculate_hash();
            if self.hash.starts_with(&target) {
                let duration = start.elapsed();
                println!("✅ Block Mined in {:?}! Hash: {}...", duration, &self.hash[..15]);
                return;
            }
            self.nonce += 1;
        }
    }
}

// ==========================================
// 3. BLOCKCHAIN & MENU LOGIC
// ==========================================
struct Blockchain {
    chain: Vec<Block>,
    difficulty: u32,
    pending_transactions: Vec<Transaction>,
    miner_reward: f64,
}

impl Blockchain {
    fn new(difficulty: u32) -> Self {
        Blockchain {
            chain: vec![Blockchain::create_genesis()],
            difficulty,
            pending_transactions: Vec::new(),
            miner_reward: 5.0,
        }
    }

    fn create_genesis() -> Block {
        Block {
            index: 0, timestamp: 0, merkle_root: "0".to_string(),
            previous_hash: "0".to_string(), hash: "0".to_string(), nonce: 0,
        }
    }

    fn get_latest_block(&self) -> &Block {
        self.chain.last().unwrap()
    }

    fn add_transaction(&mut self, tx: Transaction) {
        self.pending_transactions.push(tx);
        println!("💸 Transaction added to Mempool! Pending: {}", self.pending_transactions.len());
    }

    fn mine_pending_transactions(&mut self, miner_address: String) {
        let merkle = calculate_merkle_root(&self.pending_transactions);
        
        let mut new_block = Block {
            index: self.chain.len() as u64,
            timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
            merkle_root: merkle,
            previous_hash: self.get_latest_block().hash.clone(),
            hash: String::new(),
            nonce: 0,
        };

        // Miner Reward
        let reward_tx = Transaction::new("NETWORK".to_string(), miner_address, self.miner_reward);
        new_block.mine_block(self.difficulty);
        
        // Reward ko bhi Merkle tree mein add karne ke liye, hum next block ke liye pending mein daal sakte hain, 
        // lekin simplicity ke liye yahan block push kar rahe hain.
        self.chain.push(new_block);
        self.pending_transactions.clear();
        println!("🎉 Block successfully added to Chain!");
    }

    fn is_chain_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];
            if current.hash != current.calculate_hash() || current.previous_hash != previous.hash {
                println!("❌ FAIL: Blockchain is compromised!");
                return false;
            }
        }
        println!("✅ SUCCESS: Blockchain is 100% Valid and Secure!");
        true
    }

    fn get_balance(&self, address: String) -> f64 {
        let mut balance = 0.0;
        // Note: Real blockchain UTXO use karta hai, yahan simple ledger hai
        for block in &self.chain {
            // Block ke transactions ko humne clear kar diya tha, isliye yeh sirf demonstration ke liye hai.
            // Real implementation mein transactions block ke andar store hote hain.
        }
        balance
    }
}

// ==========================================
// 4. INTERACTIVE CLI MENU
// ==========================================
fn main() {
    let mut qbc = Blockchain::new(3); // Difficulty 3
    println!("🚀 QubitCoin Rust Core v3.0 (Merkle Tree + Interactive CLI)");
    println!("Architect: MTA | Type '0' to Exit\n");

    loop {
        println!("\n--- MTA Command Center ---");
        println!("1. 💸 Send QBC (Add Transaction)");
        println!("2. ⛏️ Mine Block (Process Mempool)");
        println!("3. 🛡️ Validate Chain Security");
        println!("4. 🔍 View Chain Info");
        println!("0. 🚪 Exit Node");
        
        print!("Enter choice: ");
        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();
        let choice = choice.trim();

        match choice {
            "1" => {
                print!("Sender Name: ");
                let mut sender = String::new(); io::stdin().read_line(&mut sender).unwrap();
                
                print!("Receiver Name: ");
                let mut receiver = String::new(); io::stdin().read_line(&mut receiver).unwrap();
                
                print!("Amount (QBC): ");
                let mut amount_str = String::new(); io::stdin().read_line(&mut amount_str).unwrap();
                let amount: f64 = amount_str.trim().parse().unwrap_or(0.0);

                if amount > 0.0 {
                    qbc.add_transaction(Transaction::new(
                        sender.trim().to_string(), 
                        receiver.trim().to_string(), 
                        amount
                    ));
                } else {
                    println!("❌ Invalid amount!");
                }
            },
            "2" => {
                print!("Miner Address (Your Name): ");
                let mut miner = String::new(); io::stdin().read_line(&mut miner).unwrap();
                qbc.mine_pending_transactions(miner.trim().to_string());
            },
            "3" => {
                qbc.is_chain_valid();
            },
            "4" => {
                println!("🔍 Chain Length: {} blocks", qbc.chain.len());
                println!("⏳ Pending Transactions: {}", qbc.pending_transactions.len());
                println!("🛡️ Difficulty: {}", qbc.difficulty);
            },
            "0" => {
                println!("👋 Shutting down QubitCoin Node. Jai Hind, MTA!");
                break;
            },
            _ => println!("❌ Invalid choice! Try again."),
        }
    }
}

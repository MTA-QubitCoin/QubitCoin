use sha3::{Sha3_512, Digest};
use std::time::{SystemTime, UNIX_EPOCH, Instant};

// ==========================================
// OPTION 2: WALLET & TRANSACTION STRUCTURE
// ==========================================
#[derive(Clone)]
struct Transaction {
    sender: String,
    receiver: String,
    amount: f64,
}

impl Transaction {
    fn new(sender: String, receiver: String, amount: f64) -> Self {
        Transaction { sender, receiver, amount }
    }
}

// ==========================================
// BLOCK STRUCTURE
// ==========================================
struct Block {
    index: u64,
    timestamp: u64,
    transactions: Vec<Transaction>,
    previous_hash: String,
    hash: String,
    nonce: u64,
}

impl Block {
    // Real SHA3-512 Hashing for Block + Transactions
    fn calculate_hash(&self) -> String {
        let mut hasher = Sha3_512::new();
        hasher.update(self.index.to_string().as_bytes());
        hasher.update(self.timestamp.to_string().as_bytes());
        
        // Hash all transactions inside the block
        for tx in &self.transactions {
            hasher.update(tx.sender.as_bytes());
            hasher.update(tx.receiver.as_bytes());
            hasher.update(tx.amount.to_string().as_bytes());
        }
        
        hasher.update(self.previous_hash.as_bytes());
        hasher.update(self.nonce.to_string().as_bytes());
        hex::encode(hasher.finalize())
    }

    // ⛏️ Proof of Work Mining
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
// BLOCKCHAIN & VALIDATION LOGIC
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
        let mut genesis = Block {
            index: 0,
            timestamp: 0,
            transactions: vec![],
            previous_hash: "0".to_string(),
            hash: "0".to_string(),
            nonce: 0,
        };
        genesis.hash = genesis.calculate_hash();
        genesis
    }

    fn get_latest_block(&self) -> &Block {
        self.chain.last().unwrap()
    }

    fn add_transaction(&mut self, tx: Transaction) {
        self.pending_transactions.push(tx);
    }

    fn mine_pending_transactions(&mut self, miner_address: String) {
        let mut new_block = Block {
            index: self.chain.len() as u64,
            timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
            transactions: self.pending_transactions.clone(),
            previous_hash: self.get_latest_block().hash.clone(),
            hash: String::new(),
            nonce: 0,
        };

        // Add Miner Reward Transaction
        let reward_tx = Transaction::new("NETWORK".to_string(), miner_address, self.miner_reward);
        new_block.transactions.push(reward_tx);

        new_block.mine_block(self.difficulty);
        self.chain.push(new_block);
        self.pending_transactions.clear();
    }

    // ==========================================
    // OPTION 1: CHAIN VALIDATION (Security Check)
    // ==========================================
    fn is_chain_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            // 1. Check if current block's hash is correct
            if current.hash != current.calculate_hash() {
                println!("❌ FAIL: Block #{} hash is invalid! (Hacked?)", current.index);
                return false;
            }

            // 2. Check if blocks are linked correctly
            if current.previous_hash != previous.hash {
                println!("❌ FAIL: Block #{} link is broken!", current.index);
                return false;
            }
        }
        println!("✅ SUCCESS: Blockchain is 100% Valid and Secure!");
        true
    }

    // ==========================================
    // OPTION 2: CHECK WALLET BALANCE
    // ==========================================
    fn get_balance(&self, address: String) -> f64 {
        let mut balance = 0.0;
        for block in &self.chain {
            for tx in &block.transactions {
                if tx.sender == address { balance -= tx.amount; }
                if tx.receiver == address { balance += tx.amount; }
            }
        }
        balance
    }
}

// ==========================================
// MAIN EXECUTION
// ==========================================
fn main() {
    println!("🚀 QubitCoin Rust Core v2.0 (Chain + Wallets)");
    println!("Architect: MTA | Language: Rust (Memory Safe)\n");

    // Create Blockchain with Difficulty 3
    let mut qbc = Blockchain::new(3);

    // 1. Add Transactions (Option 2)
    println!("💸 Creating Transactions...");
    qbc.add_transaction(Transaction::new("MTA".to_string(), "Alice".to_string(), 10.0));
    qbc.add_transaction(Transaction::new("Alice".to_string(), "Bob".to_string(), 4.0));
    println!("   → MTA sent 10 QBC to Alice");
    println!("   → Alice sent 4 QBC to Bob");

    // 2. Mine Block 1
    println!("\n⛏️ Mining Block 1...");
    qbc.mine_pending_transactions("MTA_Miner".to_string());

    // 3. Check Balances (Option 2)
    println!("\n💰 Checking Wallet Balances:");
    println!("   MTA Balance:       {} QBC", qbc.get_balance("MTA".to_string()));
    println!("   Alice Balance:     {} QBC", qbc.get_balance("Alice".to_string()));
    println!("   Bob Balance:       {} QBC", qbc.get_balance("Bob".to_string()));
    println!("   MTA_Miner Balance: {} QBC", qbc.get_balance("MTA_Miner".to_string()));

    // 4. Validate Chain (Option 1)
    println!("\n🛡️ Validating Blockchain Security...");
    qbc.is_chain_valid();
    
    println!("\n🎉 QubitCoin Rust Core Test Complete!");
}

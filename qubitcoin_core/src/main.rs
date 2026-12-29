use ed25519_dalek::{SigningKey, VerifyingKey, Signer};
use sha3::{Sha3_512, Digest};
use aes_gcm::{Aes256Gcm, Key, Nonce, KeyInit};
use aes_gcm::aead::Aead;
use std::io::{self, BufRead, Read, Write};
use std::time::{SystemTime, UNIX_EPOCH, Instant};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::net::{TcpListener, TcpStream};

// ==========================================
// 1. QUBITCOIN TOKENOMICS & GENESIS
// ==========================================
const MAX_SUPPLY: f64 = 10_000_000.0;
const INITIAL_REWARD: f64 = 5.0;
const HALVING_INTERVAL: u64 = 210_000;
const MINING_DIFFICULTY: u32 = 5; 
const P2P_PORT: u16 = 8081;
// Yahan apne doston ke Node ka IP aur Port dalenge (Abhi testing ke liye local loopback)
const PEERS: &[&str] = &["127.0.0.1:9090"]; 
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
    sender_address: String, receiver_address: String, encrypted_amount: Vec<u8>,
    ephemeral_pub_key: [u8; 32], signature: String,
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
        h.update(self.sender_address.as_bytes()); h.update(self.receiver_address.as_bytes());
        h.update(&self.encrypted_amount); h.update(&self.ephemeral_pub_key);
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
            h.update(hashes[i].as_bytes()); h.update(hashes[i+1].as_bytes());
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
        h.update(self.index.to_string().as_bytes()); h.update(self.timestamp.to_string().as_bytes());
        h.update(self.data.as_bytes()); h.update(self.merkle_root.as_bytes());
        h.update(self.previous_hash.as_bytes()); h.update(self.nonce.to_string().as_bytes());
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

    // 🌐 P2P NETWORK FORMATS
    fn to_network_string(&self) -> String {
        format!("{}|{}|{}|{}|{}|{}|{}", self.index, self.timestamp, self.data, self.merkle_root, self.previous_hash, self.nonce, self.hash)
    }
    fn from_network_string(s: &str) -> Option<Self> {
        let parts: Vec<&str> = s.split('|').collect();
        if parts.len() != 7 { return None; }
        Some(Block {
            index: parts[0].parse().ok()?, timestamp: parts[1].parse().ok()?, data: parts[2].to_string(),
            merkle_root: parts[3].to_string(), previous_hash: parts[4].to_string(),
            nonce: parts[5].parse().ok()?, hash: parts[6].to_string(),
        })
    }
}

// 🌐 P2P BROADCAST FUNCTION
fn broadcast_block(block: &Block, peers: &[String]) {
    let payload = format!("BLOCK:{}", block.to_network_string());
    for peer in peers {
        if let Ok(mut stream) = TcpStream::connect(peer) {
            let _ = stream.write_all(payload.as_bytes());
            println!("📡 Broadcasted Block #{} to {}", block.index, peer);
        } else {
            // Peer offline hai, koi baat nahi
        }
    }
}

// ==========================================
// 4. MAIN: P2P DECENTRALIZED NODE
// ==========================================
fn main() {
    println!("🚀 QubitCoin Core v12.0 (P2P Decentralized Node)");
    println!("Architect: MTA | Continuous Mining | QubitShield | Gossip Protocol\n");

    let mta_wallet = Wallet::new("MTA");
    let receiver_wallet = Wallet::new("Alice");

    let genesis = Block {
        index: 0, timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
        data: GENESIS_MSG.to_string(), merkle_root: "0".to_string(),
        previous_hash: "0".to_string(), hash: "0".to_string(), nonce: 0,
    };
    let mut genesis_clone = genesis;
    genesis_clone.hash = genesis_clone.calculate_hash();

    let chain = Arc::new(Mutex::new(vec![genesis_clone]));
    let mempool = Arc::new(Mutex::new(Vec::<Transaction>::new()));
    let running = Arc::new(AtomicBool::new(true));
    let peers: Vec<String> = PEERS.iter().map(|s| s.to_string()).collect();

    println!("👛 MTA Wallet: {}...", &mta_wallet.get_address()[..20]);
    println!("🌐 P2P Listener: Port {} | Peers: {:?}", P2P_PORT, peers);
    println!("🕵️ QubitShield: ACTIVE | Difficulty: {} zeros\n", MINING_DIFFICULTY);

    // ==========================================
    // THREAD 1: P2P LISTENER (Receives Blocks from Friends)
    // ==========================================
    let c_p2p = Arc::clone(&chain);
    thread::spawn(move || {
        let addr = format!("127.0.0.1:{}", P2P_PORT);
        let listener = TcpListener::bind(&addr).unwrap();
        println!("👂 Listening for incoming blocks on {}...", addr);
        
        for stream in listener.incoming() {
            if let Ok(mut stream) = stream {
                let mut buffer = [0; 4096];
                let n = stream.read(&mut buffer).unwrap_or(0);
                let msg = String::from_utf8_lossy(&buffer[..n]);
                
                if msg.starts_with("BLOCK:") {
                    let block_str = &msg[6..];
                    if let Some(new_block) = Block::from_network_string(block_str) {
                        let mut chain_lock = c_p2p.lock().unwrap();
                        let last = chain_lock.last().unwrap();
                        
                        // Validation: Check if it's the next block and hash matches
                        if new_block.index == last.index + 1 && new_block.previous_hash == last.hash {
                            // Re-calculate hash to ensure no tampering
                            if new_block.calculate_hash() == new_block.hash {
                                chain_lock.push(new_block.clone());
                                println!("✅ Received & Validated Block #{} from Peer!", new_block.index);
                            } else {
                                println!("❌ Received Block #{} but Hash mismatch! (Hacker attempt?)", new_block.index);
                            }
                        }
                    }
                }
            }
        }
    });

    // ==========================================
    // THREAD 2: THE MINING FACTORY (Broadcasts Blocks)
    // ==========================================
    let c_clone = Arc::clone(&chain);
    let m_clone = Arc::clone(&mempool);
    let r_clone = Arc::clone(&running);
    let p_clone = peers.clone();

    let miner_handle = thread::spawn(move || {
        while r_clone.load(Ordering::Relaxed) {
            let start = Instant::now();
            let mut mempool_lock = m_clone.lock().unwrap();
            let txs = mempool_lock.clone();
            let merkle = calculate_merkle_root(&txs);
            let tx_count = txs.len();
            mempool_lock.clear(); drop(mempool_lock);

            let chain_lock = c_clone.lock().unwrap();
            let last_block = chain_lock.last().unwrap();
            let new_index = last_block.index + 1;
            let last_hash = last_block.hash.clone();
            drop(chain_lock);

            let mut new_block = Block {
                index: new_index, timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
                data: if tx_count > 0 { format!("TXs: {} | Reward: {}", tx_count, INITIAL_REWARD) } else { format!("Empty Block | Reward: {}", INITIAL_REWARD) },
                merkle_root: merkle, previous_hash: last_hash, hash: String::new(), nonce: 0,
            };

            new_block.mine_block(MINING_DIFFICULTY);
            let time_taken = start.elapsed();

            let mut chain_lock = c_clone.lock().unwrap();
            chain_lock.push(new_block.clone());
            drop(chain_lock);

            println!("⛏️ Block #{} mined in {:?}! Hash: {}... | TXs: {}", new_block.index, time_taken, &new_block.hash[..15], tx_count);
            
            // 📡 BROADCAST TO PEERS
            broadcast_block(&new_block, &p_clone);
            
            thread::sleep(std::time::Duration::from_millis(100));
        }
    });

    // ==========================================
    // THREAD 3: CLI MANAGER
    // ==========================================
    let stdin = io::stdin();
    println!("\n--- QubitCoin P2P Node Active ---");
    println!("Type 'send <amount>' to send to Alice");
    println!("Type 'chain' to view chain length");
    println!("Type 'exit' to stop the node\n");

    for line in stdin.lock().lines() {
        let input = line.unwrap().trim().to_string();
        if input.is_empty() { continue; }

        if input == "exit" {
            println!("🛑 Shutting down...");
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
                } else { println!("❌ Invalid amount."); }
            }
        } else { println!("❓ Unknown command."); }
    }
    let _ = miner_handle.join();
    println!("👋 QubitCoin Node stopped. Jai Hind!");
}

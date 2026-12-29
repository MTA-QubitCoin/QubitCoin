use ed25519_dalek::{SigningKey, VerifyingKey, Signer};
use sha3::{Sha3_512, Digest};
use aes_gcm::{Aes256Gcm, Key, Nonce, KeyInit};
use aes_gcm::aead::Aead;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH, Instant};

// ==========================================
// 1. QUBITCOIN TOKENOMICS & GENESIS
// ==========================================
const MAX_SUPPLY: f64 = 10_000_000.0;
const INITIAL_REWARD: f64 = 5.0;
const HALVING_INTERVAL: u64 = 210_000;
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
        
        // Public key = x25519(secret, basepoint)
        let x25519_public = x25519_dalek::x25519(x25519_bytes, x25519_dalek::X25519_BASEPOINT_BYTES);

        let signing_key = SigningKey::from_bytes(&secret_bytes);
        let verifying_key = signing_key.verifying_key();

        Wallet {
            name: name.to_string(),
            signing_key,
            verifying_key,
            x25519_secret: x25519_bytes,
            x25519_public,
        }
    }

    fn get_address(&self) -> String { hex::encode(self.verifying_key.as_bytes()) }

    // 🕵️ QUBITSHIELD: Encrypt Amount using ECDH + AES-256-GCM
    fn encrypt_amount(&self, receiver_x25519_pub: &[u8; 32], amount: f64) -> (Vec<u8>, [u8; 32]) {
        // 1. Random ephemeral secret bytes generate karo
        let mut ephemeral_secret = [0u8; 32];
        rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut ephemeral_secret);

        // 2. Ephemeral Public Key calculate karo
        let ephemeral_public = x25519_dalek::x25519(ephemeral_secret, x25519_dalek::X25519_BASEPOINT_BYTES);

        // 3. Shared Secret (ECDH) calculate karo
        let shared_secret = x25519_dalek::x25519(ephemeral_secret, *receiver_x25519_pub);

        // 4. AES-256-GCM Encryption
        let key = Key::<Aes256Gcm>::from(shared_secret);
        let cipher = Aes256Gcm::new(&key);
        let nonce = Nonce::from([0u8; 12]);

        let amount_str = amount.to_string();
        let ciphertext = cipher.encrypt(&nonce, amount_str.as_bytes()).expect("Encryption failed!");

        (ciphertext, ephemeral_public)
    }

    // 🕵️ QUBITSHIELD: Decrypt Amount
    fn decrypt_amount(&self, ciphertext: &[u8], ephemeral_pub: &[u8; 32]) -> String {
        // Shared Secret calculate karo (Mera secret + Unka ephemeral public)
        let shared_secret = x25519_dalek::x25519(self.x25519_secret, *ephemeral_pub);

        let key = Key::<Aes256Gcm>::from(shared_secret);
        let cipher = Aes256Gcm::new(&key);
        let nonce = Nonce::from([0u8; 12]);

        match cipher.decrypt(&nonce, ciphertext) {
            Ok(plaintext) => String::from_utf8(plaintext).unwrap_or_else(|_| "Decryption Failed".to_string()),
            Err(_) => "Invalid Key / Decryption Failed".to_string(),
        }
    }
}

// ==========================================
// 3. TRANSACTION (With Encrypted Payload)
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

        Transaction {
            sender_address: sender.get_address(),
            receiver_address: receiver.get_address(),
            encrypted_amount,
            ephemeral_pub_key,
            signature,
        }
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

// ==========================================
// 4. BLOCK & MINING
// ==========================================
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
// 5. MAIN CLI (WITH REAL DECRYPTION PROOF)
// ==========================================
fn main() {
    println!("🚀 QubitCoin Core v10.0 (QubitShield Active)");
    println!("Architect: MTA | 10M Cap | ECDH + AES-256 Privacy\n");

    let mta_wallet = Wallet::new("MTA");
    let receiver_wallet = Wallet::new("Alice");

    println!("👛 MTA Wallet: {}...", &mta_wallet.get_address()[..20]);
    println!("👛 Alice Wallet: {}...", &receiver_wallet.get_address()[..20]);
    println!("🕵️ QubitShield: ENABLED (Amounts will be encrypted)\n");

    let mut genesis = Block {
        index: 0, timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
        data: GENESIS_MSG.to_string(), merkle_root: "0".to_string(),
        previous_hash: "0".to_string(), hash: "0".to_string(), nonce: 0,
    };
    genesis.hash = genesis.calculate_hash();

    let mut chain = vec![genesis];
    let mut pending_txs: Vec<Transaction> = Vec::new();
    let mut last_tx: Option<Transaction> = None; // Last transaction ko yaad rakhne ke liye

    loop {
        println!("\n--- QubitCoin Privacy Dashboard ---");
        println!("1. 💸 Send Encrypted QBC (QubitShield)");
        println!("2. ⛏️ Mine Block");
        println!("3. 🔍 PROVE Decryption (Asli Jaadu)");
        println!("0. 🚪 Exit");

        print!("Enter choice: "); io::stdout().flush().unwrap();
        let mut choice = String::new(); io::stdin().read_line(&mut choice).unwrap();
        let choice = choice.trim();

        match choice {
            "1" => {
                print!("Amount to send to Alice: "); io::stdout().flush().unwrap();
                let mut amt = String::new(); io::stdin().read_line(&mut amt).unwrap();
                let amount: f64 = amt.trim().parse().unwrap_or(0.0);
                if amount > 0.0 {
                    let tx = Transaction::new(&mta_wallet, &receiver_wallet, amount);
                    println!("\n🔐 Amount Encrypted via ECDH + AES-256!");
                    let end = if tx.encrypted_amount.len() > 10 { 10 } else { tx.encrypted_amount.len() };
                    println!("📦 Encrypted Payload on Blockchain: {:?}...", &tx.encrypted_amount[..end]);
                    println!("🔑 Ephemeral Public Key attached for Alice.\n");
                    
                    last_tx = Some(tx.clone()); // Transaction ko yaad rakho
                    pending_txs.push(tx);
                }
            },
            "2" => {
                if pending_txs.is_empty() { println!("⚠️ No pending TXs."); continue; }
                let merkle = calculate_merkle_root(&pending_txs);
                let last_hash = chain.last().unwrap().hash.clone();
                let mut new_block = Block {
                    index: chain.len() as u64, timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
                    data: format!("QubitShield TXs: {}", pending_txs.len()),
                    merkle_root: merkle, previous_hash: last_hash, hash: String::new(), nonce: 0,
                };
                new_block.mine_block(3);
                chain.push(new_block);
                pending_txs.clear();
                println!("🎉 Private Block Added to Chain!\n");
            },
            "3" => {
                // ASLI DECRYPTION PROOF
                if let Some(tx) = &last_tx {
                    println!("\n🕵️ === DECRYPTION PROOF STARTED ===");
                    println!("🔒 Encrypted Payload (Gibberish): {:?}", tx.encrypted_amount);
                    println!("🔑 Alice uses her Private Key + Ephemeral Pub Key...");
                    
                    // Yeh line asli mathematical decryption kar rahi hai!
                    let decrypted_amount = receiver_wallet.decrypt_amount(&tx.encrypted_amount, &tx.ephemeral_pub_key);
                    
                    println!("✨ Decryption Successful!");
                    println!("💰 Decrypted Amount: {} QBC", decrypted_amount);
                    println!("=== DECRYPTION PROOF ENDED ===\n");
                } else {
                    println!("⚠️ No transaction found. Pehle Option 1 se transaction bhejiye.\n");
                }
            },
            "0" => { println!("👋 Shutting down QubitCoin Core. Jai Hind!"); break; },
            _ => println!("❌ Invalid choice."),
        }
    }
}

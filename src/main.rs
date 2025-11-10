use sha2::{Sha256, Digest};
use serde::{Serialize, Deserialize};
use chrono::Utc;
use std::fs;

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Block {
    index: u64,
    timestamp: String,
    data: String,
    previous_hash: String,
    nonce: u64,
    hash: String,
}

impl Block {
    fn new(index: u64, data: String, previous_hash: String, difficulty: usize) -> Self {
        let timestamp = Utc::now().to_rfc3339();
        let mut nonce = 0;
        let mut hash = String::new();

        // Mining loop: find a hash with `difficulty` number of leading zeros
        loop {
            let mut hasher = Sha256::new();
            hasher.update(format!(
                "{}{}{}{}{}",
                index, timestamp, data, previous_hash, nonce
            ));
            let result = format!("{:x}", hasher.finalize());

            if result.starts_with(&"0".repeat(difficulty)) {
                hash = result;
                break;
            }
            nonce += 1;
        }

        println!("⛏️ Block {} mined with nonce = {} | hash = {}", index, nonce, hash);

        Block {
            index,
            timestamp,
            data,
            previous_hash,
            nonce,
            hash,
        }
    }
}

struct Blockchain {
    chain: Vec<Block>,
    difficulty: usize,
}

impl Blockchain {
    fn new() -> Self {
        let difficulty = 4; // number of zeros required for a valid hash
        let genesis_block = Block::new(0, "Genesis Block".to_string(), "0".to_string(), difficulty);
        Blockchain {
            chain: vec![genesis_block],
            difficulty,
        }
    }

    fn add_block(&mut self, data: String) {
        let previous_block = self.chain.last().unwrap();
        let new_block = Block::new(
            previous_block.index + 1,
            data,
            previous_block.hash.clone(),
            self.difficulty,
        );
        self.chain.push(new_block);
    }

    fn print_chain(&self) {
        for block in &self.chain {
            println!("{:#?}", block);
        }
    }

    fn save_to_file(&self, filename: &str) {
        let json = serde_json::to_string_pretty(&self.chain)
            .expect("Failed to serialize blockchain");
        fs::write(filename, json).expect("Unable to write blockchain file");
        println!("💾 Blockchain saved to {filename}");
    }

    fn load_from_file(filename: &str) -> Self {
        let contents = fs::read_to_string(filename);
        let difficulty = 4;
        match contents {
            Ok(json) => {
                let chain: Vec<Block> =
                    serde_json::from_str(&json).expect("Failed to parse JSON file");
                println!("📂 Loaded blockchain from {filename}");
                Blockchain { chain, difficulty }
            }
            Err(_) => {
                println!("⚠️ No existing blockchain found. Creating a new one.");
                Blockchain::new()
            }
        }
    }

    fn verify_chain(&self) -> bool {
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            // Recalculate hash of the current block
            let mut hasher = Sha256::new();
            hasher.update(format!(
                "{}{}{}{}{}",
                current.index, current.timestamp, current.data, current.previous_hash, current.nonce
            ));
            let calculated_hash = format!("{:x}", hasher.finalize());

            if current.hash != calculated_hash {
                println!("❌ Block {} has invalid hash!", current.index);
                return false;
            }

            if current.previous_hash != previous.hash {
                println!("❌ Block {} is not linked correctly!", current.index);
                return false;
            }
        }

        println!("✅ Blockchain integrity verified. All blocks are valid!");
        true
    }
}

fn main() {
    let filename = "blockchain.json";

    // Load existing chain or start new one
    let mut blockchain = Blockchain::load_from_file(filename);

    // Add new blocks
    blockchain.add_block("Melis validated the blockchain.".to_string());
    blockchain.add_block("Security check complete.".to_string());

    println!("\n🔗 Final Blockchain:");
    blockchain.print_chain();

    // Save blockchain to disk
    blockchain.save_to_file(filename);

    // Verify blockchain integrity
    println!("\n🔍 Verifying blockchain integrity...");
    let valid = blockchain.verify_chain();

    if valid {
        println!("✨ The blockchain is secure and consistent.");
    } else {
        println!("🚨 The blockchain has been tampered with!");
    }
}


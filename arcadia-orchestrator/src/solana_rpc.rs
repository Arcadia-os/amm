// src/solana_rpc.rs

use borsh::{BorshDeserialize, BorshSerialize};
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use tracing::{info, warn, error};

/// This must match the exact struct definition from your Anchor AMM contract
#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct ComputeJob {
    pub buyer: Pubkey,
    pub job_id: u64,
    pub escrowed_amount: u64,
    pub is_completed: bool,
}

pub struct ArcadiaChainClient {
    rpc: RpcClient,
    program_id: Pubkey,
}

impl ArcadiaChainClient {
    /// Initializes the connection to the Solana Devnet
    pub fn new(program_id_str: &str) -> Self {
        let rpc_url = "https://api.devnet.solana.com".to_string();
        let rpc = RpcClient::new(rpc_url);
        let program_id = Pubkey::from_str(program_id_str).expect("Invalid Program ID");

        info!("Solana RPC Client Initialized. Connected to Devnet.");
        
        Self { rpc, program_id }
    }

    /// Verifies that the buyer has actually locked the funds in the AMM
    pub fn verify_job_escrow(&self, job_account_pubkey: &str, required_amount: u64) -> bool {
        let pubkey = match Pubkey::from_str(job_account_pubkey) {
            Ok(pk) => pk,
            Err(_) => {
                error!("Invalid Job Account Pubkey format.");
                return false;
            }
        };

        info!("Querying Solana Devnet for Job Account: {}", pubkey);

        // Fetch the raw binary account data from the blockchain
        let account_data = match self.rpc.get_account_data(&pubkey) {
            Ok(data) => data,
            Err(e) => {
                warn!("Failed to find Job Account on-chain. Did the buyer submit the transaction? Error: {}", e);
                return false;
            }
        };

        // Anchor accounts have an 8-byte discriminator at the start. 
        // We slice off the first 8 bytes before deserializing our struct.
        let struct_data = &account_data[8..];
        
        let job_state: ComputeJob = match ComputeJob::try_from_slice(struct_data) {
            Ok(state) => state,
            Err(e) => {
                error!("Failed to deserialize on-chain data: {}", e);
                return false;
            }
        };

        // The Ultimate Check: Is the money there, and is the job still open?
        if job_state.is_completed {
            warn!("Job is already marked as completed on-chain.");
            return false;
        }

        if job_state.escrowed_amount < required_amount {
            warn!("Insufficient funds escrowed. Found {}, Required {}", job_state.escrowed_amount, required_amount);
            return false;
        }

        info!("✅ On-Chain Verification Passed. Funds are safely escrowed.");
        true
    }
}
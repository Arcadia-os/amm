use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
};
use std::str::FromStr;
use tracing::{info, error};

pub struct SettlementEngine {
    rpc_client: RpcClient,
    orchestrator_keypair: Keypair,
    program_id: Pubkey,
}

impl SettlementEngine {
    pub fn new(rpc_url: &str, secret_key_bytes: &[u8], contract_address: &str) -> Self {
        Self {
            rpc_client: RpcClient::new(rpc_url.to_string()),
            orchestrator_keypair: Keypair::from_bytes(secret_key_bytes).expect("Invalid keypair"),
            program_id: Pubkey::from_str(contract_address).expect("Invalid program ID"),
        }
    }

    /// Triggers the Anchor contract to release USDC to the worker
    pub fn release_escrow(&self, job_id: &str, worker_wallet: &str, gmv_amount_usdc: u64) -> Result<String, Box<dyn std::error::Error>> {
        info!("Initiating settlement for Job: {}. Paying: {}", job_id, worker_wallet);

        let worker_pubkey = Pubkey::from_str(worker_wallet)?;
        
        // Construct the instruction data (simulating Anchor serialization)
        // 1 byte discriminator + job_id + payout amount
        let mut instruction_data = vec![0x01]; // 0x01 = ReleaseEscrow instruction
        instruction_data.extend_from_slice(job_id.as_bytes());
        instruction_data.extend_from_slice(&gmv_amount_usdc.to_le_bytes());

        let instruction = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new(self.orchestrator_keypair.pubkey(), true), // Orchestrator signs
                AccountMeta::new(worker_pubkey, false),                     // Worker receives
            ],
            data: instruction_data,
        };

        let recent_blockhash = self.rpc_client.get_latest_blockhash()?;
        
        let transaction = Transaction::new_signed_with_payer(
            &[instruction],
            Some(&self.orchestrator_keypair.pubkey()),
            &[&self.orchestrator_keypair],
            recent_blockhash,
        );

        match self.rpc_client.send_and_confirm_transaction(&transaction) {
            Ok(signature) => {
                info!("✅ Settlement Complete. Signature: {}", signature);
                Ok(signature.to_string())
            }
            Err(e) => {
                error!("❌ Settlement Transaction Failed: {}", e);
                Err(Box::new(e))
            }
        }
    }
}
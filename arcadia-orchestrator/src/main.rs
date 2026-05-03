// src/main.rs
mod solana_rpc;

use solana_rpc::ArcadiaChainClient;
use tracing::{info, error, Level};
use uuid::Uuid;

// ... (keep your ComputePayload and TaskChunk structs from earlier) ...

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();
    
    // 1. Initialize the Solana Client with your deployed AMM Program ID
    let chain_client = ArcadiaChainClient::new("Arca111111111111111111111111111111111111111");

    // Simulate an incoming payload request
    let incoming_job_pubkey = "YourJobAccountPubkeyFromBuyerTransaction123";
    let required_cost = 50_000_000; // 50 USDC (assuming 6 decimals)

    // 2. The Gatekeeper: Check the Blockchain BEFORE slicing
    info!("Verifying payment for incoming workload...");
    
    if !chain_client.verify_job_escrow(incoming_job_pubkey, required_cost) {
        error!("🚨 SECURITY HALT: Blockchain verification failed. Dropping payload.");
        return; // Kill the process, don't do free work.
    }

    // 3. If we get here, the money is locked. Safe to slice and compute.
    info!("Payment verified. Initializing Master-Worker Payload Splitter...");
    
    // ... (Call your slice_payload() and dispatch_loop() logic here) ...
}
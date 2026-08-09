pub mod quantum_adapter;
pub mod task_splitter;
pub mod stacker_engine;
pub mod latency_engine;
pub mod fault_tolerance;
pub mod evm_adapter;
pub mod ingress;

use std::sync::Arc;
use task_splitter::TaskSplitter;
use ingress::start_server;

#[tokio::main]
async fn main() {
    // Initialize tracing/logging (if you have tracing-subscriber set up)
    println!("Booting Arcadia Orchestrator...");

    // Initialize the core router
    let splitter = TaskSplitter::new("YOUR_IBM_KEY", "YOUR_IBM_CRN", "YOUR_IONQ_KEY");
    
    // Wrap it in an Arc so it can be safely shared across Axum's worker threads
    let shared_splitter = Arc::new(splitter);

    // Boot the API Gateway on port 8080 (This blocks the main thread and keeps the daemon alive)
    start_server(shared_splitter, 8080).await;
}
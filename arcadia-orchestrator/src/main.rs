// 1. Declare your modules at the very top (Global Scope)
pub mod stacker_engine;
pub mod latency_engine;
pub mod fault_tolerance;
use fault_tolerance::{HeartbeatMonitor, JobChunk, ChunkState};
// 2. Bring them into scope
use stacker_engine::ArcadiaStacker;
use latency_engine::LatencyEngine;

// 3. All execution logic MUST live inside a function
fn main() {
    println!("Booting Arcadia Orchestrator...");

    // Initialize your engines
    let mut _stacker = ArcadiaStacker::new();
    let mut network_monitor = LatencyEngine::new();
    
    let bob_id = "node_bob_992";

    // --- LATENCY ENGINE TEST ---
    
    // 1. You send the chunk to Bob
    network_monitor.mark_dispatch(bob_id);
    
    // [Simulating the time it takes for Bob to reply]
    std::thread::sleep(std::time::Duration::from_millis(45));

    // 2. Bob sends an ACK back
    if let Ok(rtt) = network_monitor.mark_ack(bob_id) {
        // 3. Get his official score for the Solana AMM
        let final_network_score = network_monitor.get_network_score(bob_id);
        println!("Bob's verified network score is: {}/13", final_network_score);
    }
}
use tonic::{transport::Server, Request, Response, Status};
use tracing::{info, warn, Level};


pub mod kvm_sandbox;
pub mod zk_prover;
// This imports the Rust structs that `build.rs` generated from our .proto file
pub mod arcadia {
    tonic::include_proto!("arcadia");
}

use arcadia::worker_node_server::{WorkerNode, WorkerNodeServer};
use arcadia::{ChunkRequest, ChunkResponse};

// Define our Worker Server struct
#[derive(Debug, Default)]
pub struct ArcadiaWorker {}

// Implement the gRPC trait for our server
#[tonic::async_trait]
impl WorkerNode for ArcadiaWorker {
    async fn receive_chunk(
        &self,
        request: Request<ChunkRequest>,
    ) -> Result<Response<ChunkResponse>, Status> {
        let incoming_data = request.into_inner();

        info!(
            "📥 Received Workload! Job ID: {} | Chunk ID: {}",
            incoming_data.parent_job_id, incoming_data.chunk_id
        );
        info!("Data Payload Size: {} bytes", incoming_data.payload_data.len());
        info!("Workload Type: {}", incoming_data.workload_type);

        // --- FUTURE KVM INJECTION POINT ---
        // Here is where the Worker Daemon calls the Linux KVM API,
        // spins up the secure microVM, passes the `payload_data` inside,
        // and routes the Nvidia GPU to process it.
        // ----------------------------------

        // For now, we simulate accepting the job
        let reply = arcadia::ChunkResponse {
            accepted: true,
            message: "Chunk securely received and queued for KVM execution.".to_string(),
        };

        Ok(Response::new(reply))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    // Bind to all network interfaces on port 50051
    let addr = "0.0.0.0:50051".parse()?;
    let worker = ArcadiaWorker::default();

    info!("🛡️ Arcadia OS Worker Node Listener Online.");
    info!("Listening for Master Orchestrator on {}", addr);

    // Start the highly-concurrent gRPC server
    Server::builder()
        .add_service(WorkerNodeServer::new(worker))
        .serve(addr)
        .await?;

    Ok(())
}
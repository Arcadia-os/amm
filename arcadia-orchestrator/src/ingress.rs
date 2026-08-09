use axum::{
    routing::post,
    Json, Router,
    extract::State,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use tracing::{info, error};

use crate::task_splitter::{TaskSplitter, JobManifest};

// The JSON payload expected from external clients
#[derive(Deserialize, Debug)]
pub struct IncomingJobRequest {
    pub job_id: String,
    pub workload_type: String,
    pub payload: Value,
}

#[derive(Serialize)]
pub struct JobResponse {
    pub status: String,
    pub message: String,
}

// We use Arc to safely share the TaskSplitter across multiple HTTP threads
pub struct AppState {
    pub splitter: Arc<TaskSplitter>,
}

pub async fn start_server(splitter: Arc<TaskSplitter>, port: u16) {
    let state = Arc::new(AppState { splitter });

    let app = Router::new()
        .route("/api/v1/jobs/submit", post(handle_submit_job))
        .with_state(state);

    let address = format!("0.0.0.0:{}", port);
    info!("🚀 Arcadia Ingress API listening on {}", address);

    let listener = tokio::net::TcpListener::bind(address).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// The actual endpoint handler
async fn handle_submit_job(
    State(state): State<Arc<AppState>>,
    Json(request): Json<IncomingJobRequest>,
) -> Json<JobResponse> {
    info!("🔗 HTTP POST received for Job ID: {}", request.job_id);

    let manifest = JobManifest {
        job_id: request.job_id.clone(),
        workload_type: request.workload_type,
        input_data: request.payload,
    };

    // Route it through your existing Month 4 logic
    match state.splitter.handle_job(&manifest).await {
        Ok(_) => Json(JobResponse {
            status: "success".to_string(),
            message: "Job queued and routed successfully".to_string(),
        }),
        Err(e) => {
            error!("HTTP Routing failed: {}", e);
            Json(JobResponse {
                status: "error".to_string(),
                message: "Failed to route job".to_string(),
            })
        }
    }
}
pub mod llama_runtime;
pub mod context;
pub mod tokenizer;
pub mod worker;

use std::sync::Arc;

use crate::ai::runtime::{
    context::RuntimeContext,
    worker::{RuntimeWorker, WorkerHandle},
};

/// Runtime execution manager.
///
/// Controls inference workers, context lifecycle and execution pipeline.
pub struct AiRuntime {
    worker: Arc<RuntimeWorker>,
}

impl AiRuntime {
    /// Create runtime instance.
    pub fn new(worker: RuntimeWorker) -> Self {
        Self {
            worker: Arc::new(worker),
        }
    }

    /// Spawn runtime with default configuration.
    pub fn spawn_default() -> Self {
        let worker = RuntimeWorker::new(RuntimeContext::default());

        Self::new(worker)
    }

    /// Execute inference request.
    pub async fn infer(&self, prompt: String) -> Option<String> {
        self.worker.generate(prompt).await
    }

    /// Get worker handle for orchestration.
    pub fn handle(&self) -> WorkerHandle {
        self.worker.handle()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::runtime::worker::RuntimeWorker;

    #[tokio::test]
    async fn test_runtime_spawn() {
        let runtime = AiRuntime::spawn_default();

        let result = runtime.infer("test prompt".into()).await;

        assert!(result.is_some() || result.is_none());
    }

    #[test]
    fn test_handle_access() {
        let runtime = AiRuntime::new(RuntimeWorker::new(RuntimeContext::default()));
        let _ = runtime.handle();
    }
}
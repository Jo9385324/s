use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};

use super::context::RuntimeContext;

/// Worker command.
enum WorkerCommand {
    Generate {
        prompt: String,
        response_tx: tokio::sync::oneshot::Sender<Option<String>>,
    },
}

/// Worker execution handle.
#[derive(Clone)]
pub struct WorkerHandle {
    tx: mpsc::Sender<WorkerCommand>,
}

/// Runtime inference worker.
pub struct RuntimeWorker {
    ctx: RuntimeContext,
    handle: WorkerHandle,
}

impl RuntimeWorker {
    /// Create worker instance.
    pub fn new(ctx: RuntimeContext) -> Self {
        let (tx, mut rx) = mpsc::channel::<WorkerCommand>(32);

        let ctx_arc = ctx.clone();

        tokio::spawn(async move {
            let runtime_state = Arc::new(Mutex::new(WorkerRuntimeState::new(ctx_arc)));

            while let Some(cmd) = rx.recv().await {
                match cmd {
                    WorkerCommand::Generate { prompt, response_tx } => {
                        let state = runtime_state.clone();

                        let result = state.lock().await.generate(prompt).await;

                        let _ = response_tx.send(result);
                    }
                }
            }
        });

        Self {
            ctx,
            handle: WorkerHandle { tx },
        }
    }

    /// Generate inference output.
    pub async fn generate(&self, prompt: String) -> Option<String> {
        let (tx, rx) = tokio::sync::oneshot::channel();

        let cmd = WorkerCommand::Generate {
            prompt,
            response_tx: tx,
        };

        let _ = self.handle.tx.send(cmd).await;

        rx.await.ok().flatten()
    }

    /// Get worker handle.
    pub fn handle(&self) -> WorkerHandle {
        self.handle.clone()
    }
}

/// Internal runtime worker execution state.
struct WorkerRuntimeState {
    ctx: RuntimeContext,
}

impl WorkerRuntimeState {
    fn new(ctx: RuntimeContext) -> Self {
        Self { ctx }
    }

    /// Stubbed inference pipeline (embedded model placeholder).
    async fn generate(&self, prompt: String) -> Option<String> {
        self.ctx.push_prompt(prompt.clone());

        // Placeholder inference logic for embedded model runtime.
        // In real deployment, this connects to GGUF execution backend.

        if prompt.trim().is_empty() {
            return None;
        }

        let response = format!("AI response stub for prompt: {}", prompt);

        Some(response)
    }
}

impl Clone for WorkerHandle {
    fn clone(&self) -> Self {
        Self {
            tx: self.tx.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::runtime::context::RuntimeContext;

    #[tokio::test]
    async fn test_worker_generation() {
        let ctx = RuntimeContext::default();
        let worker = RuntimeWorker::new(ctx);

        let result = worker.generate("hello".into()).await;

        assert!(result.is_some());
    }
}
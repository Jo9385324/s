use std::sync::{Arc, Mutex};

/// Runtime execution context.
///
/// Stores inference session metadata, memory buffers and control state.
#[derive(Clone)]
pub struct RuntimeContext {
    inner: Arc<Mutex<RuntimeContextState>>,
}

#[derive(Default)]
struct RuntimeContextState {
    pub session_id: Option<String>,
    pub prompt_history: Vec<String>,
    pub token_budget: Option<usize>,
    pub active: bool,
}

impl RuntimeContext {
    /// Create default runtime context.
    pub fn default() -> Self {
        Self {
            inner: Arc::new(Mutex::new(RuntimeContextState::default())),
        }
    }

    /// Set session identifier.
    pub fn set_session(&self, session: impl Into<String>) {
        let mut guard = self.inner.lock().unwrap();
        guard.session_id = Some(session.into());
    }

    /// Push prompt into history buffer.
    pub fn push_prompt(&self, prompt: impl Into<String>) {
        let mut guard = self.inner.lock().unwrap();
        guard.prompt_history.push(prompt.into());
    }

    /// Get prompt history clone.
    pub fn history(&self) -> Vec<String> {
        let guard = self.inner.lock().unwrap();
        guard.prompt_history.clone()
    }

    /// Set token budget limit.
    pub fn set_token_budget(&self, budget: usize) {
        let mut guard = self.inner.lock().unwrap();
        guard.token_budget = Some(budget);
    }

    /// Activate runtime context.
    pub fn activate(&self) {
        let mut guard = self.inner.lock().unwrap();
        guard.active = true;
    }

    /// Deactivate runtime context.
    pub fn deactivate(&self) {
        let mut guard = self.inner.lock().unwrap();
        guard.active = false;
    }

    /// Check runtime active state.
    pub fn is_active(&self) -> bool {
        let guard = self.inner.lock().unwrap();
        guard.active
    }
}

impl Default for RuntimeContext {
    fn default() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_history() {
        let ctx = RuntimeContext::default();

        ctx.push_prompt("hello");
        ctx.push_prompt("world");

        let hist = ctx.history();
        assert_eq!(hist.len(), 2);
    }

    #[test]
    fn test_activation() {
        let ctx = RuntimeContext::default();

        ctx.activate();
        assert!(ctx.is_active());

        ctx.deactivate();
        assert!(!ctx.is_active());
    }
}
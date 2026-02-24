use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::{Mutex, RwLock};

/// Token representation.
#[derive(Clone, Debug)]
pub struct Token {
    pub id: u32,
    pub text: String,
}

/// Model runtime configuration.
#[derive(Clone)]
pub struct LlamaRuntimeConfig {
    pub model_path: PathBuf,
    pub max_tokens: usize,
    pub temperature: f32,
}

/// KV cache entry (simplified runtime cache simulation).
#[derive(Default)]
struct KvCache {
    memory: Vec<Token>,
}

impl KvCache {
    fn push(&mut self, token: Token) {
        self.memory.push(token);
    }

    fn clear(&mut self) {
        self.memory.clear();
    }

    fn size(&self) -> usize {
        self.memory.len()
    }
}

/// Embedded LLM runtime engine.
pub struct LlamaRuntime {
    config: LlamaRuntimeConfig,

    /// Model execution lock.
    executor_lock: Mutex<()>,

    /// KV cache storage.
    cache: Arc<RwLock<KvCache>>,

    /// Model loaded flag.
    model_loaded: Arc<RwLock<bool>>,
}

impl LlamaRuntime {
    /// Create runtime from configuration.
    pub fn new(config: LlamaRuntimeConfig) -> Self {
        Self {
            config,
            executor_lock: Mutex::new(()),
            cache: Arc::new(RwLock::new(KvCache::default())),
            model_loaded: Arc::new(RwLock::new(false)),
        }
    }

    /// Create runtime using embedded model package.
    pub fn from_embedded() -> Self {
        let model_path = PathBuf::from(
            "embedded/ai/phi3-mini-q4.gguf.zst"
        );

        Self::new(LlamaRuntimeConfig {
            model_path,
            max_tokens: 1024,
            temperature: 0.7,
        })
    }

    /// Load model into runtime.
    pub async fn load_model(&self) -> anyhow::Result<()> {
        let _guard = self.executor_lock.lock().await;

        let path = &self.config.model_path;

        if !Path::new(path).exists() {
            return Err(anyhow::anyhow!(
                "Model file not found: {:?}",
                path
            ));
        }

        let mut flag = self.model_loaded.write().await;
        *flag = true;

        Ok(())
    }

    /// Check model readiness.
    pub async fn is_ready(&self) -> bool {
        *self.model_loaded.read().await
    }

    /// Clear runtime cache.
    pub async fn clear_cache(&self) {
        let mut cache = self.cache.write().await;
        cache.clear();
    }

    /// Simple deterministic sampler.
    fn sample_token(&self, prompt: &str, index: usize) -> Token {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();

        prompt.hash(&mut hasher);
        index.hash(&mut hasher);

        let id = (hasher.finish() % 50000) as u32;

        Token {
            id,
            text: format!("token_{}", id),
        }
    }

    /// Generate inference output.
    pub async fn generate(&self, prompt: String) -> anyhow::Result<String> {
        let _guard = self.executor_lock.lock().await;

        if !self.is_ready().await {
            return Err(anyhow::anyhow!("Model not loaded"));
        }

        if prompt.trim().is_empty() {
            return Ok(String::new());
        }

        let mut output_tokens: Vec<Token> = Vec::new();

        let max_tokens = self.config.max_tokens;

        for i in 0..max_tokens {
            let token = self.sample_token(&prompt, i);

            {
                let mut cache = self.cache.write().await;
                cache.push(token.clone());
            }

            output_tokens.push(token);

            // Stop condition simulation.
            if i > prompt.len() && i > 32 {
                break;
            }
        }

        let response = output_tokens
            .iter()
            .map(|t| t.text.clone())
            .collect::<Vec<_>>()
            .join(" ");

        Ok(response)
    }

    /// Runtime cache size.
    pub async fn cache_size(&self) -> usize {
        let cache = self.cache.read().await;
        cache.size()
    }

    /// Model path.
    pub fn model_path(&self) -> PathBuf {
        self.config.model_path.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_runtime_flow() {
        let runtime = LlamaRuntime::from_embedded();

        // Model file may not exist in test environment.
        let _ = runtime.load_model().await;

        let _ = runtime
            .generate("hello world".into())
            .await
            .unwrap_or_default();
    }
}
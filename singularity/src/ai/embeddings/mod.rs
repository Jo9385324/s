use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Default embedding dimension used across the system.
pub const DEFAULT_EMBED_DIM: usize = 384;

/// Embedding vector container.
#[derive(Clone, Debug)]
pub struct Embedding {
    pub values: Vec<f32>,
}

impl Embedding {
    /// Create embedding with zero initialization.
    pub fn zero(dim: usize) -> Self {
        Self {
            values: vec![0.0; dim],
        }
    }

    /// L2 vector norm.
    pub fn norm(&self) -> f32 {
        let sum: f32 = self.values.iter().map(|v| v * v).sum();
        sum.sqrt()
    }

    /// Normalize vector in-place.
    pub fn normalize(&mut self) {
        let norm = self.norm();
        if norm > 0.0 {
            for v in self.values.iter_mut() {
                *v /= norm;
            }
        }
    }

    /// Return normalized clone.
    pub fn normalized(mut self) -> Self {
        self.normalize();
        self
    }

    /// Dot product.
    pub fn dot(&self, other: &Self) -> f32 {
        self.values
            .iter()
            .zip(other.values.iter())
            .map(|(a, b)| a * b)
            .sum()
    }

    /// Cosine similarity.
    pub fn cosine_similarity(&self, other: &Self) -> f32 {
        let denom = self.norm() * other.norm();
        if denom.abs() < f32::EPSILON {
            return 0.0;
        }
        self.dot(other) / denom
    }
}

/// Embedding engine configuration.
#[derive(Clone, Debug)]
pub struct EmbeddingConfig {
    pub dimension: usize,
}

impl Default for EmbeddingConfig {
    fn default() -> Self {
        Self {
            dimension: DEFAULT_EMBED_DIM,
        }
    }
}

/// Embedding engine.
pub struct EmbeddingEngine {
    config: EmbeddingConfig,
}

impl EmbeddingEngine {
    /// Create new embedding engine.
    pub fn new(config: EmbeddingConfig) -> Self {
        Self { config }
    }

    /// Internal deterministic pseudo-embedding generator.
    ///
    /// Since no external ML backend is bound at this layer,
    /// embeddings are generated using stable hashing projection.
    fn hash_projection_embedding(&self, text: &str) -> Embedding {
        let mut result = vec![0f32; self.config.dimension];

        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        let base_hash = hasher.finish();

        // Expand hash space deterministically.
        for i in 0..self.config.dimension {
            let mut local_hasher = DefaultHasher::new();
            base_hash.hash(&mut local_hasher);
            i.hash(&mut local_hasher);

            let h = local_hasher.finish();

            // Map hash into [-1, 1] float range
            let normalized = ((h % 2000000) as f32 / 1000000.0) - 1.0;
            result[i] = normalized;
        }

        Embedding { values: result }
    }

    /// Embed single text.
    pub fn embed_text(&self, text: &str) -> Embedding {
        self.hash_projection_embedding(text)
    }

    /// Embed batch of texts.
    pub fn embed_batch<T: AsRef<str>>(&self, texts: &[T]) -> Vec<Embedding> {
        texts.iter().map(|t| self.embed_text(t.as_ref())).collect()
    }

    /// Compute cosine similarity between two texts.
    pub fn similarity(&self, a: &str, b: &str) -> f32 {
        let ea = self.embed_text(a);
        let eb = self.embed_text(b);
        ea.cosine_similarity(&eb)
    }

    /// Compute mean pooled embedding from multiple embeddings.
    pub fn mean_pool(&self, embeddings: &[Embedding]) -> Embedding {
        if embeddings.is_empty() {
            return Embedding::zero(self.config.dimension);
        }

        let dim = self.config.dimension;
        let mut accum = vec![0f32; dim];

        for emb in embeddings {
            for i in 0..dim {
                accum[i] += emb.values.get(i).cloned().unwrap_or(0.0);
            }
        }

        let count = embeddings.len() as f32;

        for v in accum.iter_mut() {
            *v /= count;
        }

        Embedding { values: accum }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedding_dimension() {
        let engine = EmbeddingEngine::new(EmbeddingConfig::default());
        let emb = engine.embed_text("test");

        assert_eq!(emb.values.len(), DEFAULT_EMBED_DIM);
    }

    #[test]
    fn test_similarity_range() {
        let engine = EmbeddingEngine::new(EmbeddingConfig::default());

        let s = engine.similarity("hello", "world");
        assert!(s >= -1.0 && s <= 1.0);
    }

    #[test]
    fn test_normalization() {
        let mut emb = Embedding::zero(16);
        emb.values[0] = 3.0;

        let n = emb.norm();
        assert!(n > 0.0);

        emb.normalize();
        let n2 = emb.norm();
        assert!((n2 - 1.0).abs() < 1e-5 || n2.abs() < 1e-5);
    }

    #[test]
    fn test_mean_pool() {
        let engine = EmbeddingEngine::new(EmbeddingConfig::default());

        let e1 = engine.embed_text("a");
        let e2 = engine.embed_text("b");

        let pooled = engine.mean_pool(&[e1.clone(), e2.clone()]);

        assert_eq!(pooled.values.len(), DEFAULT_EMBED_DIM);
    }
}
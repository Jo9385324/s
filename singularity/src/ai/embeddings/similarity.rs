use crate::ai::embeddings::{Embedding, EmbeddingEngine};

/// Similarity scoring utilities.
pub struct SimilarityEngine;

impl SimilarityEngine {
    /// Compute cosine similarity between two embeddings.
    pub fn cosine(a: &Embedding, b: &Embedding) -> f32 {
        let denom = a.norm() * b.norm();

        if denom.abs() < f32::EPSILON {
            return 0.0;
        }

        a.dot(b) / denom
    }

    /// Compute similarity score between texts using embedding engine.
    pub fn text_similarity(engine: &EmbeddingEngine, a: &str, b: &str) -> f32 {
        let ea = engine.embed_text(a);
        let eb = engine.embed_text(b);

        Self::cosine(&ea, &eb)
    }

    /// Rank candidates by similarity to query text.
    pub fn rank_texts<T: AsRef<str>>(
        engine: &EmbeddingEngine,
        query: &str,
        candidates: &[T],
        top_k: usize,
    ) -> Vec<(String, f32)> {
        let query_emb = engine.embed_text(query);

        let mut scores: Vec<(String, f32)> = candidates
            .iter()
            .map(|c| {
                let text = c.as_ref().to_string();
                let score = Self::cosine(&query_emb, &engine.embed_text(&text));
                (text, score)
            })
            .collect();

        scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        scores.into_iter().take(top_k).collect()
    }

    /// Compute mean similarity score across embedding set.
    pub fn mean_similarity(engine: &EmbeddingEngine, query: &str, texts: &[String]) -> f32 {
        if texts.is_empty() {
            return 0.0;
        }

        let query_emb = engine.embed_text(query);

        let mut total = 0f32;

        for t in texts {
            let emb = engine.embed_text(t);
            total += Self::cosine(&query_emb, &emb);
        }

        total / texts.len() as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::embeddings::{EmbeddingConfig, EmbeddingEngine};

    #[test]
    fn test_similarity_basic() {
        let engine = EmbeddingEngine::new(EmbeddingConfig::default());

        let score = SimilarityEngine::text_similarity(
            &engine,
            "hello world",
            "hello rust",
        );

        assert!(score >= -1.0 && score <= 1.0);
    }

    #[test]
    fn test_rank_texts() {
        let engine = EmbeddingEngine::new(EmbeddingConfig::default());

        let candidates = vec!["a".to_string(), "b".to_string(), "c".to_string()];

        let ranked = SimilarityEngine::rank_texts(
            &engine,
            "a",
            &candidates,
            2,
        );

        assert!(ranked.len() <= 2);
    }
}
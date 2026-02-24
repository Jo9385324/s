use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use super::{Embedding, EmbeddingEngine};

/// Unique identifier for stored vectors.
pub type VectorId = u64;

/// Vector entry stored inside memory index.
#[derive(Clone)]
pub struct VectorRecord {
    pub id: VectorId,
    pub embedding: Embedding,
    pub payload: Option<String>,
}

/// In-memory vector store with cosine similarity search.
///
/// Designed for lightweight ANN-style retrieval without external database dependency.
pub struct VectorStore {
    engine: EmbeddingEngine,
    index: Arc<RwLock<HashMap<VectorId, VectorRecord>>>,
}

impl VectorStore {
    /// Create new vector store.
    pub fn new(engine: EmbeddingEngine) -> Self {
        Self {
            engine,
            index: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Generate deterministic vector id from text.
    fn hash_id(text: &str) -> VectorId {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        hasher.finish()
    }

    /// Insert text record into vector store.
    pub fn insert_text(&self, text: &str, payload: Option<String>) -> VectorId {
        let id = Self::hash_id(text);
        let embedding = self.engine.embed_text(text);

        let record = VectorRecord {
            id,
            embedding,
            payload,
        };

        let mut write_guard = self.index.write().unwrap();
        write_guard.insert(id, record);

        id
    }

    /// Bulk insert texts.
    pub fn insert_batch<T: AsRef<str>>(
        &self,
        texts: &[T],
    ) -> Vec<VectorId> {
        let mut ids = Vec::with_capacity(texts.len());

        for t in texts {
            let id = self.insert_text(t.as_ref(), None);
            ids.push(id);
        }

        ids
    }

    /// Remove vector by id.
    pub fn remove(&self, id: VectorId) {
        let mut write_guard = self.index.write().unwrap();
        write_guard.remove(&id);
    }

    /// Update payload metadata.
    pub fn update_payload(&self, id: VectorId, payload: Option<String>) {
        let mut write_guard = self.index.write().unwrap();

        if let Some(record) = write_guard.get_mut(&id) {
            record.payload = payload;
        }
    }

    /// Search top-K similar vectors.
    pub fn search(&self, query: &str, k: usize) -> Vec<VectorRecord> {
        let query_embedding = self.engine.embed_text(query);

        let read_guard = self.index.read().unwrap();

        let mut scores: Vec<(f32, VectorRecord)> = read_guard
            .values()
            .map(|record| {
                let score = query_embedding.cosine_similarity(&record.embedding);
                (score, record.clone())
            })
            .collect();

        // Sort descending similarity.
        scores.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        scores.into_iter()
            .take(k)
            .map(|(_, record)| record)
            .collect()
    }

    /// Get vector by id.
    pub fn get(&self, id: VectorId) -> Option<VectorRecord> {
        let guard = self.index.read().unwrap();
        guard.get(&id).cloned()
    }

    /// Store raw embedding.
    pub fn insert_embedding(
        &self,
        embedding: Embedding,
        payload: Option<String>,
    ) -> VectorId {
        let id = Self::hash_id(&format!("{:?}", embedding.values));

        let record = VectorRecord {
            id,
            embedding,
            payload,
        };

        let mut write_guard = self.index.write().unwrap();
        write_guard.insert(id, record);

        id
    }

    /// Count stored vectors.
    pub fn len(&self) -> usize {
        let guard = self.index.read().unwrap();
        guard.len()
    }

    /// Check if store is empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::embeddings::{EmbeddingConfig, EmbeddingEngine};

    #[test]
    fn test_insert_and_search() {
        let engine = EmbeddingEngine::new(EmbeddingConfig::default());
        let store = VectorStore::new(engine);

        store.insert_text("hello world", None);
        store.insert_text("hello rust", None);

        let results = store.search("hello", 2);
        assert!(!results.is_empty());
    }

    #[test]
    fn test_crud() {
        let engine = EmbeddingEngine::new(EmbeddingConfig::default());
        let store = VectorStore::new(engine);

        let id = store.insert_text("test vector", Some("payload".into()));
        assert!(store.get(id).is_some());

        store.remove(id);
        assert!(store.get(id).is_none());
    }
}
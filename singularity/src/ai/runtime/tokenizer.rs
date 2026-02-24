use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Runtime tokenizer.
///
/// This is a fallback deterministic tokenizer designed for embedded inference.
/// Future implementations may replace it with BPE / SentencePiece backend.
pub struct Tokenizer;

impl Tokenizer {
    /// Split text into pseudo-tokens.
    pub fn tokenize(text: &str) -> Vec<String> {
        text.split_whitespace()
            .map(|s| s.to_string())
            .collect()
    }

    /// Encode text into deterministic token IDs.
    pub fn encode(text: &str) -> Vec<u32> {
        Self::tokenize(text)
            .iter()
            .map(|token| Self::hash_token(token))
            .collect()
    }

    /// Decode tokens back into pseudo-text.
    pub fn decode(tokens: &[u32]) -> String {
        tokens
            .iter()
            .map(|t| format!("token_{}", t))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Deterministic hash token generator.
    fn hash_token(token: &str) -> u32 {
        let mut hasher = DefaultHasher::new();

        token.hash(&mut hasher);

        (hasher.finish() % 50000) as u32
    }

    /// Estimate token count.
    pub fn estimate_token_count(text: &str) -> usize {
        text.split_whitespace().count()
    }

    /// Truncate text by token limit.
    pub fn truncate(text: &str, max_tokens: usize) -> String {
        let tokens: Vec<&str> = text.split_whitespace().collect();

        tokens
            .into_iter()
            .take(max_tokens)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_basic() {
        let tokens = Tokenizer::tokenize("hello world");
        assert_eq!(tokens.len(), 2);
    }

    #[test]
    fn test_encode_decode() {
        let encoded = Tokenizer::encode("hello world");
        let decoded = Tokenizer::decode(&encoded);

        assert!(!decoded.is_empty());
    }
}
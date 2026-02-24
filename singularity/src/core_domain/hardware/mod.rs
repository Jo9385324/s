#![forbid(unsafe_code)]

pub mod profile;
pub mod detector;

pub use profile::*;
pub use detector::*;

use crate::core_domain::{DomainError, DomainResult};

/// Уровень производительности устройства
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardwareTier {
    Low,
    Medium,
    High,
    Ultra,
}

/// Обобщённая оценка системы
#[derive(Debug, Clone)]
pub struct HardwareAssessment {
    pub tier: HardwareTier,
    pub balanced_score: f32, // 0-100
}

impl HardwareAssessment {
    pub fn new(tier: HardwareTier, balanced_score: f32) -> DomainResult<Self> {
        if !(0.0..=100.0).contains(&balanced_score) {
            return Err(DomainError::ValidationError(
                "Hardware score must be between 0 and 100".into(),
            ));
        }

        Ok(Self {
            tier,
            balanced_score,
        })
    }

    /// Игровой минимум
    pub fn is_playable(&self) -> bool {
        self.balanced_score >= 40.0
    }
}
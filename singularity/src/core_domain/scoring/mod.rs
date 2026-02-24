#![forbid(unsafe_code)]

pub mod performance;
pub mod stability;
pub mod fps_predictor;

pub use performance::*;
pub use stability::*;
pub use fps_predictor::*;

use crate::core_domain::{DomainError, DomainResult};

/// Итоговая агрегированная оценка сборки
#[derive(Debug, Clone)]
pub struct BuildScore {
    pub performance_score: f32,   // 0.0 - 100.0
    pub stability_score: f32,     // 0.0 - 100.0
    pub predicted_fps: f32,
    pub overall_score: f32,       // 0.0 - 100.0
}

impl BuildScore {
    pub fn new(
        performance_score: f32,
        stability_score: f32,
        predicted_fps: f32,
    ) -> DomainResult<Self> {
        if !(0.0..=100.0).contains(&performance_score) {
            return Err(DomainError::ValidationError(
                "Performance score must be between 0 and 100".into(),
            ));
        }

        if !(0.0..=100.0).contains(&stability_score) {
            return Err(DomainError::ValidationError(
                "Stability score must be between 0 and 100".into(),
            ));
        }

        let overall_score =
            (performance_score * 0.6) + (stability_score * 0.4);

        Ok(Self {
            performance_score,
            stability_score,
            predicted_fps,
            overall_score,
        })
    }

    pub fn is_playable(&self) -> bool {
        self.overall_score >= 50.0 && self.predicted_fps >= 30.0
    }
}
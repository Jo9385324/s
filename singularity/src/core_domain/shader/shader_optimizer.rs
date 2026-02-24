#![forbid(unsafe_code)]

use crate::core_domain::{DomainError, DomainResult};
use crate::core_domain::hardware::{HardwareAssessment, HardwareTier};
use super::{ShaderProfile, ShaderQuality};

/// Результат оптимизации шейдера
#[derive(Debug, Clone)]
pub struct ShaderOptimizationResult {
    pub selected_profile: ShaderProfile,
    pub estimated_fps_loss: f32,
    pub safe: bool,
}

/// Доменный оптимизатор шейдеров
pub struct ShaderOptimizer;

impl ShaderOptimizer {
    /// Выбор лучшего доступного шейдера под устройство
    pub fn optimize(
        available: &[ShaderProfile],
        hardware: &HardwareAssessment,
    ) -> DomainResult<ShaderOptimizationResult> {
        if available.is_empty() {
            return Err(DomainError::ValidationError(
                "No shader profiles provided".into(),
            ));
        }

        if !hardware.is_playable() {
            return Err(DomainError::ValidationError(
                "Hardware is not playable for shaders".into(),
            ));
        }

        // Фильтрация поддерживаемых
        let mut supported: Vec<&ShaderProfile> = available
            .iter()
            .filter(|s| s.is_supported(hardware.tier))
            .collect();

        if supported.is_empty() {
            return Err(DomainError::ValidationError(
                "No compatible shader found for this hardware tier".into(),
            ));
        }

        // Сортировка по качеству (сначала лучший возможный)
        supported.sort_by(|a, b| {
            quality_rank(b.quality)
                .cmp(&quality_rank(a.quality))
        });

        // Выбираем первый (лучший допустимый)
        let selected = supported[0].clone();

        let estimated_loss = selected.fps_penalty();

        // Безопасность: не превышать 35% потери FPS
        let safe = estimated_loss <= 35.0;

        Ok(ShaderOptimizationResult {
            selected_profile: selected.clone(),
            estimated_fps_loss: estimated_loss,
            safe,
        })
    }
}

/// Внутренний приоритет качества
fn quality_rank(q: ShaderQuality) -> u8 {
    match q {
        ShaderQuality::Off => 0,
        ShaderQuality::Low => 1,
        ShaderQuality::Medium => 2,
        ShaderQuality::High => 3,
        ShaderQuality::Ultra => 4,
    }
}
#![forbid(unsafe_code)]

pub mod shader_profile;
pub mod shader_optimizer;

pub use shader_profile::*;
pub use shader_optimizer::*;

use crate::core_domain::{DomainError, DomainResult};
use crate::core_domain::hardware::{HardwareAssessment, HardwareTier};

/// Уровень графического качества
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderQuality {
    Off,
    Low,
    Medium,
    High,
    Ultra,
}

/// Совместимость шейдера с устройством
#[derive(Debug, Clone)]
pub struct ShaderCompatibility {
    pub supported: bool,
    pub recommended_quality: ShaderQuality,
}

impl ShaderCompatibility {
    pub fn new(
        supported: bool,
        recommended_quality: ShaderQuality,
    ) -> Self {
        Self {
            supported,
            recommended_quality,
        }
    }
}

/// Доменный сервис проверки совместимости
pub struct ShaderCompatibilityService;

impl ShaderCompatibilityService {
    pub fn evaluate(
        assessment: &HardwareAssessment,
    ) -> DomainResult<ShaderCompatibility> {
        if !assessment.is_playable() {
            return Ok(ShaderCompatibility::new(
                false,
                ShaderQuality::Off,
            ));
        }

        let quality = match assessment.tier {
            HardwareTier::Low => ShaderQuality::Off,
            HardwareTier::Medium => ShaderQuality::Low,
            HardwareTier::High => ShaderQuality::High,
            HardwareTier::Ultra => ShaderQuality::Ultra,
        };

        Ok(ShaderCompatibility::new(true, quality))
    }
}
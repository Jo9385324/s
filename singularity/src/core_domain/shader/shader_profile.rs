#![forbid(unsafe_code)]

use crate::core_domain::{DomainError, DomainResult};
use crate::core_domain::hardware::HardwareTier;
use super::ShaderQuality;

/// Тип шейдерного пакета
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderType {
    VanillaEnhanced,
    Lightweight,
    Cinematic,
    RayTracingLike,
}

/// Профиль шейдера
#[derive(Debug, Clone)]
pub struct ShaderProfile {
    pub name: String,
    pub shader_type: ShaderType,
    pub quality: ShaderQuality,

    pub gpu_load: f32,       // относительная нагрузка 0-100
    pub vram_usage_gb: f32,
    pub required_tier: HardwareTier,
}

impl ShaderProfile {
    pub fn new(
        name: String,
        shader_type: ShaderType,
        quality: ShaderQuality,
        gpu_load: f32,
        vram_usage_gb: f32,
        required_tier: HardwareTier,
    ) -> DomainResult<Self> {
        if name.trim().is_empty() {
            return Err(DomainError::ValidationError(
                "Shader name cannot be empty".into(),
            ));
        }

        if !(0.0..=100.0).contains(&gpu_load) {
            return Err(DomainError::ValidationError(
                "GPU load must be 0-100".into(),
            ));
        }

        if vram_usage_gb <= 0.0 {
            return Err(DomainError::ValidationError(
                "VRAM usage must be greater than 0".into(),
            ));
        }

        Ok(Self {
            name,
            shader_type,
            quality,
            gpu_load,
            vram_usage_gb,
            required_tier,
        })
    }

    /// Проверка совместимости по tier
    pub fn is_supported(&self, tier: HardwareTier) -> bool {
        tier as u8 >= self.required_tier as u8
    }

    /// Штраф к FPS
    pub fn fps_penalty(&self) -> f32 {
        match self.shader_type {
            ShaderType::VanillaEnhanced => 5.0,
            ShaderType::Lightweight => 10.0,
            ShaderType::Cinematic => 25.0,
            ShaderType::RayTracingLike => 40.0,
        } * (self.gpu_load / 100.0)
    }
}
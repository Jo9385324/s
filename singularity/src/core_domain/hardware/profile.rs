#![forbid(unsafe_code)]

use crate::core_domain::{DomainError, DomainResult};
use super::{HardwareAssessment, HardwareTier};

/// Информация о CPU
#[derive(Debug, Clone)]
pub struct CpuInfo {
    pub cores: u32,
    pub threads: u32,
    pub frequency_ghz: f32,
    pub benchmark_score: f32, // 0-100
}

/// Информация о GPU
#[derive(Debug, Clone)]
pub struct GpuInfo {
    pub vram_gb: f32,
    pub benchmark_score: f32, // 0-100
}

/// Полный аппаратный профиль
#[derive(Debug, Clone)]
pub struct HardwareProfile {
    pub cpu: CpuInfo,
    pub gpu: GpuInfo,
    pub total_ram_gb: f32,
}

impl HardwareProfile {
    pub fn validate(&self) -> DomainResult<()> {
        if self.cpu.cores == 0 {
            return Err(DomainError::ValidationError(
                "CPU cores must be greater than 0".into(),
            ));
        }

        if self.cpu.threads == 0 {
            return Err(DomainError::ValidationError(
                "CPU threads must be greater than 0".into(),
            ));
        }

        if !(0.0..=100.0).contains(&self.cpu.benchmark_score) {
            return Err(DomainError::ValidationError(
                "CPU benchmark must be 0-100".into(),
            ));
        }

        if !(0.0..=100.0).contains(&self.gpu.benchmark_score) {
            return Err(DomainError::ValidationError(
                "GPU benchmark must be 0-100".into(),
            ));
        }

        if self.total_ram_gb <= 0.0 {
            return Err(DomainError::ValidationError(
                "RAM must be greater than 0".into(),
            ));
        }

        if self.gpu.vram_gb <= 0.0 {
            return Err(DomainError::ValidationError(
                "VRAM must be greater than 0".into(),
            ));
        }

        Ok(())
    }

    /// Сбалансированный общий score
    pub fn balanced_score(&self) -> DomainResult<f32> {
        self.validate()?;

        let cpu_weight = 0.4;
        let gpu_weight = 0.4;
        let ram_weight = 0.2;

        let ram_score = (self.total_ram_gb / 32.0 * 100.0).clamp(0.0, 100.0);

        let score =
            (self.cpu.benchmark_score * cpu_weight)
                + (self.gpu.benchmark_score * gpu_weight)
                + (ram_score * ram_weight);

        Ok(score.clamp(0.0, 100.0))
    }

    /// Определение tier устройства
    pub fn assess(&self) -> DomainResult<HardwareAssessment> {
        let score = self.balanced_score()?;

        let tier = if score < 40.0 {
            HardwareTier::Low
        } else if score < 65.0 {
            HardwareTier::Medium
        } else if score < 85.0 {
            HardwareTier::High
        } else {
            HardwareTier::Ultra
        };

        HardwareAssessment::new(tier, score)
    }
}
use crate::core_domain::build::{BuildState, ResourceKind};
use crate::core_domain::{DomainError, DomainResult};

/// Профиль аппаратного обеспечения (доменный)
#[derive(Debug, Clone)]
pub struct HardwareProfile {
    pub cpu_score: f32,     // 0-100
    pub gpu_score: f32,     // 0-100
    pub total_ram_gb: f32,
    pub total_vram_gb: f32,
}

impl HardwareProfile {
    pub fn validate(&self) -> DomainResult<()> {
        if !(0.0..=100.0).contains(&self.cpu_score) {
            return Err(DomainError::ValidationError(
                "CPU score must be between 0 and 100".into(),
            ));
        }

        if !(0.0..=100.0).contains(&self.gpu_score) {
            return Err(DomainError::ValidationError(
                "GPU score must be between 0 and 100".into(),
            ));
        }

        if self.total_ram_gb <= 0.0 {
            return Err(DomainError::ValidationError(
                "RAM must be greater than 0".into(),
            ));
        }

        if self.total_vram_gb <= 0.0 {
            return Err(DomainError::ValidationError(
                "VRAM must be greater than 0".into(),
            ));
        }

        Ok(())
    }
}

/// Нагрузочный профиль сборки
#[derive(Debug, Clone)]
pub struct LoadProfile {
    pub cpu_load: f32,
    pub gpu_load: f32,
    pub ram_usage_gb: f32,
    pub vram_usage_gb: f32,
}

pub struct PerformanceScorer;

impl PerformanceScorer {
    /// Расчёт нагрузки сборки на основе ресурсов
    pub fn calculate_load(build: &BuildState) -> LoadProfile {
        let mod_count = build.resources_by_kind(ResourceKind::Mod).len() as f32;
        let shader_count = build.resources_by_kind(ResourceKind::Shader).len() as f32;
        let resourcepack_count =
            build.resources_by_kind(ResourceKind::ResourcePack).len() as f32;

        // Эвристическая модель нагрузки
        let cpu_load = mod_count * 2.5;
        let gpu_load = shader_count * 15.0 + resourcepack_count * 3.0;
        let ram_usage_gb = 2.0 + (mod_count * 0.15);
        let vram_usage_gb = 1.0 + (shader_count * 0.5);

        LoadProfile {
            cpu_load,
            gpu_load,
            ram_usage_gb,
            vram_usage_gb,
        }
    }

    /// Рассчитать performance score
    pub fn score(
        build: &BuildState,
        hardware: &HardwareProfile,
    ) -> DomainResult<f32> {
        hardware.validate()?;

        let load = Self::calculate_load(build);

        let cpu_ratio = load.cpu_load / hardware.cpu_score.max(1.0);
        let gpu_ratio = load.gpu_load / hardware.gpu_score.max(1.0);
        let ram_ratio = load.ram_usage_gb / hardware.total_ram_gb;
        let vram_ratio = load.vram_usage_gb / hardware.total_vram_gb;

        let pressure =
            (cpu_ratio * 0.3) +
                (gpu_ratio * 0.4) +
                (ram_ratio * 0.2) +
                (vram_ratio * 0.1);

        let score = (100.0 - (pressure * 100.0)).clamp(0.0, 100.0);

        Ok(score)
    }
}
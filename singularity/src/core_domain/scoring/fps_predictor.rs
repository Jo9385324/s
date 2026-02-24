#![forbid(unsafe_code)]

use crate::core_domain::build::{BuildState, ResourceKind};
use crate::core_domain::scoring::performance::{HardwareProfile, PerformanceScorer};
use crate::core_domain::{DomainError, DomainResult};

pub struct FpsPredictor;

impl FpsPredictor {
    /// Базовый FPS без нагрузки (теоретический максимум)
    fn base_fps(hardware: &HardwareProfile) -> f32 {
        // Баланс CPU и GPU
        (hardware.cpu_score * 0.5) + (hardware.gpu_score * 0.5)
    }

    /// Прогноз FPS
    pub fn predict(
        build: &BuildState,
        hardware: &HardwareProfile,
    ) -> DomainResult<f32> {
        hardware.validate()?;
        build.validate()?;

        let load = PerformanceScorer::calculate_load(build);

        let cpu_pressure = load.cpu_load / hardware.cpu_score.max(1.0);
        let gpu_pressure = load.gpu_load / hardware.gpu_score.max(1.0);

        let dominant_pressure = cpu_pressure.max(gpu_pressure);

        let mut fps = Self::base_fps(hardware);

        // Нелинейная деградация
        if dominant_pressure > 1.0 {
            let overload = dominant_pressure - 1.0;
            fps -= overload.powf(1.5) * 60.0;
        } else {
            fps -= dominant_pressure * 20.0;
        }

        // Шейдерный штраф
        let shader_count =
            build.resources_by_kind(ResourceKind::Shader).len() as f32;

        if shader_count > 0.0 {
            fps -= shader_count * 8.0;
        }

        // Минимальный предел
        let fps = fps.clamp(5.0, 300.0);

        Ok(fps)
    }
}
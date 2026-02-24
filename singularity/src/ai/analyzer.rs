#![forbid(unsafe_code)]

use crate::core_domain::hardware::{HardwareAssessment, HardwareTier};
use crate::core_domain::modpack::manifest::ModpackManifest;
use crate::core_domain::build::build_state::BuildState;

/// Результат AI-анализа
#[derive(Debug, Clone)]
pub struct BuildAnalysis {
    pub hardware_tier: HardwareTier,
    pub total_mods: usize,
    pub estimated_memory_usage_gb: f32,
    pub estimated_gpu_pressure: f32,
    pub instability_risk: f32,
    pub bottleneck_cpu: bool,
    pub bottleneck_gpu: bool,
    pub bottleneck_memory: bool,
}

/// Контракт анализатора
pub trait BuildAnalyzer: Send + Sync {
    fn analyze(
        &self,
        hardware: &HardwareAssessment,
        manifest: &ModpackManifest,
        state: &BuildState,
    ) -> Result<BuildAnalysis, String>;
}

/// Стандартная реализация анализатора
pub struct DefaultBuildAnalyzer;

impl DefaultBuildAnalyzer {
    pub fn new() -> Self {
        Self
    }

    fn estimate_memory_usage(manifest: &ModpackManifest) -> f32 {
        manifest
            .mods
            .iter()
            .map(|m| m.memory_impact_gb)
            .sum()
    }

    fn estimate_gpu_pressure(manifest: &ModpackManifest) -> f32 {
        manifest
            .mods
            .iter()
            .map(|m| m.gpu_impact_percent)
            .sum()
    }

    fn estimate_instability(manifest: &ModpackManifest) -> f32 {
        manifest
            .mods
            .iter()
            .map(|m| m.instability_risk)
            .sum::<f32>()
            .min(100.0)
    }
}

impl BuildAnalyzer for DefaultBuildAnalyzer {
    fn analyze(
        &self,
        hardware: &HardwareAssessment,
        manifest: &ModpackManifest,
        _state: &BuildState,
    ) -> Result<BuildAnalysis, String> {
        let memory_usage = Self::estimate_memory_usage(manifest);
        let gpu_pressure = Self::estimate_gpu_pressure(manifest);
        let instability = Self::estimate_instability(manifest);

        let bottleneck_memory = memory_usage > hardware.available_ram_gb;
        let bottleneck_gpu = gpu_pressure > hardware.gpu_score;
        let bottleneck_cpu = hardware.cpu_score < 50.0 && manifest.mods.len() > 50;

        Ok(BuildAnalysis {
            hardware_tier: hardware.tier,
            total_mods: manifest.mods.len(),
            estimated_memory_usage_gb: memory_usage,
            estimated_gpu_pressure: gpu_pressure,
            instability_risk: instability,
            bottleneck_cpu,
            bottleneck_gpu,
            bottleneck_memory,
        })
    }
}
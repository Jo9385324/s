#![forbid(unsafe_code)]

use crate::ai::analyzer::BuildAnalysis;
use crate::core_domain::hardware::HardwareTier;

/// Уровень оптимизации
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptimizationLevel {
    Aggressive,
    Balanced,
    Performance,
}

/// Стратегия оптимизации
#[derive(Debug, Clone)]
pub struct OptimizationStrategy {
    pub level: OptimizationLevel,
    pub memory_budget_gb: f32,
    pub gpu_budget_percent: f32,
}

/// Контракт планировщика стратегии
pub trait StrategyPlanner: Send + Sync {
    fn plan(&self, analysis: &BuildAnalysis) -> Result<OptimizationStrategy, String>;
}

/// Стандартная реализация планировщика
pub struct DefaultStrategyPlanner;

impl DefaultStrategyPlanner {
    pub fn new() -> Self {
        Self
    }

    fn base_memory_budget(tier: HardwareTier) -> f32 {
        match tier {
            HardwareTier::Low => 4.0,
            HardwareTier::Mid => 8.0,
            HardwareTier::High => 16.0,
            HardwareTier::Ultra => 32.0,
        }
    }

    fn base_gpu_budget(tier: HardwareTier) -> f32 {
        match tier {
            HardwareTier::Low => 40.0,
            HardwareTier::Mid => 65.0,
            HardwareTier::High => 85.0,
            HardwareTier::Ultra => 100.0,
        }
    }
}

impl StrategyPlanner for DefaultStrategyPlanner {
    fn plan(&self, analysis: &BuildAnalysis) -> Result<OptimizationStrategy, String> {
        let mut level = OptimizationLevel::Balanced;

        if analysis.bottleneck_memory || analysis.bottleneck_gpu {
            level = OptimizationLevel::Aggressive;
        } else if analysis.hardware_tier == HardwareTier::Ultra
            && analysis.instability_risk < 40.0
        {
            level = OptimizationLevel::Performance;
        }

        let base_memory = Self::base_memory_budget(analysis.hardware_tier);
        let base_gpu = Self::base_gpu_budget(analysis.hardware_tier);

        let memory_budget = match level {
            OptimizationLevel::Aggressive => base_memory * 0.8,
            OptimizationLevel::Balanced => base_memory,
            OptimizationLevel::Performance => base_memory * 1.2,
        };

        let gpu_budget = match level {
            OptimizationLevel::Aggressive => base_gpu * 0.8,
            OptimizationLevel::Balanced => base_gpu,
            OptimizationLevel::Performance => base_gpu * 1.1,
        };

        Ok(OptimizationStrategy {
            level,
            memory_budget_gb: memory_budget,
            gpu_budget_percent: gpu_budget,
        })
    }
}
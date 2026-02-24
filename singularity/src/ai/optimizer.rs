#![forbid(unsafe_code)]

use crate::core_domain::modpack::manifest::{ModpackManifest, ModEntry};
use crate::ai::strategy::{OptimizationStrategy, OptimizationLevel};

/// Контракт оптимизатора
pub trait BuildOptimizer: Send + Sync {
    fn optimize(
        &self,
        manifest: &ModpackManifest,
        strategy: &OptimizationStrategy,
    ) -> Result<ModpackManifest, String>;
}

/// Стандартная реализация оптимизатора
pub struct DefaultBuildOptimizer;

impl DefaultBuildOptimizer {
    pub fn new() -> Self {
        Self
    }

    fn apply_memory_limit(
        mods: &mut Vec<ModEntry>,
        memory_limit: f32,
    ) {
        let mut current: f32 = mods.iter().map(|m| m.memory_impact_gb).sum();

        if current <= memory_limit {
            return;
        }

        // Сортируем по убыванию потребления памяти
        mods.sort_by(|a, b| {
            b.memory_impact_gb
                .partial_cmp(&a.memory_impact_gb)
                .unwrap()
        });

        while current > memory_limit && !mods.is_empty() {
            let removed = mods.remove(0);
            current -= removed.memory_impact_gb;
        }
    }

    fn apply_gpu_limit(
        mods: &mut Vec<ModEntry>,
        gpu_limit: f32,
    ) {
        let mut current: f32 = mods.iter().map(|m| m.gpu_impact_percent).sum();

        if current <= gpu_limit {
            return;
        }

        // Сортировка по GPU-нагрузке
        mods.sort_by(|a, b| {
            b.gpu_impact_percent
                .partial_cmp(&a.gpu_impact_percent)
                .unwrap()
        });

        while current > gpu_limit && !mods.is_empty() {
            let removed = mods.remove(0);
            current -= removed.gpu_impact_percent;
        }
    }

    fn apply_stability_filter(
        mods: &mut Vec<ModEntry>,
        max_instability: f32,
    ) {
        let mut current: f32 = mods.iter().map(|m| m.instability_risk).sum();

        if current <= max_instability {
            return;
        }

        mods.sort_by(|a, b| {
            b.instability_risk
                .partial_cmp(&a.instability_risk)
                .unwrap()
        });

        while current > max_instability && !mods.is_empty() {
            let removed = mods.remove(0);
            current -= removed.instability_risk;
        }
    }
}

impl BuildOptimizer for DefaultBuildOptimizer {
    fn optimize(
        &self,
        manifest: &ModpackManifest,
        strategy: &OptimizationStrategy,
    ) -> Result<ModpackManifest, String> {
        let mut new_manifest = manifest.clone();
        let mut mods = new_manifest.mods.clone();

        match strategy.level {
            OptimizationLevel::Aggressive => {
                Self::apply_memory_limit(&mut mods, strategy.memory_budget_gb * 0.8);
                Self::apply_gpu_limit(&mut mods, strategy.gpu_budget_percent * 0.8);
                Self::apply_stability_filter(&mut mods, 50.0);
            }
            OptimizationLevel::Balanced => {
                Self::apply_memory_limit(&mut mods, strategy.memory_budget_gb);
                Self::apply_gpu_limit(&mut mods, strategy.gpu_budget_percent);
                Self::apply_stability_filter(&mut mods, 70.0);
            }
            OptimizationLevel::Performance => {
                Self::apply_memory_limit(&mut mods, strategy.memory_budget_gb * 1.1);
                Self::apply_gpu_limit(&mut mods, strategy.gpu_budget_percent);
                Self::apply_stability_filter(&mut mods, 85.0);
            }
        }

        new_manifest.mods = mods;

        Ok(new_manifest)
    }
}
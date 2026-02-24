#![forbid(unsafe_code)]

pub mod analyzer;
pub mod optimizer;
pub mod strategy;

pub mod reasoning;
pub mod embeddings;
pub mod runtime;

use crate::core_domain::hardware::HardwareAssessment;
use crate::core_domain::modpack::manifest::ModpackManifest;
use crate::core_domain::build::build_state::BuildState;

pub use analyzer::*;
pub use optimizer::*;
pub use strategy::*;

/// Центральная AI-система лаунчера
pub struct AiEngine<A, O, S>
where
    A: BuildAnalyzer,
    O: BuildOptimizer,
    S: StrategyPlanner,
{
    analyzer: A,
    optimizer: O,
    planner: S,
}

impl<A, O, S> AiEngine<A, O, S>
where
    A: BuildAnalyzer,
    O: BuildOptimizer,
    S: StrategyPlanner,
{
    pub fn new(analyzer: A, optimizer: O, planner: S) -> Self {
        Self {
            analyzer,
            optimizer,
            planner,
        }
    }

    /// Полный AI pipeline:
    /// 1. Анализ сборки
    /// 2. Формирование стратегии
    /// 3. Оптимизация
    pub fn process(
        &self,
        hardware: &HardwareAssessment,
        manifest: &ModpackManifest,
        state: &BuildState,
    ) -> Result<ModpackManifest, String> {
        let analysis = self.analyzer.analyze(hardware, manifest, state)?;
        let strategy = self.planner.plan(&analysis)?;
        let optimized = self.optimizer.optimize(manifest, &strategy)?;

        Ok(optimized)
    }
}
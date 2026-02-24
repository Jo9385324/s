#![forbid(unsafe_code)]

use crate::core_domain::build::{BuildState, ResourceKind};
use crate::core_domain::dependency::DependencyGraph;
use crate::core_domain::{DomainError, DomainResult};

/// Параметры оценки стабильности
#[derive(Debug, Clone)]
pub struct StabilityFactors {
    pub dependency_density: f32,
    pub mod_complexity: f32,
    pub shader_risk: f32,
}

pub struct StabilityScorer;

impl StabilityScorer {
    /// Рассчитать факторы стабильности
    pub fn analyze(
        build: &BuildState,
        graph: &DependencyGraph,
    ) -> StabilityFactors {
        let mod_count =
            build.resources_by_kind(ResourceKind::Mod).len() as f32;

        let shader_count =
            build.resources_by_kind(ResourceKind::Shader).len() as f32;

        let node_count = graph.len() as f32;

        let dependency_edges: f32 = graph
            .all_nodes()
            .iter()
            .map(|n| n.dependencies.len() as f32)
            .sum();

        let dependency_density = if node_count > 0.0 {
            dependency_edges / node_count
        } else {
            0.0
        };

        let mod_complexity = mod_count * 1.2;

        let shader_risk = if shader_count > 0.0 {
            shader_count * 10.0
        } else {
            0.0
        };

        StabilityFactors {
            dependency_density,
            mod_complexity,
            shader_risk,
        }
    }

    /// Рассчитать итоговый stability score
    pub fn score(
        build: &BuildState,
        graph: &DependencyGraph,
    ) -> DomainResult<f32> {
        build.validate()?;
        graph.detect_cycle()
            .map_err(|e| DomainError::DependencyCycle(format!("{:?}", e)))?;

        let factors = Self::analyze(build, graph);

        let instability =
            (factors.dependency_density * 5.0) +
                (factors.mod_complexity * 0.8) +
                (factors.shader_risk * 0.5);

        let score = (100.0 - instability).clamp(0.0, 100.0);

        Ok(score)
    }
}
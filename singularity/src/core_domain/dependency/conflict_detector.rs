use std::collections::HashSet;

use crate::core_domain::{Id, Version};
use super::{
    DependencyGraph,
    DependencyKind,
    DependencyError,
    DependencyResult,
};

/// Отчёт о конфликтах
#[derive(Debug, Clone)]
pub struct ConflictReport {
    pub incompatible_pairs: Vec<(Id, Id)>,
    pub version_conflicts: Vec<(Id, Id)>,
}

impl ConflictReport {
    pub fn is_empty(&self) -> bool {
        self.incompatible_pairs.is_empty() && self.version_conflicts.is_empty()
    }
}

pub struct ConflictDetector;

impl ConflictDetector {
    pub fn detect(
        graph: &DependencyGraph,
        registry: &std::collections::HashMap<String, Version>,
    ) -> DependencyResult<ConflictReport> {
        let mut incompatible_pairs = Vec::new();
        let mut version_conflicts = Vec::new();

        for node in graph.all_nodes() {
            for dependency in &node.dependencies {
                match dependency.kind {
                    DependencyKind::Incompatible => {
                        if registry.contains_key(dependency.target.value()) {
                            incompatible_pairs.push((
                                node.id.clone(),
                                dependency.target.clone(),
                            ));
                        }
                    }

                    DependencyKind::Required | DependencyKind::Optional => {
                        if let Some(constraint) =
                            &dependency.version_constraint
                        {
                            if let Some(actual_version) =
                                registry.get(dependency.target.value())
                            {
                                if !constraint.matches(actual_version) {
                                    version_conflicts.push((
                                        node.id.clone(),
                                        dependency.target.clone(),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }

        if !incompatible_pairs.is_empty() || !version_conflicts.is_empty() {
            return Ok(ConflictReport {
                incompatible_pairs,
                version_conflicts,
            });
        }

        Ok(ConflictReport {
            incompatible_pairs: Vec::new(),
            version_conflicts: Vec::new(),
        })
    }

    /// Жёсткая проверка без отчёта
    pub fn assert_no_conflicts(
        graph: &DependencyGraph,
        registry: &std::collections::HashMap<String, Version>,
    ) -> DependencyResult<()> {
        let report = Self::detect(graph, registry)?;

        if !report.is_empty() {
            return Err(DependencyError::IncompatibleDependency(
                "Dependency conflicts detected".into(),
            ));
        }

        Ok(())
    }

    /// Поиск пересекающихся incompatible зависимостей
    pub fn detect_mutual_incompatibilities(
        graph: &DependencyGraph,
    ) -> Vec<(Id, Id)> {
        let mut seen = HashSet::new();
        let mut conflicts = Vec::new();

        for node in graph.all_nodes() {
            for dependency in &node.dependencies {
                if dependency.kind == DependencyKind::Incompatible {
                    let pair = (
                        node.id.value().to_string(),
                        dependency.target.value().to_string(),
                    );

                    if !seen.contains(&pair) {
                        conflicts.push((
                            node.id.clone(),
                            dependency.target.clone(),
                        ));
                        seen.insert(pair);
                    }
                }
            }
        }

        conflicts
    }
}
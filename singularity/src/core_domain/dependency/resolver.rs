use std::collections::{HashMap, HashSet};

use crate::core_domain::{Id, Version};
use super::{
    DependencyGraph,
    DependencyKind,
    DependencyError,
    DependencyResult,
};

/// Контекст доступных версий сущностей
#[derive(Debug, Clone)]
pub struct VersionRegistry {
    versions: HashMap<String, Version>,
}

impl VersionRegistry {
    pub fn new() -> Self {
        Self {
            versions: HashMap::new(),
        }
    }

    pub fn register(&mut self, id: Id, version: Version) {
        self.versions.insert(id.value().to_string(), version);
    }

    pub fn get(&self, id: &Id) -> Option<&Version> {
        self.versions.get(id.value())
    }

    pub fn contains(&self, id: &Id) -> bool {
        self.versions.contains_key(id.value())
    }
}

/// Результат разрешения зависимостей
#[derive(Debug, Clone)]
pub struct ResolutionResult {
    pub load_order: Vec<Id>,
}

pub struct DependencyResolver;

impl DependencyResolver {
    pub fn resolve(
        graph: &DependencyGraph,
        registry: &VersionRegistry,
    ) -> DependencyResult<ResolutionResult> {
        graph.detect_cycle()?;

        for node in graph.all_nodes() {
            for dependency in &node.dependencies {
                match dependency.kind {
                    DependencyKind::Required => {
                        if !registry.contains(&dependency.target) {
                            return Err(
                                DependencyError::MissingDependency(
                                    format!(
                                        "Missing required dependency: {} for {}",
                                        dependency.target.value(),
                                        node.id.value()
                                    ),
                                ),
                            );
                        }

                        if let Some(version_constraint) =
                            &dependency.version_constraint
                        {
                            let target_version = registry
                                .get(&dependency.target)
                                .ok_or_else(|| {
                                    DependencyError::MissingDependency(
                                        format!(
                                            "Missing version info for {}",
                                            dependency.target.value()
                                        ),
                                    )
                                })?;

                            if !version_constraint.matches(target_version) {
                                return Err(
                                    DependencyError::VersionMismatch(
                                        format!(
                                            "Version mismatch for dependency {}",
                                            dependency.target.value()
                                        ),
                                    ),
                                );
                            }
                        }
                    }

                    DependencyKind::Optional => {
                        if registry.contains(&dependency.target) {
                            if let Some(version_constraint) =
                                &dependency.version_constraint
                            {
                                if let Some(target_version) =
                                    registry.get(&dependency.target)
                                {
                                    if !version_constraint
                                        .matches(target_version)
                                    {
                                        return Err(
                                            DependencyError::VersionMismatch(
                                                format!(
                                                    "Optional dependency version mismatch: {}",
                                                    dependency.target.value()
                                                ),
                                            ),
                                        );
                                    }
                                }
                            }
                        }
                    }

                    DependencyKind::Incompatible => {
                        if registry.contains(&dependency.target) {
                            return Err(
                                DependencyError::IncompatibleDependency(
                                    format!(
                                        "{} is incompatible with {}",
                                        node.id.value(),
                                        dependency.target.value()
                                    ),
                                ),
                            );
                        }
                    }
                }
            }
        }

        let load_order = graph.topological_sort()?;

        Ok(ResolutionResult { load_order })
    }

    /// Проверка, что все required зависимости замкнуты
    pub fn validate_closed_world(
        graph: &DependencyGraph,
        registry: &VersionRegistry,
    ) -> DependencyResult<()> {
        let mut all_required = HashSet::new();

        for node in graph.all_nodes() {
            for dependency in &node.dependencies {
                if dependency.kind == DependencyKind::Required {
                    all_required.insert(dependency.target.value().to_string());
                }
            }
        }

        for required in all_required {
            if !registry.versions.contains_key(&required) {
                return Err(DependencyError::MissingDependency(
                    format!("Unresolved required dependency: {}", required),
                ));
            }
        }

        Ok(())
    }
}
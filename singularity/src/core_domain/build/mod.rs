pub mod build_state;
pub mod build_validator;
pub mod resource_stack;

pub use build_state::*;
pub use build_validator::*;
pub use resource_stack::*;

use crate::core_domain::{DomainError, DomainResult, Id};

/// Тип ресурса внутри сборки
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceKind {
    Mod,
    Shader,
    ResourcePack,
    DataPack,
}

/// Унифицированное представление ресурса сборки
#[derive(Debug, Clone)]
pub struct BuildResource {
    pub id: Id,
    pub kind: ResourceKind,
    pub enabled: bool,
}

impl BuildResource {
    pub fn new(id: Id, kind: ResourceKind) -> Self {
        Self {
            id,
            kind,
            enabled: true,
        }
    }

    pub fn disable(&mut self) {
        self.enabled = false;
    }

    pub fn enable(&mut self) {
        self.enabled = true;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
}

/// Сводная статистика сборки
#[derive(Debug, Clone)]
pub struct BuildSummary {
    pub total_resources: usize,
    pub enabled_resources: usize,
    pub disabled_resources: usize,
}

impl BuildSummary {
    pub fn from_resources(resources: &[BuildResource]) -> Self {
        let total = resources.len();
        let enabled = resources.iter().filter(|r| r.enabled).count();
        let disabled = total - enabled;

        Self {
            total_resources: total,
            enabled_resources: enabled,
            disabled_resources: disabled,
        }
    }
}

/// Проверка уникальности ресурсов в сборке
pub fn ensure_unique(resources: &[BuildResource]) -> DomainResult<()> {
    use std::collections::HashSet;

    let mut set = HashSet::new();

    for resource in resources {
        if !set.insert(resource.id.value().to_string()) {
            return Err(DomainError::ValidationError(format!(
                "Duplicate resource detected: {}",
                resource.id.value()
            )));
        }
    }

    Ok(())
}
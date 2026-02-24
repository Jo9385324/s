pub mod graph;
pub mod resolver;
pub mod conflict_detector;

pub use graph::*;
pub use resolver::*;
pub use conflict_detector::*;

use crate::core_domain::{DomainError, DomainResult, Id, VersionConstraint};

/// Тип зависимости
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DependencyKind {
    Required,
    Optional,
    Incompatible,
}

/// Доменная модель зависимости
#[derive(Debug, Clone)]
pub struct Dependency {
    pub target: Id,
    pub version_constraint: Option<VersionConstraint>,
    pub kind: DependencyKind,
}

impl Dependency {
    pub fn new(
        target: Id,
        version_constraint: Option<VersionConstraint>,
        kind: DependencyKind,
    ) -> Self {
        Self {
            target,
            version_constraint,
            kind,
        }
    }

    /// Проверка версии
    pub fn matches_version(
        &self,
        version: Option<&crate::core_domain::Version>,
    ) -> bool {
        match (&self.version_constraint, version) {
            (Some(constraint), Some(version)) => constraint.matches(version),
            (Some(_), None) => false,
            (None, _) => true,
        }
    }
}

/// Ошибка зависимостей
#[derive(Debug)]
pub enum DependencyError {
    CycleDetected(String),
    MissingDependency(String),
    VersionMismatch(String),
    IncompatibleDependency(String),
}

impl From<DependencyError> for DomainError {
    fn from(value: DependencyError) -> Self {
        match value {
            DependencyError::CycleDetected(e) => {
                DomainError::DependencyCycle(e)
            }
            DependencyError::MissingDependency(e) => {
                DomainError::NotFound(e)
            }
            DependencyError::VersionMismatch(e) => {
                DomainError::ValidationError(e)
            }
            DependencyError::IncompatibleDependency(e) => {
                DomainError::ConflictDetected(e)
            }
        }
    }
}

/// Общий результат для dependency системы
pub type DependencyResult<T> = Result<T, DependencyError>;
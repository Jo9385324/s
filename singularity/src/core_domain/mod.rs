#![forbid(unsafe_code)]

pub mod build;
pub mod modpack;
pub mod dependency;
pub mod scoring;
pub mod hardware;
pub mod shader;

use std::fmt::Debug;

/// Базовый доменный результат
pub type DomainResult<T> = Result<T, DomainError>;

/// Унифицированная доменная ошибка
#[derive(Debug, Clone)]
pub enum DomainError {
    ValidationError(String),
    ConflictDetected(String),
    DependencyCycle(String),
    NotFound(String),
    InvalidState(String),
}

impl std::fmt::Display for DomainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DomainError::ValidationError(e) => write!(f, "Validation error: {e}"),
            DomainError::ConflictDetected(e) => write!(f, "Conflict detected: {e}"),
            DomainError::DependencyCycle(e) => write!(f, "Dependency cycle: {e}"),
            DomainError::NotFound(e) => write!(f, "Not found: {e}"),
            DomainError::InvalidState(e) => write!(f, "Invalid state: {e}"),
        }
    }
}

impl std::error::Error for DomainError {}

/// Базовый доменный идентификатор
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Id(String);

impl Id {
    pub fn new(value: impl Into<String>) -> DomainResult<Self> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(DomainError::ValidationError(
                "Identifier cannot be empty".into(),
            ));
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

/// Версионирование доменных сущностей
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl Version {
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self { major, minor, patch }
    }

    pub fn parse(input: &str) -> DomainResult<Self> {
        let parts: Vec<&str> = input.split('.').collect();
        if parts.len() != 3 {
            return Err(DomainError::ValidationError(
                "Version must be in format MAJOR.MINOR.PATCH".into(),
            ));
        }

        let major = parts[0].parse().map_err(|_| {
            DomainError::ValidationError("Invalid major version".into())
        })?;

        let minor = parts[1].parse().map_err(|_| {
            DomainError::ValidationError("Invalid minor version".into())
        })?;

        let patch = parts[2].parse().map_err(|_| {
            DomainError::ValidationError("Invalid patch version".into())
        })?;

        Ok(Self { major, minor, patch })
    }

    pub fn major(&self) -> u32 {
        self.major
    }

    pub fn minor(&self) -> u32 {
        self.minor
    }

    pub fn patch(&self) -> u32 {
        self.patch
    }
}

/// Ограничение версии (>=, <=, exact)
#[derive(Debug, Clone)]
pub enum VersionConstraint {
    Exact(Version),
    GreaterOrEqual(Version),
    LessOrEqual(Version),
}

impl VersionConstraint {
    pub fn matches(&self, version: &Version) -> bool {
        match self {
            VersionConstraint::Exact(v) => version == v,
            VersionConstraint::GreaterOrEqual(v) => {
                (version.major, version.minor, version.patch)
                    >= (v.major, v.minor, v.patch)
            }
            VersionConstraint::LessOrEqual(v) => {
                (version.major, version.minor, version.patch)
                    <= (v.major, v.minor, v.patch)
            }
        }
    }
}
pub mod manifest;
pub mod generator;

pub use manifest::*;
pub use generator::*;

use crate::core_domain::{DomainError, DomainResult, Id, Version};

/// Тип модпака
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModpackType {
    Performance,
    VanillaPlus,
    Hardcore,
    Technical,
    Magic,
    Mixed,
}

/// Метаданные модпака
#[derive(Debug, Clone)]
pub struct ModpackMetadata {
    pub id: Id,
    pub name: String,
    pub version: Version,
    pub description: String,
    pub author: String,
    pub modpack_type: ModpackType,
}

impl ModpackMetadata {
    pub fn new(
        id: Id,
        name: impl Into<String>,
        version: Version,
        description: impl Into<String>,
        author: impl Into<String>,
        modpack_type: ModpackType,
    ) -> DomainResult<Self> {
        let name = name.into();
        let description = description.into();
        let author = author.into();

        if name.trim().is_empty() {
            return Err(DomainError::ValidationError(
                "Modpack name cannot be empty".into(),
            ));
        }

        if author.trim().is_empty() {
            return Err(DomainError::ValidationError(
                "Author cannot be empty".into(),
            ));
        }

        Ok(Self {
            id,
            name,
            version,
            description,
            author,
            modpack_type,
        })
    }
}
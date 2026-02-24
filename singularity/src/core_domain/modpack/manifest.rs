use crate::core_domain::{DomainError, DomainResult, Id, Version};
use crate::core_domain::build::{BuildState, ResourceKind};

/// Доменный манифест модпака
#[derive(Debug, Clone)]
pub struct ModpackManifest {
    pub modpack_id: Id,
    pub modpack_version: Version,
    pub minecraft_version: Version,
    pub mods: Vec<Id>,
    pub shaders: Vec<Id>,
    pub resourcepacks: Vec<Id>,
    pub datapacks: Vec<Id>,
}

impl ModpackManifest {
    /// Создать пустой манифест
    pub fn new(
        modpack_id: Id,
        modpack_version: Version,
        minecraft_version: Version,
    ) -> Self {
        Self {
            modpack_id,
            modpack_version,
            minecraft_version,
            mods: Vec::new(),
            shaders: Vec::new(),
            resourcepacks: Vec::new(),
            datapacks: Vec::new(),
        }
    }

    /// Сформировать манифест из BuildState
    pub fn from_build(
        build: &BuildState,
        modpack_id: Id,
        modpack_version: Version,
        minecraft_version: Version,
    ) -> DomainResult<Self> {
        build.validate()?;

        let mut manifest = Self::new(
            modpack_id,
            modpack_version,
            minecraft_version,
        );

        for resource in build.all_resources() {
            if !resource.is_enabled() {
                continue;
            }

            match resource.kind {
                ResourceKind::Mod => manifest.mods.push(resource.id.clone()),
                ResourceKind::Shader => manifest.shaders.push(resource.id.clone()),
                ResourceKind::ResourcePack => {
                    manifest.resourcepacks.push(resource.id.clone())
                }
                ResourceKind::DataPack => {
                    manifest.datapacks.push(resource.id.clone())
                }
            }
        }

        Ok(manifest)
    }

    /// Проверка целостности манифеста
    pub fn validate(&self) -> DomainResult<()> {
        if self.mods.is_empty() {
            return Err(DomainError::ValidationError(
                "Modpack must contain at least one mod".into(),
            ));
        }

        if self.minecraft_version.major() == 0 {
            return Err(DomainError::ValidationError(
                "Invalid Minecraft version".into(),
            ));
        }

        Ok(())
    }

    /// Общее количество ресурсов
    pub fn total_resources(&self) -> usize {
        self.mods.len()
            + self.shaders.len()
            + self.resourcepacks.len()
            + self.datapacks.len()
    }
}
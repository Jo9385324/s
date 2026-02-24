use crate::core_domain::{DomainError, DomainResult, Version};
use crate::core_domain::build::BuildState;
use super::{ModpackManifest, ModpackMetadata};

/// Генератор модпаков на основе доменного состояния сборки
pub struct ModpackGenerator;

impl ModpackGenerator {
    /// Полная генерация манифеста модпака
    pub fn generate(
        metadata: &ModpackMetadata,
        build: &BuildState,
        minecraft_version: Version,
    ) -> DomainResult<ModpackManifest> {
        // Проверка сборки
        build.validate()?;

        // Проверка наличия ресурсов
        if build.is_empty() {
            return Err(DomainError::InvalidState(
                "Cannot generate modpack from empty build".into(),
            ));
        }

        // Создание манифеста
        let manifest = ModpackManifest::from_build(
            build,
            metadata.id.clone(),
            metadata.version.clone(),
            minecraft_version,
        )?;

        // Валидация итогового манифеста
        manifest.validate()?;

        Ok(manifest)
    }

    /// Проверка совместимости версии модпака и Minecraft
    pub fn validate_version_compatibility(
        modpack_version: &Version,
        minecraft_version: &Version,
    ) -> DomainResult<()> {
        if modpack_version.major() == 0 {
            return Err(DomainError::ValidationError(
                "Modpack version major must be greater than 0".into(),
            ));
        }

        if minecraft_version.major() < 1 {
            return Err(DomainError::ValidationError(
                "Unsupported Minecraft version".into(),
            ));
        }

        Ok(())
    }
}
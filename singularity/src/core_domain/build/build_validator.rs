use crate::core_domain::{DomainError, DomainResult};
use super::{BuildState, ResourceKind};

/// Результат расширенной валидации сборки
#[derive(Debug, Clone)]
pub struct BuildValidationReport {
    pub has_mods: bool,
    pub has_shader: bool,
    pub shader_conflict: bool,
    pub resourcepack_conflict: bool,
    pub datapack_conflict: bool,
}

impl BuildValidationReport {
    pub fn is_valid(&self) -> bool {
        !self.shader_conflict
            && !self.resourcepack_conflict
            && !self.datapack_conflict
    }
}

/// Валидатор сборки
pub struct BuildValidator;

impl BuildValidator {
    pub fn validate(build: &BuildState) -> DomainResult<BuildValidationReport> {
        build.validate()?; // базовая проверка уникальности

        let mods = build.resources_by_kind(ResourceKind::Mod);
        let shaders = build.resources_by_kind(ResourceKind::Shader);
        let resourcepacks = build.resources_by_kind(ResourceKind::ResourcePack);
        let datapacks = build.resources_by_kind(ResourceKind::DataPack);

        let has_mods = !mods.is_empty();
        let has_shader = !shaders.is_empty();

        // В рамках домена разрешён только один активный шейдер
        let active_shaders = shaders.iter().filter(|s| s.is_enabled()).count();
        let shader_conflict = active_shaders > 1;

        // В рамках домена разрешён только один активный ресурс-пак верхнего уровня
        let active_resourcepacks =
            resourcepacks.iter().filter(|r| r.is_enabled()).count();
        let resourcepack_conflict = active_resourcepacks > 1;

        // Датапаки могут быть несколько, но не должны быть все отключены если есть моды
        let active_datapacks =
            datapacks.iter().filter(|d| d.is_enabled()).count();
        let datapack_conflict = has_mods && active_datapacks == 0 && !datapacks.is_empty();

        let report = BuildValidationReport {
            has_mods,
            has_shader,
            shader_conflict,
            resourcepack_conflict,
            datapack_conflict,
        };

        if !report.is_valid() {
            return Err(DomainError::ValidationError(
                "Build validation failed due to resource conflicts".into(),
            ));
        }

        Ok(report)
    }
}
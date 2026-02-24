use std::collections::HashMap;

use crate::core_domain::{DomainError, DomainResult, Id};
use super::{BuildResource, ResourceKind, BuildSummary, ensure_unique};

/// Состояние сборки Minecraft
#[derive(Debug, Clone)]
pub struct BuildState {
    name: String,
    resources: HashMap<String, BuildResource>,
}

impl BuildState {
    /// Создание новой сборки
    pub fn new(name: impl Into<String>) -> DomainResult<Self> {
        let name = name.into();

        if name.trim().is_empty() {
            return Err(DomainError::ValidationError(
                "Build name cannot be empty".into(),
            ));
        }

        Ok(Self {
            name,
            resources: HashMap::new(),
        })
    }

    /// Имя сборки
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Добавление ресурса
    pub fn add_resource(&mut self, resource: BuildResource) -> DomainResult<()> {
        let key = resource.id.value().to_string();

        if self.resources.contains_key(&key) {
            return Err(DomainError::ValidationError(format!(
                "Resource already exists: {}",
                key
            )));
        }

        self.resources.insert(key, resource);
        Ok(())
    }

    /// Удаление ресурса
    pub fn remove_resource(&mut self, id: &Id) -> DomainResult<()> {
        if self.resources.remove(id.value()).is_none() {
            return Err(DomainError::NotFound(format!(
                "Resource not found: {}",
                id.value()
            )));
        }

        Ok(())
    }

    /// Включить ресурс
    pub fn enable_resource(&mut self, id: &Id) -> DomainResult<()> {
        match self.resources.get_mut(id.value()) {
            Some(resource) => {
                resource.enable();
                Ok(())
            }
            None => Err(DomainError::NotFound(format!(
                "Resource not found: {}",
                id.value()
            ))),
        }
    }

    /// Отключить ресурс
    pub fn disable_resource(&mut self, id: &Id) -> DomainResult<()> {
        match self.resources.get_mut(id.value()) {
            Some(resource) => {
                resource.disable();
                Ok(())
            }
            None => Err(DomainError::NotFound(format!(
                "Resource not found: {}",
                id.value()
            ))),
        }
    }

    /// Получить ресурс
    pub fn get_resource(&self, id: &Id) -> Option<&BuildResource> {
        self.resources.get(id.value())
    }

    /// Получить все ресурсы
    pub fn all_resources(&self) -> Vec<&BuildResource> {
        self.resources.values().collect()
    }

    /// Получить ресурсы по типу
    pub fn resources_by_kind(&self, kind: ResourceKind) -> Vec<&BuildResource> {
        self.resources
            .values()
            .filter(|r| r.kind == kind)
            .collect()
    }

    /// Сводная статистика
    pub fn summary(&self) -> BuildSummary {
        let resources: Vec<BuildResource> =
            self.resources.values().cloned().collect();

        BuildSummary::from_resources(&resources)
    }

    /// Валидация целостности сборки
    pub fn validate(&self) -> DomainResult<()> {
        let resources: Vec<BuildResource> =
            self.resources.values().cloned().collect();

        ensure_unique(&resources)?;

        Ok(())
    }

    /// Полная очистка сборки
    pub fn clear(&mut self) {
        self.resources.clear();
    }

    /// Количество ресурсов
    pub fn len(&self) -> usize {
        self.resources.len()
    }

    /// Пустая ли сборка
    pub fn is_empty(&self) -> bool {
        self.resources.is_empty()
    }
}
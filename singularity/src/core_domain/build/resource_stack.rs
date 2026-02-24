use crate::core_domain::{DomainError, DomainResult, Id};
use super::{BuildState, ResourceKind, BuildResource};

/// Порядковая модель стека ресурсов.
/// Отражает порядок загрузки (нижний слой → верхний слой).
#[derive(Debug, Clone)]
pub struct ResourceStack {
    ordered: Vec<BuildResource>,
}

impl ResourceStack {
    /// Создать стек из состояния сборки
    pub fn from_build(build: &BuildState, kind: ResourceKind) -> Self {
        let mut resources: Vec<BuildResource> = build
            .resources_by_kind(kind)
            .into_iter()
            .filter(|r| r.is_enabled())
            .cloned()
            .collect();

        // По умолчанию порядок добавления определяет приоритет.
        // Можно расширить в будущем весами или приоритетами.
        resources.sort_by(|a, b| a.id.value().cmp(b.id.value()));

        Self { ordered: resources }
    }

    /// Получить текущий порядок
    pub fn ordered(&self) -> &[BuildResource] {
        &self.ordered
    }

    /// Переместить ресурс вверх (повышение приоритета)
    pub fn move_up(&mut self, id: &Id) -> DomainResult<()> {
        let index = self.index_of(id)?;
        if index == 0 {
            return Ok(());
        }
        self.ordered.swap(index, index - 1);
        Ok(())
    }

    /// Переместить ресурс вниз (понижение приоритета)
    pub fn move_down(&mut self, id: &Id) -> DomainResult<()> {
        let index = self.index_of(id)?;
        if index + 1 >= self.ordered.len() {
            return Ok(());
        }
        self.ordered.swap(index, index + 1);
        Ok(())
    }

    /// Установить ресурс в конкретную позицию
    pub fn set_position(&mut self, id: &Id, new_index: usize) -> DomainResult<()> {
        if new_index >= self.ordered.len() {
            return Err(DomainError::ValidationError(
                "Target index out of bounds".into(),
            ));
        }

        let current_index = self.index_of(id)?;
        let resource = self.ordered.remove(current_index);
        self.ordered.insert(new_index, resource);

        Ok(())
    }

    /// Найти индекс ресурса
    fn index_of(&self, id: &Id) -> DomainResult<usize> {
        self.ordered
            .iter()
            .position(|r| r.id == *id)
            .ok_or_else(|| {
                DomainError::NotFound(format!(
                    "Resource not found in stack: {}",
                    id.value()
                ))
            })
    }

    /// Проверка корректности стека
    pub fn validate(&self) -> DomainResult<()> {
        use std::collections::HashSet;

        let mut seen = HashSet::new();

        for resource in &self.ordered {
            if !seen.insert(resource.id.value().to_string()) {
                return Err(DomainError::ValidationError(format!(
                    "Duplicate resource in stack: {}",
                    resource.id.value()
                )));
            }
        }

        Ok(())
    }

    /// Количество ресурсов
    pub fn len(&self) -> usize {
        self.ordered.len()
    }

    /// Пуст ли стек
    pub fn is_empty(&self) -> bool {
        self.ordered.is_empty()
    }
}
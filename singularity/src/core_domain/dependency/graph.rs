use std::collections::{HashMap, HashSet};

use crate::core_domain::Id;
use super::{Dependency, DependencyError, DependencyKind, DependencyResult};

/// Узел графа зависимостей
#[derive(Debug, Clone)]
pub struct DependencyNode {
    pub id: Id,
    pub dependencies: Vec<Dependency>,
}

impl DependencyNode {
    pub fn new(id: Id) -> Self {
        Self {
            id,
            dependencies: Vec::new(),
        }
    }

    pub fn add_dependency(&mut self, dependency: Dependency) {
        self.dependencies.push(dependency);
    }
}

/// Ориентированный граф зависимостей
#[derive(Debug, Clone)]
pub struct DependencyGraph {
    nodes: HashMap<String, DependencyNode>,
}

impl DependencyGraph {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
        }
    }

    /// Добавление узла
    pub fn add_node(&mut self, id: Id) {
        self.nodes
            .entry(id.value().to_string())
            .or_insert_with(|| DependencyNode::new(id));
    }

    /// Добавление зависимости между узлами
    pub fn add_dependency(
        &mut self,
        source: &Id,
        dependency: Dependency,
    ) -> DependencyResult<()> {
        let source_key = source.value().to_string();

        let node = self
            .nodes
            .get_mut(&source_key)
            .ok_or_else(|| {
                DependencyError::MissingDependency(format!(
                    "Source node not found: {}",
                    source.value()
                ))
            })?;

        node.add_dependency(dependency);
        Ok(())
    }

    /// Проверка существования узла
    pub fn contains(&self, id: &Id) -> bool {
        self.nodes.contains_key(id.value())
    }

    /// Получить узел
    pub fn get_node(&self, id: &Id) -> Option<&DependencyNode> {
        self.nodes.get(id.value())
    }

    /// Обнаружение циклов
    pub fn detect_cycle(&self) -> DependencyResult<()> {
        let mut visited = HashSet::new();
        let mut recursion_stack = HashSet::new();

        for key in self.nodes.keys() {
            if self.detect_cycle_dfs(key, &mut visited, &mut recursion_stack)? {
                return Err(DependencyError::CycleDetected(format!(
                    "Cycle detected at node {}",
                    key
                )));
            }
        }

        Ok(())
    }

    fn detect_cycle_dfs(
        &self,
        node_key: &String,
        visited: &mut HashSet<String>,
        stack: &mut HashSet<String>,
    ) -> DependencyResult<bool> {
        if !visited.contains(node_key) {
            visited.insert(node_key.clone());
            stack.insert(node_key.clone());

            if let Some(node) = self.nodes.get(node_key) {
                for dep in &node.dependencies {
                    let target_key = dep.target.value().to_string();

                    if !visited.contains(&target_key)
                        && self.detect_cycle_dfs(
                        &target_key,
                        visited,
                        stack,
                    )?
                    {
                        return Ok(true);
                    } else if stack.contains(&target_key) {
                        return Ok(true);
                    }
                }
            }
        }

        stack.remove(node_key);
        Ok(false)
    }

    /// Топологическая сортировка
    pub fn topological_sort(&self) -> DependencyResult<Vec<Id>> {
        self.detect_cycle()?;

        let mut visited = HashSet::new();
        let mut stack = Vec::new();

        for key in self.nodes.keys() {
            if !visited.contains(key) {
                self.topological_sort_dfs(key, &mut visited, &mut stack)?;
            }
        }

        stack.reverse();
        Ok(stack)
    }

    fn topological_sort_dfs(
        &self,
        node_key: &String,
        visited: &mut HashSet<String>,
        stack: &mut Vec<Id>,
    ) -> DependencyResult<()> {
        visited.insert(node_key.clone());

        if let Some(node) = self.nodes.get(node_key) {
            for dep in &node.dependencies {
                let target_key = dep.target.value().to_string();
                if !visited.contains(&target_key) {
                    self.topological_sort_dfs(
                        &target_key,
                        visited,
                        stack,
                    )?;
                }
            }

            stack.push(node.id.clone());
        }

        Ok(())
    }

    /// Получить все узлы
    pub fn all_nodes(&self) -> Vec<&DependencyNode> {
        self.nodes.values().collect()
    }

    /// Количество узлов
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}
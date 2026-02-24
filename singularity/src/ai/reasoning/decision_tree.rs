#![forbid(unsafe_code)]

use crate::ai::analyzer::BuildAnalysis;
use crate::ai::reasoning::DecisionOutcome;

/// Узел дерева решений
#[derive(Debug, Clone)]
pub struct DecisionNode {
    pub condition: fn(&BuildAnalysis) -> bool,
    pub outcome: DecisionOutcome,
}

/// Дерево принятия решений AI
pub struct DecisionTree {
    nodes: Vec<DecisionNode>,
}

impl DecisionTree {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn add_node(
        mut self,
        condition: fn(&BuildAnalysis) -> bool,
        outcome: DecisionOutcome,
    ) -> Self {
        self.nodes.push(DecisionNode { condition, outcome });
        self
    }

    /// Выполнение дерева решений
    pub fn evaluate(&self, analysis: &BuildAnalysis) -> DecisionOutcome {
        for node in &self.nodes {
            if (node.condition)(analysis) {
                return node.outcome;
            }
        }

        DecisionOutcome::NoChange
    }
}

/// Стандартное дерево решений для лаунчера
impl Default for DecisionTree {
    fn default() -> Self {
        Self::new()
            .add_node(
                |a| a.bottleneck_memory,
                DecisionOutcome::OptimizeMemory,
            )
            .add_node(
                |a| a.bottleneck_gpu,
                DecisionOutcome::OptimizeGPU,
            )
            .add_node(
                |a| a.instability_risk > 70.0,
                DecisionOutcome::ReduceInstability,
            )
            .add_node(
                |a| a.hardware_tier as u8 >= 2,
                DecisionOutcome::MaxPerformance,
            )
    }
}
#![forbid(unsafe_code)]

pub mod action_plan;
pub mod decision_tree;

pub use action_plan::*;
pub use decision_tree::*;

/// Тип стратегического решения AI
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionOutcome {
    OptimizeMemory,
    OptimizeGPU,
    ReduceInstability,
    MaxPerformance,
    NoChange,
}
#![forbid(unsafe_code)]

use crate::ai::analyzer::BuildAnalysis;
use crate::ai::reasoning::DecisionOutcome;

/// Конкретное действие AI
#[derive(Debug, Clone)]
pub enum ActionStep {
    RemoveHighMemoryMods,
    RemoveHighGpuMods,
    RemoveUnstableMods,
    BoostPerformance,
    KeepConfiguration,
}

/// Финальный план действий
#[derive(Debug, Clone)]
pub struct ActionPlan {
    pub decision: DecisionOutcome,
    pub steps: Vec<ActionStep>,
}

impl ActionPlan {
    pub fn new(decision: DecisionOutcome) -> Self {
        Self {
            decision,
            steps: Vec::new(),
        }
    }

    pub fn add_step(&mut self, step: ActionStep) {
        self.steps.push(step);
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

/// Генератор ActionPlan
pub struct ActionPlanner;

impl ActionPlanner {
    pub fn build(analysis: &BuildAnalysis) -> ActionPlan {
        let mut plan;

        if analysis.bottleneck_memory {
            plan = ActionPlan::new(DecisionOutcome::OptimizeMemory);
            plan.add_step(ActionStep::RemoveHighMemoryMods);
        } else if analysis.bottleneck_gpu {
            plan = ActionPlan::new(DecisionOutcome::OptimizeGPU);
            plan.add_step(ActionStep::RemoveHighGpuMods);
        } else if analysis.instability_risk > 70.0 {
            plan = ActionPlan::new(DecisionOutcome::ReduceInstability);
            plan.add_step(ActionStep::RemoveUnstableMods);
        } else if analysis.hardware_tier as u8 >= 2 {
            plan = ActionPlan::new(DecisionOutcome::MaxPerformance);
            plan.add_step(ActionStep::BoostPerformance);
        } else {
            plan = ActionPlan::new(DecisionOutcome::NoChange);
            plan.add_step(ActionStep::KeepConfiguration);
        }

        plan
    }
}
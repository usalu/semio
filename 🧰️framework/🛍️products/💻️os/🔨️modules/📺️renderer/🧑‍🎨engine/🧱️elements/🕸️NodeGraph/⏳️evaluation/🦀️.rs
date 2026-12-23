//! ⏳️ The evaluation of a graph as its scene states it, the twin of `⏳️evaluation/🟦️.tsx`: the actions come from the scene's
//! capabilities, the counts from its node statuses. A scene that names no evaluation actions has none.

use serde_json::Value;

/// 🚦️ Whether values are being computed, were left after a cancellation, or are all there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphEvaluationPhase {
    Running,
    Cancelled,
    Idle,
}

/// 🧮️ How far the graph is computed and the actions that stop it or run it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphEvaluation {
    pub cancel: String,
    pub run: String,
    pub phase: GraphEvaluationPhase,
    pub done: usize,
    pub total: usize,
}

impl GraphEvaluation {
    /// 🎬️ The action the surface offers now: cancel while running, run again once cancelled, none when idle.
    pub fn action(&self) -> Option<&str> {
        match self.phase {
            GraphEvaluationPhase::Running => Some(&self.cancel),
            GraphEvaluationPhase::Cancelled => Some(&self.run),
            GraphEvaluationPhase::Idle => None,
        }
    }
}

/// 🧮️ Reads the evaluation out of one scene's `capabilitiesJson` and `statusJson`.
pub fn graph_evaluation(capabilities_json: Option<&str>, status_json: Option<&str>) -> Option<GraphEvaluation> {
    let capabilities: Value = serde_json::from_str(capabilities_json?).ok()?;
    let offered = capabilities.get("evaluation")?;
    let cancel = offered.get("cancel")?.as_str()?.to_string();
    let run = offered.get("run")?.as_str()?.to_string();
    let statuses: Value = status_json.and_then(|json| serde_json::from_str(json).ok()).unwrap_or(Value::Null);
    let statuses = statuses.as_object();
    let total = statuses.map_or(0, |entries| entries.len());
    let pending = statuses.map_or(0, |entries| entries.values().filter(|entry| matches!(entry.get("status").and_then(Value::as_str), Some("queued" | "computing"))).count());
    let phase = match (pending, offered.get("halted").and_then(Value::as_bool) == Some(true)) {
        (0, _) => GraphEvaluationPhase::Idle,
        (_, true) => GraphEvaluationPhase::Cancelled,
        (_, false) => GraphEvaluationPhase::Running,
    };
    Some(GraphEvaluation { cancel, run, phase, done: total - pending, total })
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/⏳️evaluation/🦀️.rs"]
mod tests;

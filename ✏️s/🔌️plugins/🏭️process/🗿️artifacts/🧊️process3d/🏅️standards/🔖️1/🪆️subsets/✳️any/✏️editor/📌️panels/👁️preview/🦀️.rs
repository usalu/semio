//! 👁️ Rule-outcome presentation shared by the catalogue rows, the inspector and the placement ghost: one verdict, one checklist, one set of unit-aware texts.
//! See the extension design contract: `🧬️schema/💡️inferences` evaluates, this node only presents.

use semio_s_artifact_process_process3d_inferences::{blocks, estimate_duration_seconds, evaluate_capability, format_unit_value, measure_for_capability, outcome_reason, parameter_range_outcomes, PlacementContext, RuleOutcome, ValidationContext};
use semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels;
use semio_s_artifact_process_process3d_model::snapshot::{Capability, Comparison, ParameterUnit, Pose, ProcessMeasure, RuleOperand, RuleSeverity, Stock, WorkingSolid};

//#region 🔖️Verdict
/// 🚦️ The verdict of a capability against the stock (and placement): usable, usable with a warning, or blocked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewState {
    Ok,
    Warning,
    Blocked,
}

impl PreviewState {
    /// 🏷️ The wire slug the scene renderer colours by.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warning => "warning",
            Self::Blocked => "blocked",
        }
    }
}

/// 🚦️ Blocked on any failed error, warning on any failed warning, else ok.
pub fn state_of(outcomes: &[RuleOutcome]) -> PreviewState {
    if blocks(outcomes) {
        PreviewState::Blocked
    } else if outcomes.iter().any(|outcome| !outcome.passed) {
        PreviewState::Warning
    } else {
        PreviewState::Ok
    }
}

/// 🔎️ A capability assessed once: its outcomes, verdict, positioned-free measure and duration estimate.
#[derive(Clone, Debug)]
pub struct CapabilityPreview {
    pub state: PreviewState,
    pub outcomes: Vec<RuleOutcome>,
    pub measure: ProcessMeasure,
    pub duration_seconds: f64,
}

/// 🔎️ Evaluates `capability` against `ctx` (stock, plus placement when known) and its parameter ranges; no stock context yields only the range outcomes.
pub fn assess(capability: &Capability, ctx: Option<&ValidationContext>) -> CapabilityPreview {
    let mut outcomes = ctx.map(|ctx| evaluate_capability(capability, ctx)).unwrap_or_default();
    outcomes.extend(parameter_range_outcomes(capability));
    let measure = measure_for_capability(capability, None);
    let duration_seconds = estimate_duration_seconds(capability, &measure);
    CapabilityPreview { state: state_of(&outcomes), outcomes, measure, duration_seconds }
}

/// 💬️ The localized reasons of the failed outcomes of one severity, `; `-joined.
pub fn reason(outcomes: &[RuleOutcome], severity: RuleSeverity, labels: &Process3dLabels) -> String {
    let failed: Vec<RuleOutcome> = outcomes.iter().filter(|outcome| !outcome.passed && outcome.severity == severity).cloned().collect();
    outcome_reason(&failed, labels.locale())
}

/// 💬️ The reason a state's status line shows: the failed errors when blocked, the failed warnings when warned, nothing when ok.
pub fn state_reason(state: PreviewState, outcomes: &[RuleOutcome], labels: &Process3dLabels) -> Option<String> {
    match state {
        PreviewState::Ok => None,
        PreviewState::Warning => Some(format!("{}: {}", labels.placement_warning.as_str(), reason(outcomes, RuleSeverity::Warning, labels))),
        PreviewState::Blocked => Some(format!("{}: {}", labels.placement_blocked.as_str(), reason(outcomes, RuleSeverity::Error, labels))),
    }
}
//#endregion 🔖️Verdict

//#region 🔖️Placement
/// 🧭️ Maps a world point into stock-local coordinates centred on the stock: the stock pose's translation removed, then its rotation inverted.
pub fn stock_local(pose: &Pose, world: [f64; 3]) -> [f64; 3] {
    let offset: [f64; 3] = std::array::from_fn(|axis| world[axis] - pose.position[axis]);
    let length = pose.axis.iter().map(|component| component * component).sum::<f64>().sqrt();
    if pose.angle == 0.0 || length == 0.0 || !length.is_finite() {
        return offset;
    }
    let axis: [f64; 3] = std::array::from_fn(|index| pose.axis[index] / length);
    let (sin, cos) = (-pose.angle).sin_cos();
    let dot = axis.iter().zip(offset).map(|(a, b)| a * b).sum::<f64>();
    let cross = [axis[1] * offset[2] - axis[2] * offset[1], axis[2] * offset[0] - axis[0] * offset[2], axis[0] * offset[1] - axis[1] * offset[0]];
    std::array::from_fn(|index| offset[index] * cos + cross[index] * sin + axis[index] * dot * (1.0 - cos))
}

/// 📍️ The stock context with the placement of a tool at world `position` on `stock`: its edge distance from the stock extent and the stock-local point.
pub fn placed_context(stock: &Stock, ctx: ValidationContext, position: [f64; 3]) -> ValidationContext {
    let extent = [ctx.stock_width, ctx.stock_depth, ctx.stock_height];
    ctx.with_placement(PlacementContext::at(extent, stock_local(&stock.pose, position)))
}
//#endregion 🔖️Placement

//#region 🔖️Checklist
/// ☑️ How one checklist line reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Ok,
    Warning,
    Error,
    Pending,
}

/// ☑️ One rule of a capability, ready to render.
#[derive(Clone, Debug, PartialEq)]
pub struct ChecklistLine {
    pub rule_id: String,
    pub kind: LineKind,
    pub text: String,
}

fn line_of(outcome: &RuleOutcome, labels: &Process3dLabels) -> ChecklistLine {
    let (kind, symbol, status) = match (outcome.passed, outcome.severity) {
        (true, _) => (LineKind::Ok, "✓", labels.rule_status_ok.as_str()),
        (false, RuleSeverity::Warning) => (LineKind::Warning, "⚠", labels.validation_warning.as_str()),
        (false, RuleSeverity::Error) => (LineKind::Error, "✕", labels.rule_status_error.as_str()),
    };
    let comparator = match outcome.comparison {
        Comparison::AtLeast => "≥",
        Comparison::AtMost => "≤",
    };
    let text = format!(
        "{symbol} {status}: {} ({} {comparator} {}, {} {})",
        outcome.message.resolve(labels.locale()),
        labels.rule_needs.as_str(),
        format_unit_value(outcome.required, outcome.unit),
        labels.rule_have.as_str(),
        format_unit_value(outcome.actual, outcome.unit)
    );
    ChecklistLine { rule_id: outcome.rule_id.clone(), kind, text }
}

fn reads_placement(operand: &RuleOperand) -> bool {
    matches!(operand, RuleOperand::Placement { .. })
}

/// 🔧️ The live range diagnostics of a capability's parameters: one error line per parameter outside `[min, max]`.
pub fn range_lines(capability: &Capability, labels: &Process3dLabels) -> Vec<ChecklistLine> {
    parameter_range_outcomes(capability).iter().map(|outcome| line_of(outcome, labels)).collect()
}

/// ☑️ One line per capability rule in rule order — a rule reading placement that has no outcome yet is `Pending` ("checked at placement") — followed by any failed parameter-range outcome.
pub fn checklist(capability: &Capability, outcomes: &[RuleOutcome], labels: &Process3dLabels) -> Vec<ChecklistLine> {
    let mut lines: Vec<ChecklistLine> = capability
        .rules
        .iter()
        .filter_map(|rule| match outcomes.iter().find(|outcome| outcome.rule_id == rule.id) {
            Some(outcome) => Some(line_of(outcome, labels)),
            None if reads_placement(&rule.left) || reads_placement(&rule.right) => Some(ChecklistLine {
                rule_id: rule.id.clone(),
                kind: LineKind::Pending,
                text: format!("… {}: {}", labels.rule_status_pending.as_str(), rule.message.resolve(labels.locale())),
            }),
            None => None,
        })
        .collect();
    lines.extend(outcomes.iter().filter(|outcome| !capability.rules.iter().any(|rule| rule.id == outcome.rule_id)).map(|outcome| line_of(outcome, labels)));
    lines
}
//#endregion 🔖️Checklist

//#region 🔖️Texts
/// ✂️ Clips `text` to the fixed UI text budget at a character boundary, marking the cut with an ellipsis.
pub fn fit(text: &str) -> String {
    const LIMIT: usize = 240;
    if text.len() <= LIMIT {
        return text.to_owned();
    }
    let mut end = LIMIT - '…'.len_utf8();
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &text[..end])
}

fn trimmed(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_owned() } else { text }
}

fn millimetres(metres: f64) -> String {
    trimmed(metres * 1000.0, 1)
}

/// ⏱️ A duration in seconds as `≈ 12 s`, `≈ 3 min 5 s` or `≈ 2 h 10 min`.
pub fn duration_text(seconds: f64) -> String {
    let whole = if seconds.is_finite() { seconds.max(0.0).round() as u64 } else { 0 };
    match whole {
        0..=59 => format!("≈ {whole} s"),
        60..=3599 => format!("≈ {} min {} s", whole / 60, whole % 60),
        _ => format!("≈ {} h {} min", whole / 3600, whole % 3600 / 60),
    }
}

fn solid_summary(solid: &WorkingSolid) -> Option<String> {
    match solid {
        WorkingSolid::Box { width, depth, height } => Some(format!("{} × {} × {} mm", millimetres(*width), millimetres(*depth), millimetres(*height))),
        WorkingSolid::Cylinder { radius, height } => Some(format!("Ø {} × {} mm", millimetres(radius * 2.0), millimetres(*height))),
        WorkingSolid::Sphere { radius } => Some(format!("Ø {} mm", millimetres(radius * 2.0))),
        _ => None,
    }
}

/// 📐️ The tool size in millimetres: box `w × d × h`, cylinder `Ø d × h`, sphere `Ø d`, bore `Ø d, depth`.
pub fn tool_summary(measure: &ProcessMeasure, labels: &Process3dLabels) -> String {
    match measure {
        ProcessMeasure::Cut { tool: solid, .. } | ProcessMeasure::Attach { component: solid, .. } => solid_summary(solid).unwrap_or_default(),
        ProcessMeasure::Drill { radius, depth, .. } => format!("Ø {} mm, {} {} mm", millimetres(radius * 2.0), labels.field_depth.as_str(), millimetres(*depth)),
    }
}

/// 📝️ The row description: catalog description, tool size and duration estimate.
pub fn description_text(capability: &Capability, preview: &CapabilityPreview, labels: &Process3dLabels) -> String {
    let mut parts = vec![capability.description.resolve(labels.locale()).to_owned()];
    parts.push(format!("{}: {}", labels.tool_field.as_str(), tool_summary(&preview.measure, labels)));
    parts.push(format!("{} {}", labels.duration_field.as_str(), duration_text(preview.duration_seconds)));
    parts.retain(|part| !part.is_empty());
    parts.join(" · ")
}

/// 🏷️ The unit suffix a parameter label carries: `mm`, `°`, `s`, the localized `count`, nothing for a ratio.
pub fn unit_suffix(unit: ParameterUnit, labels: &Process3dLabels) -> Option<&str> {
    match unit {
        ParameterUnit::Length => Some("mm"),
        ParameterUnit::Angle => Some("°"),
        ParameterUnit::Duration => Some("s"),
        ParameterUnit::Count => Some(labels.unit_count.as_str()),
        ParameterUnit::Ratio => None,
    }
}

/// 🔁️ The factor from the stored SI value to the displayed one: metres to millimetres, radians to degrees.
pub fn display_factor(unit: ParameterUnit) -> f64 {
    match unit {
        ParameterUnit::Length => 1000.0,
        ParameterUnit::Angle => 180.0 / std::f64::consts::PI,
        ParameterUnit::Count | ParameterUnit::Ratio | ParameterUnit::Duration => 1.0,
    }
}

/// 🔣️ The fraction digits a parameter's displayed value keeps.
pub fn display_precision(unit: ParameterUnit) -> u16 {
    match unit {
        ParameterUnit::Count => 0,
        ParameterUnit::Length | ParameterUnit::Angle | ParameterUnit::Duration => 1,
        ParameterUnit::Ratio => 2,
    }
}

/// 📏️ The `[min, max], step` range of a parameter in display units.
pub fn range_text(parameter: &semio_s_artifact_process_process3d_model::snapshot::CapabilityParameter, labels: &Process3dLabels) -> String {
    let show = |value: f64| format_unit_value(value, parameter.unit);
    format!("{} … {} ({} {})", show(parameter.min), show(parameter.max), labels.step_size_field.as_str(), show(parameter.step))
}

/// 🧲️ Clamps `value` into `[min, max]` and snaps it to `step` counted from `min`; a non-finite value falls back to `min`.
pub fn clamp_parameter(parameter: &semio_s_artifact_process_process3d_model::snapshot::CapabilityParameter, value: f64) -> f64 {
    if !value.is_finite() {
        return parameter.min;
    }
    let clamped = value.clamp(parameter.min, parameter.max);
    if parameter.step > 0.0 && parameter.step.is_finite() {
        let snapped = parameter.min + ((clamped - parameter.min) / parameter.step).round() * parameter.step;
        snapped.clamp(parameter.min, parameter.max)
    } else {
        clamped
    }
}
//#endregion 🔖️Texts

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

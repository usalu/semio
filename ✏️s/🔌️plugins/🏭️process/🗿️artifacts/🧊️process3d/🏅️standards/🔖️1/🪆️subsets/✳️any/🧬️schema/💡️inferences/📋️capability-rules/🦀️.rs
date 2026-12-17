//! 📋️ Workshop capability resolution, rule validation and placement metrics.
#[path = "../📦bounds/🦀️.rs"]
pub mod bounds;

use bounds::point_in_pose;
use semio_s_artifact_process_process3d_machine_planning::{
    angle_grinder, biscuit_joiner, chain_bar, circular, cold_saw, curing_compound, dado,
    diamond_wire, floor_saw, forstner_bore, hollow_chisel_mortiser, horizontal_band,
    pillar_counterbore, planer, plunge_groove, pocket_jig, sliding_miter, table_rip, wall_chaser, wall_saw,
};
use semio_s_artifact_process_process3d_model::snapshot::{
    Capability, CatalogText, Comparison, MeasureRecipe, ParameterUnit, Pose, RuleOperand, RuleSeverity,
    StockQuantity, Workshop, WorkshopMachine, parameter_of, parameter_value,
};
use semio_ui_locale::Locale;

/// 🔎️ One workshop machine's capability, by id — the resolution target for `AddStep`'s
/// `(machine_id, capability_id)` and for re-validating a step's `StepOrigin` provenance.
pub fn find_capability<'a>(workshop: &'a Workshop, machine_id: &str, capability_id: &str) -> Option<(&'a WorkshopMachine, &'a Capability)> {
    let machine = workshop.machines.iter().find(|machine| machine.id == machine_id)?;
    let capability = machine.capabilities.iter().find(|capability| capability.id == capability_id)?;
    Some((machine, capability))
}

/// 📍️ Where a step sits on the stock, for rules that read placement-derived quantities.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacementContext {
    pub edge_distance: f64,
}

impl PlacementContext {
    /// 📍️ The placement of a tool at `local_position` (stock-local coordinates centered on the stock) on a stock of `extent`.
    pub fn at(extent: [f64; 3], local_position: [f64; 3]) -> Self {
        Self { edge_distance: edge_distance(extent, local_position) }
    }
}

/// 📐️ The stock dimensions, and optionally the placement, a capability rule is checked against.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValidationContext {
    pub stock_width: f64,
    pub stock_depth: f64,
    pub stock_height: f64,
    pub placement: Option<PlacementContext>,
}

impl ValidationContext {
    pub fn with_placement(self, placement: PlacementContext) -> Self {
        Self { placement: Some(placement), ..self }
    }

    /// 📍️ Applies a tool position in the posed stock's local coordinate frame.
    pub fn with_world_placement(self, stock_pose: &Pose, position: [f64; 3]) -> Self {
        let extent = [self.stock_width, self.stock_depth, self.stock_height];
        self.with_placement(PlacementContext::at(extent, point_in_pose(position, stock_pose)))
    }
}

/// 🪚️ Resolves the installed limits against the blank actually fed through the table.
pub fn dado_rule_context(plan: &dado::DadoPlan) -> ValidationContext {
    selected_stock_rule_context(plan.stock_bounds())
}

/// 📐️ Evaluates installed saw rules against the certified selected timber.
pub fn plunge_rule_context(plan: &plunge_groove::PlungePlan) -> ValidationContext {
    selected_stock_rule_context(plan.stock_bounds())
}


/// 🧱️ Applies the installed square-cut rules to the original certified metal bar.
pub fn horizontal_band_rule_context(plan: &horizontal_band::MetalBandsawPlan) -> ValidationContext {
    let [minimum,maximum]=[plan.pieces[0][0],plan.pieces[1][1]];
    selected_stock_rule_context([minimum,maximum])
}

/// 📏️ Applies installed chain-saw rules to the complete certified input section.
pub fn chain_crosscut_rule_context(plan: &chain_bar::ChainPlan) -> ValidationContext {
    selected_stock_rule_context([plan.pieces[0][0],plan.pieces[1][1]])
}

/// 📏️ Applies installed diamond-wire ratings to the certified blank.
pub fn diamond_wire_rule_context(plan: &diamond_wire::DiamondWirePlan) -> ValidationContext {
    selected_stock_rule_context([plan.pieces[0][0], plan.pieces[1][1]])
}

/// 📏️ Applies installed cold-saw rules to the complete certified input section.
pub fn cold_saw_rule_context(plan: &cold_saw::ColdSawPlan) -> ValidationContext {
    selected_stock_rule_context([plan.pieces[0][0],plan.pieces[1][1]])
}

/// 📏️ Applies installed rip rules to the complete certified input section.
pub fn table_rip_rule_context(plan: &table_rip::RipPlan) -> ValidationContext {
    selected_stock_rule_context([plan.pieces[0][0],plan.pieces[1][1]])
}

/// 📏️ Applies installed circular-saw ratings to the selected timber.
pub fn circular_crosscut_rule_context(plan: &circular::CircularPlan) -> ValidationContext {
    selected_stock_rule_context(plan.stock_bounds())
}

/// 📏️ Applies ratings to the entire selected certified timber section.
pub fn sliding_miter_rule_context(plan:&sliding_miter::MiterPlan)->ValidationContext{
 let lo=plan.sections[0][0];let hi=plan.sections[1][2];
 selected_stock_rule_context([[lo[0],lo[1],plan.z[0]],[hi[0],hi[1],plan.z[1]]])
}

/// 📏️ Applies installed drum-planer ratings to the stock being fed.
pub fn drum_planer_rule_context(plan: &planer::PlanerPlan) -> ValidationContext {
    selected_stock_rule_context(plan.stock_bounds())
}

/// 📏️ Applies installed orbital-sander ratings to the selected timber.
pub fn orbital_sand_rule_context(bounds:[[f64;3];2])->ValidationContext {selected_stock_rule_context(bounds)}

/// 📏 Applies the jig limits to the certified blank and its top-face perimeter.
pub fn pocket_jig_rule_context(plan: &pocket_jig::PocketJigPlan) -> ValidationContext {
    let [minimum, maximum] = plan.timber;
    let edge_distance = (0..2).map(|axis| (plan.entry[axis] - minimum[axis]).min(maximum[axis] - plan.entry[axis]))
        .fold(f64::INFINITY, f64::min);
    selected_stock_rule_context(plan.timber).with_placement(PlacementContext { edge_distance })
}

/// 📏️ Applies ratings to the entire selected panel.
pub fn wall_saw_panel_rule_context(plan:&wall_saw::WallSawPlan)->ValidationContext{
 selected_stock_rule_context([plan.pieces[0][0],plan.pieces[1][1]])
}
/// 💎️ Applies the installed cutter rating to the selected concrete member.
/// 🧱️ Evaluates ratings against the certified concrete panel.
pub fn wall_chaser_rule_context(plan:&wall_chaser::ChaserPlan)->ValidationContext{selected_stock_rule_context(plan.stock)}

/// 🧴️ Supplies the certified panel dimensions for installed catalogue rules.
pub fn curing_compound_rule_context(plan: &curing_compound::SprayPlan) -> ValidationContext {
    let [minimum, maximum] = plan.stock;
    let extent = std::array::from_fn(|axis| maximum[axis] - minimum[axis]);
    let center = plan.start;
    let local = [center[0] - (minimum[0] + maximum[0]) * 0.5,
        center[1] - (minimum[1] + maximum[1]) * 0.5, extent[2] * 0.5];
    selected_stock_rule_context(plan.stock).with_placement(PlacementContext::at(extent, local))
}

/// 📏️ Applies installed ratings to the selected slab.
pub fn floor_saw_rule_context(plan:&floor_saw::FloorSawPlan)->ValidationContext{selected_stock_rule_context([plan.pieces[0][0],plan.pieces[1][1]])}
/// 🌘️ Evaluates authored rules against the retained timber and the admitted edge datum.
pub fn biscuit_joiner_rule_context(plan:&biscuit_joiner::Plan)->ValidationContext {
    let [min,max]=plan.stock;
    let extent=std::array::from_fn(|i|max[i]-min[i]);
    let local=std::array::from_fn(|i|plan.datum[i]-(min[i]+max[i])*0.5);
    selected_stock_rule_context(plan.stock).with_placement(PlacementContext::at(extent,local))
}

/// 📐️ Evaluates rules against the certified counterbore stock and station.
pub fn pillar_counterbore_rule_context(plan:&pillar_counterbore::Plan,station:[f64;3])->ValidationContext {let [min,max]=plan.stock;let extent=std::array::from_fn(|i|max[i]-min[i]);let local=std::array::from_fn(|i|station[i]-(min[i]+max[i])*0.5);selected_stock_rule_context(plan.stock).with_placement(PlacementContext::at(extent,local))}

/// 📐️ Evaluates rules against the certified mortise blank and datum.
pub fn hollow_chisel_mortise_rule_context(plan:&hollow_chisel_mortiser::MortisePlan,datum:[f64;3])->ValidationContext {let [min,max]=plan.stock;let extent=std::array::from_fn(|i|max[i]-min[i]);let local=std::array::from_fn(|i|datum[i]-(min[i]+max[i])*0.5);selected_stock_rule_context(plan.stock).with_placement(PlacementContext::at(extent,local))}

/// 🪚️ Evaluates edge and stock rules against the certified selected member.
pub fn forstner_bore_rule_context(plan:&forstner_bore::Plan)->ValidationContext {
 let min=plan.stock.min;let max=plan.stock.max;let extent=std::array::from_fn(|i|max[i]-min[i]);let local=std::array::from_fn(|i|plan.entry[i]-(min[i]+max[i])*0.5);selected_stock_rule_context([min,max]).with_placement(PlacementContext::at(extent,local))
}

pub fn diamond_power_rule_context(bounds:[[f64;3];2])->ValidationContext {selected_stock_rule_context(bounds)}

/// ⚙️ Evaluates cutter rules against the selected certified steel stock.
pub fn angle_grinder_rule_context(plan:&angle_grinder::GrinderPlan)->ValidationContext {selected_stock_rule_context([plan.pieces[0][0],plan.pieces[1][1]])}

fn selected_stock_rule_context([min,max]:[[f64;3];2]) -> ValidationContext {
    let [stock_width,stock_depth,stock_height] = std::array::from_fn(|axis| max[axis]-min[axis]);
    ValidationContext { stock_width,stock_depth,stock_height,placement:None }
}

/// ✅️ The verdict of one capability rule (or one out-of-range parameter): whether it held, the measured `actual` value against the `required` bound, in `unit`, with the catalog's localized `message`.
#[derive(Clone, Debug, PartialEq)]
pub struct RuleOutcome {
    pub rule_id: String,
    pub severity: RuleSeverity,
    pub passed: bool,
    pub has_comparison: bool,
    pub actual: f64,
    pub required: f64,
    pub comparison: Comparison,
    pub unit: ParameterUnit,
    pub message: CatalogText,
}





fn quantity_value(ctx: &ValidationContext, quantity: StockQuantity) -> f64 {
    match quantity {
        StockQuantity::Width => ctx.stock_width,
        StockQuantity::Depth => ctx.stock_depth,
        StockQuantity::Height => ctx.stock_height,
        StockQuantity::MaxDimension => ctx.stock_width.max(ctx.stock_depth).max(ctx.stock_height),
        StockQuantity::MinDimension => ctx.stock_width.min(ctx.stock_depth).min(ctx.stock_height),
    }
}

fn operand_value(capability: &Capability, ctx: &ValidationContext, operand: &RuleOperand) -> Option<Option<f64>> {
    match operand {
        RuleOperand::Stock { quantity } => Some(Some(quantity_value(ctx, *quantity))),
        RuleOperand::Parameter { id } => Some(parameter_value(capability, id)),
        RuleOperand::Placement { .. } => ctx.placement.map(|placement| Some(placement.edge_distance)),
        RuleOperand::Constant { value } => Some(Some(*value)),
    }
}

fn operand_unit(capability: &Capability, operand: &RuleOperand) -> Option<ParameterUnit> {
    match operand {
        RuleOperand::Stock { .. } | RuleOperand::Placement { .. } => Some(ParameterUnit::Length),
        RuleOperand::Parameter { id } => parameter_of(capability, id).map(|parameter| parameter.unit),
        RuleOperand::Constant { .. } => None,
    }
}

/// ✅️ Evaluates every rule of a capability against the stock (and placement) in `ctx`, one outcome per rule: `left >= factor * right + margin` for at-least, `left <= factor * right - margin` for at-most. Rules reading placement are omitted while `ctx.placement` is `None`; a rule naming an unknown parameter yields a failed error outcome.
pub fn evaluate_capability(capability: &Capability, ctx: &ValidationContext) -> Vec<RuleOutcome> {
    capability
        .rules
        .iter()
        .filter_map(|rule| {
            let left = operand_value(capability, ctx, &rule.left)?;
            let right = operand_value(capability, ctx, &rule.right)?;
            let unit = operand_unit(capability, &rule.left).or_else(|| operand_unit(capability, &rule.right)).unwrap_or(ParameterUnit::Ratio);
            let base = RuleOutcome { rule_id: rule.id.clone(), severity: rule.severity, passed: false, has_comparison: false, actual: 0.0, required: 0.0, comparison: rule.comparison, unit, message: rule.message.clone() };
            let (Some(left), Some(right)) = (left, right) else {
                return Some(RuleOutcome { severity: RuleSeverity::Error, ..base });
            };
            let (required, passed) = match rule.comparison {
                Comparison::AtLeast => {
                    let required = rule.factor * right + rule.margin;
                    (required, left >= required)
                }
                Comparison::AtMost => {
                    let required = rule.factor * right - rule.margin;
                    (required, left <= required)
                }
            };
            Some(RuleOutcome { passed, has_comparison: left.is_finite() && required.is_finite(), actual: left, required, ..base })
        })
        .collect()
}

/// 🔧️ Rejects missing or ambiguous tool parameter bindings, invalid units and dimensions, and values outside the declared range.
pub fn parameter_range_outcomes(capability: &Capability) -> Vec<RuleOutcome> {
    let binding_errors = capability.recipe.parameter_requirements().into_iter().filter_map(|(id, unit)| {
        let mut matches = capability.parameters.iter().filter(|parameter| parameter.id == id);
        let message = match (matches.next(), matches.next()) {
            (None, _) => CatalogText::new(format!("Tool parameter {id} is missing"), format!("Werkzeugparameter {id} fehlt")),
            (_, Some(_)) => CatalogText::new(format!("Tool parameter {id} is defined more than once"), format!("Werkzeugparameter {id} ist mehrfach definiert")),
            (Some(parameter), None) if parameter.unit != unit => CatalogText::new(format!("Tool parameter {id} has the wrong unit"), format!("Werkzeugparameter {id} hat die falsche Einheit")),
            (Some(parameter), None) if unit == ParameterUnit::Length && parameter.value.is_finite() && parameter.value <= 0.0 && parameter.value >= parameter.min => {
                CatalogText::new(format!("Tool dimension {id} must be positive"), format!("Werkzeugabmessung {id} muss positiv sein"))
            }
            _ => return None,
        };
        Some(RuleOutcome { rule_id: id.into(), severity: RuleSeverity::Error, passed: false, has_comparison: false, actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit, message })
    });
    let range_errors = capability
        .parameters
        .iter()
        .filter_map(|parameter| {
            let valid_bounds = parameter.min.is_finite() && parameter.max.is_finite() && parameter.min <= parameter.max;
            let valid_step = parameter.step.is_finite() && parameter.step > 0.0;
            let (comparison, required, has_comparison, message) = if !valid_bounds || !valid_step {
                (Comparison::AtLeast, 0.0, false, CatalogText::new(format!("{} has invalid limits", parameter.label.en), format!("{} hat ungültige Grenzen", parameter.label.de)))
            } else if parameter.unit == ParameterUnit::Count && parameter.value.fract() != 0.0 {
                (Comparison::AtLeast, 0.0, false, CatalogText::new(format!("{} must be a whole number", parameter.label.en), format!("{} muss ganzzahlig sein", parameter.label.de)))
            } else {
                let (comparison, required) = if !parameter.value.is_finite() || parameter.value < parameter.min {
                    (Comparison::AtLeast, parameter.min)
                } else if parameter.value > parameter.max {
                    (Comparison::AtMost, parameter.max)
                } else {
                    return None;
                };
                (comparison, required, parameter.value.is_finite(), CatalogText::new(format!("{} is out of range", parameter.label.en), format!("{} liegt außerhalb des Bereichs", parameter.label.de)))
            };
            Some(RuleOutcome { rule_id: parameter.id.clone(), severity: RuleSeverity::Error, passed: false, has_comparison, actual: parameter.value, required, comparison, unit: parameter.unit, message })
        });
    let geometry_error = if let MeasureRecipe::CountersinkCut { bore, cutter, depth, angle } = &capability.recipe {
        match (parameter_value(capability, bore), parameter_value(capability, cutter), parameter_value(capability, depth), parameter_value(capability, angle)) {
            (Some(bore), Some(cutter), Some(depth), Some(angle)) if [bore, cutter, depth, angle].into_iter().all(f64::is_finite) => {
                let top = bore + 2.0 * depth * (angle / 2.0).tan();
                if bore <= 0.0 || cutter <= 0.0 || depth <= 0.0 || angle <= 0.0 || angle >= std::f64::consts::PI || !top.is_finite() || top > cutter {
                    Some(RuleOutcome { rule_id: "countersinkGeometry".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false, actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length, message: CatalogText::new("Countersink geometry exceeds the cutter or has invalid dimensions", "Die Senkgeometrie überschreitet den Senker oder hat ungültige Abmessungen") })
                } else { None }
            }
            _ => None,
        }
    } else { None };
    let bore_unverified = matches!(&capability.recipe, MeasureRecipe::CountersinkCut { .. }).then(|| RuleOutcome { rule_id: "countersinkBoreProof".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false, actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length, message: CatalogText::new("Countersinking is unavailable until the open bore can be verified.", "Das Senken ist erst nach Prüfung der offenen Bohrung verfügbar.") });
    binding_errors.chain(range_errors).chain(geometry_error).chain(bore_unverified).collect()
}

/// 🚫️ Whether any outcome is a failed error — the verdict that blocks placement and the step command.
pub fn blocks(outcomes: &[RuleOutcome]) -> bool {
    outcomes.iter().any(|outcome| !outcome.passed && outcome.severity == RuleSeverity::Error)
}

/// 📏️ Formats `value` (SI: meters, radians, seconds) in the display unit of `unit`: millimeters, degrees, a plain trimmed ratio, an integer count, seconds.
pub fn format_unit_value(value: f64, unit: ParameterUnit) -> String {
    let trimmed = |value: f64, decimals: usize| {
        let text = format!("{value:.decimals$}");
        if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_owned() } else { text }
    };
    match unit {
        ParameterUnit::Length => format!("{:.0}mm", value * 1000.0),
        ParameterUnit::Angle => format!("{:.0}°", value.to_degrees()),
        ParameterUnit::Ratio => trimmed(value, 2),
        ParameterUnit::Count => format!("{value:.0}"),
        ParameterUnit::Duration => format!("{}s", trimmed(value, 1)),
        ParameterUnit::Speed => format!("{}m/s", trimmed(value, 2)),
        ParameterUnit::Frequency => format!("{}Hz", trimmed(value, 2)),
        ParameterUnit::Pressure => format!("{}Pa", trimmed(value, 2)),
        ParameterUnit::Force => format!("{}N", trimmed(value, 2)),
        ParameterUnit::Mass => format!("{}kg", trimmed(value, 2)),
        ParameterUnit::VolumeFlow => format!("{}mL/s", trimmed(value * 1.0e6, 2)),
    }
}

/// 💬️ The localized, `; `-joined reasons of the failed outcomes: the catalog message with the required bound against the actual value in the outcome's unit.
pub fn outcome_reason(outcomes: &[RuleOutcome], locale: Locale) -> String {
    outcomes
        .iter()
        .filter(|outcome| !outcome.passed)
        .map(|outcome| {
            if !outcome.has_comparison {
                return outcome.message.resolve(locale).to_owned();
            }
            let comparator = match outcome.comparison {
                Comparison::AtLeast => "≥",
                Comparison::AtMost => "≤",
            };
            let (needs, have) = match locale {
                Locale::En => ("needs", "have"),
                Locale::De => ("benötigt", "vorhanden"),
            };
            format!("{} ({needs} {comparator} {}, {have} {})", outcome.message.resolve(locale), format_unit_value(outcome.required, outcome.unit), format_unit_value(outcome.actual, outcome.unit))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// 📍️ The smallest horizontal distance from `local_position` to the stock's side faces, in stock-local coordinates centered on the stock; negative outside.
pub fn edge_distance(extent: [f64; 3], local_position: [f64; 3]) -> f64 {
    (extent[0] / 2.0 - local_position[0].abs()).min(extent[1] / 2.0 - local_position[1].abs())
}

/// 🪛️ Evaluates rules against the certified piloted timber.
pub fn wood_screw_gun_rule_context(plan:&semio_s_artifact_process_process3d_machine_planning::wood_screw_gun::Plan,datum:[f64;3])->ValidationContext {let [min,max]=plan.stock;let extent=std::array::from_fn(|i|max[i]-min[i]);let local=std::array::from_fn(|i|datum[i]-(min[i]+max[i])*0.5);selected_stock_rule_context(plan.stock).with_placement(PlacementContext::at(extent,local))}


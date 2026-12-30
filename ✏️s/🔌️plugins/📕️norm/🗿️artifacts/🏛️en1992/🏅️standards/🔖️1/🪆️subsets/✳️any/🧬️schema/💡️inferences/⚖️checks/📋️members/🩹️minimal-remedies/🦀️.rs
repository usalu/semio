//! 🩹️ Minimal remedies: one click writes the smallest value of one typed member field that makes a failing check pass, found by re-evaluating the member (never a safety factor guess). See [`super`] and EN 1992-1-1 §6, §7 and §5.10.

use super::*;

const EXPANSIONS: usize = 7;
const MAX_BISECTIONS: usize = 24;
const JOINT_SCALES: [f64; 4] = [1.25, 1.5, 2.0, 3.0];

/// ⏱️ Most candidate members one single-field search evaluates: seven expansions, at most [`MAX_BISECTIONS`] bisections and the final snapped value.
#[cfg(test)]
pub(crate) const SEARCH_BOUND: usize = EXPANSIONS + MAX_BISECTIONS + 1;

/// ⏱️ Steps of [`effort`] all remedy searches of one member may take together, about half a second; each failing check gets an equal share of what the checks before it left, so no check can starve another. Cached candidates cost nothing. A search that runs out of steps says so.
pub(crate) const REMEDY_EFFORT: u64 = 70_000_000;

/// 🚧️ Factors by which every planned field is moved together before pairs of fields are tried; more than eight times a dimension, a count or a diameter is another design.
const TOGETHER_SCALES: [f64; 4] = [1.5, 2.0, 3.0, 8.0];

/// 🧭 Which way a field moves to make the check pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    Raise,
    Lower,
}

/// 🔧 A typed member field a remedy may write; each has a set-field rule of the mutation crate.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Field {
    Height,
    Width,
    LayerCount(String),
    LayerDiameter(String),
    StirrupSpacing,
    StirrupDiameter,
    PunchingAsw,
    PrestressForce,
    BucklingLength,
    BearingWidth,
    StudRowSpacingRadial(String),
    StudRowDiameter(String),
}

impl Field {
    pub(super) fn get(&self, m: &RcMember) -> Option<f64> {
        match self {
            Field::Height => Some(m.height),
            Field::Width => Some(m.width),
            Field::LayerCount(id) => m.longitudinal.iter().find(|x| &x.id == id).map(|x| x.count as f64),
            Field::LayerDiameter(id) => m.longitudinal.iter().find(|x| &x.id == id).map(|x| x.diameter),
            Field::StirrupSpacing => m.stirrups.as_ref().map(|s| s.spacing),
            Field::StirrupDiameter => m.stirrups.as_ref().map(|s| s.diameter),
            Field::PunchingAsw => m.punching.as_ref().map(|p| p.asw),
            Field::PrestressForce => m.prestress.as_ref().map(|p| p.force),
            Field::BucklingLength => Some(m.buckling_length),
            Field::BearingWidth => Some(m.bearing_width),
            Field::StudRowSpacingRadial(id) => m.stud_rows.iter().find(|x| &x.id == id).map(|x| x.spacing_radial),
            Field::StudRowDiameter(id) => m.stud_rows.iter().find(|x| &x.id == id).map(|x| x.diameter),
        }
    }

    pub(super) fn set(&self, m: &mut RcMember, v: f64) {
        match self {
            Field::Height => m.height = v,
            Field::Width => m.width = v,
            Field::LayerCount(id) => m.longitudinal.iter_mut().filter(|x| &x.id == id).for_each(|x| x.count = v.round().max(0.0) as u32),
            Field::LayerDiameter(id) => m.longitudinal.iter_mut().filter(|x| &x.id == id).for_each(|x| x.diameter = v),
            Field::StirrupSpacing => m.stirrups.iter_mut().for_each(|s| s.spacing = v),
            Field::StirrupDiameter => m.stirrups.iter_mut().for_each(|s| s.diameter = v),
            Field::PunchingAsw => m.punching.iter_mut().for_each(|p| p.asw = v),
            Field::PrestressForce => m.prestress.iter_mut().for_each(|p| p.force = v),
            Field::BucklingLength => m.buckling_length = v,
            Field::BearingWidth => m.bearing_width = v,
            Field::StudRowSpacingRadial(id) => m.stud_rows.iter_mut().filter(|x| &x.id == id).for_each(|x| x.spacing_radial = v),
            Field::StudRowDiameter(id) => m.stud_rows.iter_mut().filter(|x| &x.id == id).for_each(|x| x.diameter = v),
        }
    }

    fn path(&self, member: &str) -> String {
        match self {
            Field::Height => member_path(member, "height"),
            Field::Width => member_path(member, "width"),
            Field::LayerCount(id) => layer_path(member, id, "count"),
            Field::LayerDiameter(id) => layer_path(member, id, "diameter"),
            Field::StirrupSpacing => member_path(member, "stirrups.spacing"),
            Field::StirrupDiameter => member_path(member, "stirrups.diameter"),
            Field::PunchingAsw => member_path(member, "punching.asw"),
            Field::PrestressForce => member_path(member, "prestress.force"),
            Field::BucklingLength => member_path(member, "bucklingLength"),
            Field::BearingWidth => member_path(member, "bearingWidth"),
            Field::StudRowSpacingRadial(id) => member_path(member, &format!("studRows[id={id}].spacingRadial")),
            Field::StudRowDiameter(id) => member_path(member, &format!("studRows[id={id}].diameter")),
        }
    }

    fn quantity(&self, v: f64) -> Quantity {
        match self {
            Field::LayerCount(_) => Quantity::new(QuantityKind::Dimensionless, v),
            Field::PunchingAsw => area_m2(v),
            Field::PrestressForce => force_n(v),
            _ => length_m(v),
        }
    }

    fn step(&self) -> f64 {
        match self {
            Field::LayerCount(_) => 1.0,
            Field::PunchingAsw => 1.0e-6,
            Field::PrestressForce => 1.0e3,
            _ => 1.0e-3,
        }
    }

    fn name(&self) -> (&'static str, &'static str) {
        match self {
            Field::Height => ("section height", "Querschnittshöhe"),
            Field::Width => ("section width", "Querschnittsbreite"),
            Field::LayerCount(_) => ("bar count", "Stabanzahl"),
            Field::LayerDiameter(_) => ("bar diameter", "Stabdurchmesser"),
            Field::StirrupSpacing => ("stirrup spacing", "Bügelabstand"),
            Field::StirrupDiameter => ("stirrup diameter", "Bügeldurchmesser"),
            Field::PunchingAsw => ("punching reinforcement", "Durchstanzbewehrung"),
            Field::PrestressForce => ("prestressing force", "Vorspannkraft"),
            Field::BucklingLength => ("buckling length", "Knicklänge"),
            Field::BearingWidth => ("bearing plate width", "Auflagerplattenbreite"),
            Field::StudRowSpacingRadial(_) => ("stud row radial spacing", "Dübelreihe radialer Abstand"),
            Field::StudRowDiameter(_) => ("stud diameter", "Dübeldurchmesser"),
        }
    }

    fn display(&self, v: f64) -> String {
        match self {
            Field::LayerCount(_) => format!("{v:.0}"),
            Field::PunchingAsw => format!("{:.0} mm²", v * 1.0e6),
            Field::PrestressForce => format!("{:.0} kN", v / 1.0e3),
            _ => format!("{:.0} mm", v * 1.0e3),
        }
    }
}

fn tension_layer(member: &RcMember) -> Option<String> {
    member.longitudinal.iter().find(|x| x.position == semio_s_artifact_norm_en1992_model::BarPosition::Bottom || x.position == semio_s_artifact_norm_en1992_model::BarPosition::Tension).or_else(|| member.longitudinal.first()).map(|x| x.id.clone())
}

fn compression_layer(member: &RcMember) -> Option<String> {
    member.longitudinal.iter().find(|x| x.position == semio_s_artifact_norm_en1992_model::BarPosition::Top || x.position == semio_s_artifact_norm_en1992_model::BarPosition::Compression).map(|x| x.id.clone())
}

/// 🔩 Id of the active stud row with the smallest diameter, whose area the punching resistance reads.
fn weakest_row(member: &RcMember) -> Option<String> {
    member.stud_rows.iter().filter(|r| r.count > 0 && r.diameter > 0.0).min_by(|a, b| a.diameter.total_cmp(&b.diameter)).map(|r| r.id.clone())
}

/// 🔩 Id of the active stud row whose outermost stud reaches farthest, whose reach plus k d must cover the outer control perimeter u_out.
fn longest_row(member: &RcMember) -> Option<String> {
    member.stud_rows.iter().filter(|r| r.count > 0 && r.diameter > 0.0).max_by(|a, b| (a.spacing_first + f64::from(a.count - 1) * a.spacing_radial).total_cmp(&(b.spacing_first + f64::from(b.count - 1) * b.spacing_radial))).map(|r| r.id.clone())
}

/// 🔩 Id of the active stud row with the widest radial spacing, `None` without a row of two or more studs.
fn widest_row(member: &RcMember) -> Option<String> {
    member.stud_rows.iter().filter(|r| r.count > 1 && r.diameter > 0.0).max_by(|a, b| a.spacing_radial.total_cmp(&b.spacing_radial)).map(|r| r.id.clone())
}

/// 📋 The fields that can repair a check, by check id, in the order a designer would try them.
pub(super) fn plan(id: &str, member: &RcMember) -> Vec<(Field, Direction)> {
    use Direction::{Lower, Raise};
    let layer = tension_layer(member).unwrap_or_default();
    let (count, diameter) = (Field::LayerCount(layer.clone()), Field::LayerDiameter(layer.clone()));
    let has = |prefix: &str| id.starts_with(prefix);
    if (has("en1992.6.4.") || has("en1992.9.4.3.studs.")) && member.punching.as_ref().is_some_and(|p| p.column_position == semio_s_artifact_norm_en1992_model::ColumnPosition::WallEnd) {
        return Vec::new();
    }
    if has("en1992.6.1.flexure.") || has("en1992.7.2.") {
        vec![(count, Raise), (diameter, Raise)]
    } else if has("en1992.6.3.torsion-longitudinal-compression.") {
        compression_layer(member).map(|top| vec![(Field::LayerCount(top.clone()), Raise), (Field::LayerDiameter(top), Raise)]).unwrap_or_default()
    } else if has("en1992.6.3.torsion-longitudinal.") {
        vec![(count, Raise), (diameter, Raise)]
    } else if has("en1992.6.5.strut.") || has("en1992.6.5.node-") {
        vec![(Field::BearingWidth, Raise), (Field::Width, Raise), (Field::Height, Raise)]
    } else if has("en1992.6.2.shear.") || has("en1992.6.3.") {
        vec![(Field::StirrupSpacing, Lower), (Field::StirrupDiameter, Raise)]
    } else if has("en1992.6.4.punching") {
        match weakest_row(member) {
            Some(ring) => vec![(Field::StudRowDiameter(ring), Raise)],
            None => vec![(Field::PunchingAsw, Raise)],
        }
    } else if has("en1992.6.4.uout.") {
        longest_row(member).map(|ring| vec![(Field::StudRowSpacingRadial(ring), Raise)]).unwrap_or_default()
    } else if has("en1992.9.4.3.studs.") {
        widest_row(member).map(|ring| vec![(Field::StudRowSpacingRadial(ring), Lower)]).unwrap_or_default()
    } else if has("en1992.7.3.crack.") || has("en1992-3.crack.") || has("en1992.9.minas.") || has("en1992.6.5.tie.") {
        vec![(count, Raise), (diameter, Raise)]
    } else if has("en1992.9.maxas.") {
        vec![(count, Lower), (diameter, Lower)]
    } else if has("en1992.7.4.deflection.") {
        vec![(Field::Height, Raise)]
    } else if has("en1992.5.8.slender.") || has("en1992.5.8.biaxial.") {
        vec![(Field::Height, Raise), (Field::Width, Raise), (Field::BucklingLength, Lower)]
    } else if has("en1992.1-2.nm.") || has("en1992.1-2.zone.") {
        vec![(Field::Height, Raise), (Field::Width, Raise)]
    } else if has("en1992.5.10.prestress.") {
        vec![(Field::PrestressForce, Lower)]
    } else if let Some(layer) = id.strip_prefix(&format!("en1992.8.4.anchorage.{}.", member.id)) {
        vec![(Field::LayerDiameter(layer.to_string()), Lower)]
    } else {
        Vec::new()
    }
}

/// 🔥️ Step of a side in m in the remedy of a fire check: every try solves a new temperature field, so the search moves in whole centimetres.
const FIRE_STEP: f64 = 0.01;

/// 🔥️ Most neighbouring steps a fire remedy moves by after the search on the coarse mesh, see [`confirmed`].
const FIRE_CORRECTIONS: usize = 3;

/// 🧮 Candidate evaluations of one member, each with only the group of checks that is asked for and with the design effects of the member, which no planned field changes. They are cached by the written field values, so the checks of a group share the results, and stop at the `allowance` of [`effort`] steps of the check that is being solved.
struct Solver<'a> {
    doc: &'a En1992Snapshot,
    member: &'a RcMember,
    effects: Vec<DesignEffects>,
    cache: std::cell::RefCell<std::collections::HashMap<Moves, std::collections::HashMap<String, bool>>>,
    allowance: std::cell::Cell<u64>,
    stopped: std::cell::Cell<bool>,
}

/// 🗝️ The written field values of one candidate, whether it is evaluated for a fire check and on which mesh.
type Moves = (Vec<(String, u64)>, bool, fire_field::Mesh);

impl<'a> Solver<'a> {
    fn new(doc: &'a En1992Snapshot, member: &'a RcMember) -> Self {
        Self { doc, member, effects: combine_member_actions(member, &doc.action_factors()), cache: Default::default(), allowance: Default::default(), stopped: Default::default() }
    }

    /// ⏱️ Runs `solve` for one check with `allowance` steps and returns its value with the steps it took, which exceed the allowance by at most one candidate.
    fn within<T>(&self, allowance: u64, solve: impl FnOnce() -> T) -> (T, u64) {
        self.allowance.set(allowance);
        self.stopped.set(false);
        effort::measured(solve)
    }

    fn passes(&self, id: &str, moves: &[(&Field, f64)], mesh: fire_field::Mesh) -> bool {
        let fire = is_fire(id);
        let key = (moves.iter().map(|(field, value)| (field.path(&self.member.id), value.to_bits())).collect::<Vec<_>>(), fire, mesh);
        if let Some(hit) = self.cache.borrow().get(&key).and_then(|statuses| statuses.get(id).copied()) {
            return hit;
        }
        if self.allowance.get() == 0 {
            self.stopped.set(true);
            return false;
        }
        let mut candidate = self.member.clone();
        moves.iter().for_each(|(field, value)| field.set(&mut candidate, *value));
        if !fire {
            candidate.fire = None;
        }
        let (mut found, steps) = effort::measured(|| -> std::collections::HashMap<String, bool> {
            evaluate_member_for(self.doc, &candidate, &Scope { wanted: Some(id), effects: Some(&self.effects), mesh }).into_iter().map(|r| (r.id, r.status != CheckStatus::Fail && !(r.evidence_only && r.status == CheckStatus::UnverifiedBasis))).collect()
        });
        self.allowance.set(self.allowance.get().saturating_sub(steps));
        let hit = *found.entry(id.to_string()).or_insert(false);
        self.cache.borrow_mut().entry(key).or_default().extend(found);
        hit
    }

    /// 🎯 The smallest value (largest for [`Direction::Lower`]) of `field` that makes check `id` pass with the `fixed` fields already written; `None` when no value within reach and allowance does.
    fn minimal(&self, id: &str, field: &Field, direction: Direction, fixed: &[(&Field, f64)]) -> Option<f64> {
        let with = |value: f64, mesh: fire_field::Mesh| {
            let mut moves = fixed.to_vec();
            moves.push((field, value));
            self.passes(id, &moves, mesh)
        };
        let (current, discrete) = (field.get(self.member)?, matches!(field, Field::LayerCount(_)));
        if !is_fire(id) {
            return search(current, field.step(), discrete, direction, |value| with(value, fire_field::Mesh::Checked));
        }
        let near = search(current, FIRE_STEP, discrete, direction, |value| with(value, fire_field::Mesh::Search))?;
        confirmed(near, current, direction, |value| with(value, fire_field::Mesh::Checked))
    }

    /// 🚧️ Whether the largest sensible changes help: every planned field moved together by one of [`TOGETHER_SCALES`]. Where none does, the check asks for another design and no pair of fields is tried.
    fn within_reach(&self, id: &str, planned: &[(Field, Direction)]) -> bool {
        let mesh = if is_fire(id) { fire_field::Mesh::Search } else { fire_field::Mesh::Checked };
        TOGETHER_SCALES.iter().any(|scale| {
            let moves: Vec<(&Field, f64)> = planned.iter().filter_map(|(field, direction)| Some((field, scale_on_grid(field, field.get(self.member)?, *scale, *direction)))).collect();
            self.passes(id, &moves, mesh)
        })
    }

    /// 🤝 Two fields written together: the secondary one is moved by growing scales in its direction, the primary one is solved for each until the check passes.
    fn joint(&self, id: &str, planned: &[(Field, Direction)]) -> Option<Vec<(Field, Direction, f64)>> {
        if planned.len() < 2 || !self.within_reach(id, planned) {
            return None;
        }
        planned.iter().enumerate().find_map(|(first, (primary, primary_direction))| {
            planned.iter().enumerate().filter(|(second, _)| *second != first).find_map(|(_, (secondary, secondary_direction))| {
                let current = secondary.get(self.member)?;
                JOINT_SCALES.iter().find_map(|scale| {
                    let target = scale_on_grid(secondary, current, *scale, *secondary_direction);
                    let moved = (target - current).abs() > secondary.step() * 0.5;
                    let value = moved.then(|| self.minimal(id, primary, *primary_direction, &[(secondary, target)])).flatten()?;
                    Some(vec![(primary.clone(), *primary_direction, value), (secondary.clone(), *secondary_direction, target)])
                })
            })
        })
    }
}

fn is_fire(id: &str) -> bool {
    id.starts_with("en1992.1-2.")
}

/// 🔥️ The value next to `near` on the grid of [`FIRE_STEP`] that `passes` on the checked mesh: moved on while it fails, moved back while the value before it passes too, at most [`FIRE_CORRECTIONS`] times; `None` when no value that near passes.
fn confirmed(near: f64, current: f64, direction: Direction, passes: impl Fn(f64) -> bool) -> Option<f64> {
    let onward = if direction == Direction::Raise { FIRE_STEP } else { -FIRE_STEP };
    let at = |moves: f64| near + moves * onward;
    if !passes(near) {
        return (1..=FIRE_CORRECTIONS).map(|moves| at(moves as f64)).find(|value| *value > 0.0 && passes(*value));
    }
    let back = (1..=FIRE_CORRECTIONS).map(|moves| at(-(moves as f64))).take_while(|value| (*value - current) * onward > 0.0 && passes(*value)).last();
    Some(back.unwrap_or(near))
}

/// 📏 `current` moved by `scale` in `direction` and snapped outward to the field grid (whole bars for counts).
fn scale_on_grid(field: &Field, current: f64, scale: f64, direction: Direction) -> f64 {
    let step = field.step();
    let raw = match direction {
        Direction::Raise => current * scale,
        Direction::Lower => current / scale,
    };
    let snapped = match direction {
        Direction::Raise => (raw / step - 1.0e-9).ceil() * step,
        Direction::Lower => (raw / step + 1.0e-9).floor() * step,
    };
    if matches!(field, Field::LayerCount(_)) && snapped == current {
        match direction {
            Direction::Raise => current + 1.0,
            Direction::Lower => current - 1.0,
        }
    } else {
        snapped.max(step)
    }
}

/// 🔎️ The smallest value (largest for [`Direction::Lower`]) reachable from `current` on the grid `step` for which `passes` holds, found by doubling the move per try (at most seven tries, a reach of 128 times) and bisecting the last interval; `None` when nothing within reach passes. Integer fields (`discrete`) move in whole steps.
pub(crate) fn search(current: f64, step: f64, discrete: bool, direction: Direction, passes: impl Fn(f64) -> bool) -> Option<f64> {
    let next = |v: f64| match (direction, discrete) {
        (Direction::Raise, true) => (v * 2.0).ceil().max(v + 1.0),
        (Direction::Raise, false) => v * 2.0,
        (Direction::Lower, true) => (v / 2.0).floor().min(v - 1.0),
        (Direction::Lower, false) => v / 2.0,
    };
    let (mut fail, mut pass) = (current, current);
    let mut found = false;
    for _ in 0..EXPANSIONS {
        fail = pass;
        pass = next(pass);
        if pass <= step * 0.5 || (discrete && pass < 1.0) {
            return None;
        }
        if passes(pass) {
            found = true;
            break;
        }
    }
    if !found {
        return None;
    }
    for _ in 0..MAX_BISECTIONS {
        if (pass - fail).abs() <= step {
            break;
        }
        let mid = if discrete { ((fail + pass) / 2.0).floor() } else { (fail + pass) / 2.0 };
        if mid == fail || mid == pass {
            break;
        }
        if passes(mid) {
            pass = mid;
        } else {
            fail = mid;
        }
    }
    let snapped = match direction {
        Direction::Raise => (pass / step - 1.0e-9).ceil() * step,
        Direction::Lower => (pass / step + 1.0e-9).floor() * step,
    };
    Some(if snapped > 0.0 && passes(snapped) { snapped } else { pass })
}

fn remedy_of(doc: &En1992Snapshot, member: &RcMember, id: &str, field: &Field, direction: Direction, value: f64, stopped: bool) -> Option<Remedy> {
    let current = field.get(member)?;
    let (en, de) = field.name();
    let target = member_ref(doc, member, &field.path(&member.id));
    let (from, to) = (field.display(current), field.display(value));
    let (least_en, least_de) = match (stopped, is_fire(id)) {
        (true, _) => ("a value that passes", "ein Wert, der"),
        (false, true) => ("the smallest value in steps of 10 mm that passes", "der kleinste Wert in Schritten von 10 mm, der"),
        (false, false) if direction == Direction::Lower => ("the largest value that passes", "der größte Wert, der"),
        (false, false) => ("the smallest value that passes", "der kleinste Wert, der"),
    };
    let action = |verb_en: &str, verb_de: &str| l(&format!("{verb_en} the {en} of {} from {from} to {to}, {least_en} {id}.", member.id), &format!("{de} von {} von {from} {verb_de} {to}, {least_de} {id} erfüllt.", member.id));
    Some(match direction {
        Direction::Raise => Remedy::at_least(target, field.quantity(current), field.quantity(value), action("Raise", "auf mindestens")),
        Direction::Lower => Remedy::at_most(target, field.quantity(current), field.quantity(value), action("Lower", "auf höchstens")),
    })
}

/// 🔔 The "no single change suffices" advisory: a notice without a write that names the governing fields in English and German.
fn notice_of(member: &RcMember, result: &CheckResult, planned: &[(Field, Direction)], stopped: bool) -> Remedy {
    let names: Vec<(&str, &str)> = planned.iter().map(|(field, _)| field.name()).collect();
    let (en, de) = (names.iter().map(|n| n.0).collect::<Vec<_>>().join(", "), names.iter().map(|n| n.1).collect::<Vec<_>>().join(", "));
    let governing = if planned.is_empty() { l("the inputs of this check", "die Eingaben dieser Prüfung") } else { l(&en, &de) };
    let action = if stopped {
        l(&format!("The search for a value that passes {} ended at its limit of effort without one: revise {} of {}, or check the size and the unit of the entered numbers.", result.id, governing.en, member.id), &format!("Die Suche nach einem Wert, der {} erfüllt, endete an ihrer Aufwandsgrenze ohne Ergebnis: {} von {} überarbeiten oder Größe und Einheit der eingegebenen Zahlen prüfen.", result.id, governing.de, member.id))
    } else {
        l(&format!("No single change suffices for {}: revise {} of {} together or rethink the design.", result.id, governing.en, member.id), &format!("Keine einzelne Änderung genügt für {}: {} von {} gemeinsam überarbeiten oder den Entwurf überdenken.", result.id, governing.de, member.id))
    };
    Remedy::advisory(result.subject.clone(), action)
}

/// 🩹️ Adds the minimal one-click remedy of every planned field to every failing check (a remedy that already targets the same field is replaced); when no single field passes, the planned fields are written together as a joint remedy (every `options` entry names the paths that belong together); when even that fails, a typed notice names the governing fields. Every failing check leaves with an applicable remedy or a notice.
pub(crate) fn attach_minimal_remedies(doc: &En1992Snapshot, member: &RcMember, results: &mut [CheckResult]) {
    let failing: Vec<usize> = results.iter().enumerate().filter(|(_, r)| r.status == CheckStatus::Fail && !r.evidence_only).map(|(index, _)| index).collect();
    if failing.is_empty() {
        return;
    }
    let (solved, _) = record_ndp_reads(|| {
        let solver = Solver::new(doc, member);
        let mut left = REMEDY_EFFORT;
        failing
            .iter()
            .enumerate()
            .map(|(turn, index)| {
                let (merged, steps) = solver.within(left / (failing.len() - turn) as u64, || remedies_of(&solver, &results[*index]));
                left = left.saturating_sub(steps);
                (*index, merged)
            })
            .collect::<Vec<_>>()
    });
    for (index, remedies) in solved {
        results[index].remedies = remedies;
    }
}

/// 🩹️ The remedies of one failing check, see [`attach_minimal_remedies`].
fn remedies_of(solver: &Solver<'_>, r: &CheckResult) -> Vec<Remedy> {
    let (doc, member) = (solver.doc, solver.member);
    let planned = plan(&r.id, member);
    let single: Vec<Remedy> = planned
        .iter()
        .filter_map(|(field, direction)| solver.minimal(&r.id, field, *direction, &[]).and_then(|value| remedy_of(doc, member, &r.id, field, *direction, value, solver.stopped.get())))
        .collect();
    let mut merged: Vec<Remedy> = r.remedies.iter().filter(|old| !single.iter().any(|new| new.target.path == old.target.path)).cloned().collect();
    merged.extend(single);
    if merged.iter().any(|x| x.applicable) {
        return merged;
    }
    match solver.joint(&r.id, &planned) {
        Some(together) => {
            let paths: Vec<String> = together.iter().map(|(field, _, _)| field.path(&member.id)).collect();
            merged.retain(|old| !paths.contains(&old.target.path));
            merged.extend(together.iter().filter_map(|(field, direction, value)| {
                let mut remedy = remedy_of(doc, member, &r.id, field, *direction, *value, solver.stopped.get())?;
                remedy.options = paths.clone();
                let others = |language: fn((&'static str, &'static str)) -> &'static str| together.iter().filter(|(other, ..)| other != field).map(|(other, ..)| language(other.name())).collect::<Vec<_>>().join(", ");
                remedy.action = l(&format!("{} Written together with: {}.", remedy.action.en, others(|name| name.0)), &format!("{} Gemeinsam zu schreiben mit: {}.", remedy.action.de, others(|name| name.1)));
                Some(remedy)
            }));
        }
        None => merged.push(notice_of(member, r, &planned, solver.stopped.get())),
    }
    merged
}

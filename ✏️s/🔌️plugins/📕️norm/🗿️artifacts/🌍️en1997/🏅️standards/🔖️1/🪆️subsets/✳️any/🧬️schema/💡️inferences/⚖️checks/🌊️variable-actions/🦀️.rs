//! 🌊️ Combination of the variable actions of a footing load case, a pile or an uplift case (EN 1990 6.4.3.2 eq. 6.10 and 6.5.3 eq. 6.14b): every action leads once at its full value, the others accompany it with ψ0, relieving parts are left out. In an accidental situation the accidental action leading beside ψ0-values is an upper bound of eq. 6.11b, whose ψ1 and ψ2 never exceed ψ0.

use super::*;
use semio_s_artifact_norm_en1997_model::{Pile, PileVariableAction, UpliftCase, UpliftVariableAction, VariableAction, VariableActionCategory};

/// 🌊️ The effects of one variable action on the foundation base with its combination value ψ0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VariableShare {
    pub vertical: f64,
    pub horizontal: f64,
    pub moment: f64,
    pub horizontal_l: f64,
    pub moment_l: f64,
    pub psi_0: f64,
}

/// 🌊️ The variable actions of a load case with the ψ0 of their category in the annex.
pub fn variable_shares(lc: &FoundationLoadCase, annex: AnnexChoice) -> Vec<VariableShare> {
    lc.variable_actions
        .iter()
        .map(|action| VariableShare { vertical: action.vertical, horizontal: action.horizontal, moment: action.moment, horizontal_l: action.horizontal_lengthwise.unwrap_or(0.0), moment_l: action.moment_lengthwise.unwrap_or(0.0), psi_0: semio_s_plugin_norm_compliance::ndp_number(action.category.psi_0_entry(), annex) })
        .collect()
}

/// 🏷️ One row of a list of variable actions, on a footing, a pile or an uplift case.
pub trait VariableRow {
    fn category(&self) -> VariableActionCategory;
    fn acts(&self) -> bool;
}

impl VariableRow for VariableAction {
    fn category(&self) -> VariableActionCategory {
        self.category
    }
    fn acts(&self) -> bool {
        [Some(self.vertical), Some(self.horizontal), Some(self.moment), self.horizontal_lengthwise, self.moment_lengthwise].into_iter().flatten().any(|effect| effect != 0.0)
    }
}

impl VariableRow for PileVariableAction {
    fn category(&self) -> VariableActionCategory {
        self.category
    }
    fn acts(&self) -> bool {
        self.compression != 0.0 || self.tension != 0.0
    }
}

impl VariableRow for UpliftVariableAction {
    fn category(&self) -> VariableActionCategory {
        self.category
    }
    fn acts(&self) -> bool {
        self.destabilizing != 0.0
    }
}

/// 🔑️ The ψ0 registry entries that enter the combinations of these actions; one action on its own is never reduced and reads none.
pub fn accompanying_rows<R: VariableRow>(rows: &[R]) -> Vec<&'static str> {
    let acting: Vec<&'static str> = rows.iter().filter(|row| row.acts()).map(|row| row.category().psi_0_entry()).collect();
    if acting.len() < 2 {
        return Vec::new();
    }
    acting.iter().enumerate().filter(|(at, entry)| !acting[..*at].contains(entry)).map(|(_, entry)| *entry).collect()
}

/// 🔑️ The ψ0 registry entries that enter the combinations of a load case.
pub fn accompanying_entries(lc: &FoundationLoadCase) -> Vec<&'static str> {
    accompanying_rows(&lc.variable_actions)
}

/// 🧩️ The signed effect of every action with its ψ0 in the annex; ψ0 is read only when more than one action acts.
pub fn action_parts<R: VariableRow>(rows: &[R], annex: AnnexChoice, effect: impl Fn(&R) -> f64) -> Vec<(f64, f64)> {
    let accompanied = rows.iter().filter(|row| row.acts()).count() > 1;
    rows.iter().map(|row| (effect(row), if accompanied { semio_s_plugin_norm_compliance::ndp_number(row.category().psi_0_entry(), annex) } else { 1.0 })).collect()
}

/// 📈️ The largest combination of `(effect, ψ0)` parts: each part leads once in full, every other adverse part has its ψ0; never below zero.
pub fn leading_combination(parts: &[(f64, f64)]) -> f64 {
    let accompanying: f64 = parts.iter().map(|(value, psi)| psi * value.max(0.0)).sum();
    parts.iter().map(|(value, psi)| accompanying + (1.0 - psi) * value.max(0.0)).fold(0.0, f64::max)
}

/// 📈️ The largest combined variable effect of a load case in the positive direction of `effect`; see [`leading_combination`].
pub fn combined_variable(shares: &[VariableShare], effect: impl Fn(&VariableShare) -> f64) -> f64 {
    leading_combination(&shares.iter().map(|share| (effect(share), share.psi_0)).collect::<Vec<_>>())
}

/// 🪵️ The largest combined variable `effect` on the head of a pile.
pub fn pile_variable(pile: &Pile, annex: AnnexChoice, effect: impl Fn(&PileVariableAction) -> f64) -> f64 {
    leading_combination(&action_parts(&pile.variable_actions, annex, effect))
}

/// 🪵️ Largest design compression and tension of a pile in one design situation; a negative action of one kind acts as the other.
pub fn pile_axial_actions(p: &AnnexParams, pile: &Pile, annex: AnnexChoice) -> (f64, f64) {
    let compression = design_maximum(p, pile.compression_permanent, pile_variable(pile, annex, |a| a.compression)).max(design_maximum(p, -pile.tension_permanent, pile_variable(pile, annex, |a| -a.tension)));
    let tension = design_maximum(p, pile.tension_permanent, pile_variable(pile, annex, |a| a.tension)).max(design_maximum(p, -pile.compression_permanent, pile_variable(pile, annex, |a| -a.compression)));
    (compression.max(0.0), tension.max(0.0))
}

/// 💧️ The largest combined variable uplift force of an uplift case.
pub fn uplift_variable(uplift: &UpliftCase, annex: AnnexChoice) -> f64 {
    leading_combination(&action_parts(&uplift.variable_actions, annex, |a| a.destabilizing))
}

fn undominated(points: Vec<(f64, f64)>, side: (f64, f64)) -> Vec<(f64, f64)> {
    let directed = |p: &(f64, f64)| (side.0 * p.0, side.1 * p.1);
    let mut front: Vec<(f64, f64)> = Vec::new();
    for point in points {
        let (x, y) = directed(&point);
        if front.iter().map(directed).any(|(a, b)| a >= x && b >= y) {
            continue;
        }
        front.retain(|kept| {
            let (a, b) = directed(kept);
            !(x >= a && y >= b)
        });
        front.push(point);
    }
    front
}

/// ↕️ The smallest and the largest combined variable effect `(relieving, adverse)` with the action `lead` leading, each action present or absent.
pub fn led_range(shares: &[VariableShare], lead: usize, effect: impl Fn(&VariableShare) -> f64) -> (f64, f64) {
    shares.iter().enumerate().fold((0.0, 0.0), |(low, high), (at, share)| {
        let value = if at == lead { effect(share) } else { share.psi_0 * effect(share) };
        (low + value.min(0.0), high + value.max(0.0))
    })
}

/// 🧭️ The combined horizontal force and moment `(H, M)` with the action `lead` leading and every action present or absent, one factor for both effects. Only those combinations stay that no other one reaches or exceeds in both effects, for each pair of directions.
pub fn variable_pairs(shares: &[VariableShare], lead: usize) -> Vec<(f64, f64)> {
    let mut pairs: Vec<(f64, f64)> = Vec::new();
    for side in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let front = shares.iter().enumerate().fold(vec![(0.0, 0.0)], |mut front, (at, share)| {
            let factor = if at == lead { 1.0 } else { share.psi_0 };
            let joined: Vec<(f64, f64)> = front.iter().map(|(h, m)| (h + factor * share.horizontal, m + factor * share.moment)).collect();
            front.extend(joined);
            undominated(front, side)
        });
        for pair in front {
            if !pairs.contains(&pair) {
                pairs.push(pair);
            }
        }
    }
    pairs
}

/// 🧭️ The combined `[H_B, M_B, H_L, M_L]` with the action `lead` leading, one factor for the four effects of an action; see [`variable_pairs`]. Without loads along the length these are the pairs across the width.
pub fn variable_effects(shares: &[VariableShare], lead: usize) -> Vec<[f64; 4]> {
    if shares.iter().all(|share| share.horizontal_l == 0.0 && share.moment_l == 0.0) {
        return variable_pairs(shares, lead).into_iter().map(|(h, m)| [h, m, 0.0, 0.0]).collect();
    }
    let mut effects: Vec<[f64; 4]> = Vec::new();
    for signs in 0..16_u32 {
        let side = [0, 1, 2, 3].map(|axis| if signs >> axis & 1 == 0 { 1.0 } else { -1.0 });
        let reaches = |a: &[f64; 4], b: &[f64; 4]| (0..4).all(|axis| side[axis] * a[axis] >= side[axis] * b[axis]);
        let front = shares.iter().enumerate().fold(vec![[0.0; 4]], |front, (at, share)| {
            let factor = if at == lead { 1.0 } else { share.psi_0 };
            let own = [share.horizontal, share.moment, share.horizontal_l, share.moment_l];
            let joined: Vec<[f64; 4]> = front.iter().map(|effect| [0, 1, 2, 3].map(|axis| effect[axis] + factor * own[axis])).collect();
            let mut kept: Vec<[f64; 4]> = Vec::new();
            for effect in front.into_iter().chain(joined) {
                if !kept.iter().any(|other| reaches(other, &effect)) {
                    kept.retain(|other| !reaches(&effect, other));
                    kept.push(effect);
                }
            }
            kept
        });
        for effect in front {
            if !effects.contains(&effect) {
                effects.push(effect);
            }
        }
    }
    effects
}

/// 🎚️ The largest value the part `index` may take so that [`leading_combination`] stays within `limit`; `None` when the other parts exceed the limit without it.
pub fn admissible_part(parts: &[(f64, f64)], index: usize, limit: f64) -> Option<f64> {
    let (_, own_psi) = *parts.get(index)?;
    let others: Vec<(f64, f64)> = parts.iter().enumerate().filter(|(at, _)| *at != index).map(|(_, (value, psi))| (value.max(0.0), *psi)).collect();
    let accompanying: f64 = others.iter().map(|(value, psi)| value * psi).sum();
    let mut bound = limit - accompanying;
    for (value, psi) in &others {
        let room = limit - (accompanying + (1.0 - psi) * value);
        if room < 0.0 {
            return None;
        }
        if own_psi > 0.0 {
            bound = bound.min(room / own_psi);
        }
    }
    (bound >= 0.0).then_some(bound)
}

/// 🎚️ The largest value the action `index` of a load case may take in the direction of `effect`; see [`admissible_part`].
pub fn admissible_share(shares: &[VariableShare], index: usize, limit: f64, effect: impl Fn(&VariableShare) -> f64) -> Option<f64> {
    admissible_part(&shares.iter().map(|share| (effect(share), share.psi_0)).collect::<Vec<_>>(), index, limit)
}

/// 🏋️ The characteristic resultants of a load case with signed effects: the permanent actions with every variable action leading once and the others present with ψ0.
pub fn characteristic_resultants(lc: &FoundationLoadCase, annex: AnnexChoice) -> Vec<FootingActions> {
    let shares = variable_shares(lc, annex);
    let permanent = FootingActions { v: lc.vertical_permanent, h: lc.horizontal_permanent, m: lc.moment_permanent, hl: lc.horizontal_permanent_lengthwise.unwrap_or(0.0), ml: lc.moment_permanent_lengthwise.unwrap_or(0.0) };
    if shares.is_empty() {
        return vec![permanent];
    }
    (0..shares.len())
        .map(|lead| {
            shares.iter().enumerate().fold(permanent, |sum, (at, share)| {
                let factor = if at == lead { 1.0 } else { share.psi_0 };
                FootingActions { v: sum.v + factor * share.vertical, h: sum.h + factor * share.horizontal, m: sum.m + factor * share.moment, hl: sum.hl + factor * share.horizontal_l, ml: sum.ml + factor * share.moment_l }
            })
        })
        .collect()
}

/// 🎯️ The characteristic resultant of a load case with the largest eccentricity, the one the pictures show.
pub fn governing_resultant(lc: &FoundationLoadCase, annex: AnnexChoice) -> FootingActions {
    let eccentricity = |a: &FootingActions| if a.v.abs() < 1.0 { 0.0 } else { (a.m / a.v).abs() };
    characteristic_resultants(lc, annex)
        .into_iter()
        .reduce(|worst, next| if eccentricity(&next) > eccentricity(&worst) { next } else { worst })
        .unwrap_or(FootingActions::NONE)
}

/// 📐️ Characteristic serviceability pressure of a footing: the largest vertical load of its load cases in the characteristic combination over the base area.
pub fn service_pressure(footing: &SpreadFoundation, annex: AnnexChoice) -> f64 {
    let area = (footing.width * footing.length).max(1e-9);
    footing.load_cases.iter().map(|lc| (lc.vertical_permanent + combined_variable(&variable_shares(lc, annex), |share| share.vertical)) / area).fold(0.0, f64::max)
}

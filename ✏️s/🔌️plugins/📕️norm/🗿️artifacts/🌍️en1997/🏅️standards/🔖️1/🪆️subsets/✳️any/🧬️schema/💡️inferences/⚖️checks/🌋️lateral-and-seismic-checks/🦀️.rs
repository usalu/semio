//! 🌋️ Lateral pile and seismic wall verifications of the snapshot entities: the transversely loaded pile on a Winkler foundation (PILE-04) with its buckling interface (PILE-07, EN 1997-1 §7.7, §7.8) and the pseudo-static Mononobe-Okabe thrust on a retaining wall (RW-08, EN 1998-5 §7.3) with the seismic sliding of the base. Each reference is one catalogue case of the entity; the lateral and seismic checks are the judges, with remedies on the snapshot fields.

use super::*;
use crate::catalogue::{earth_pressure as ep, evaluate_outcomes, evaluate_standalone, outcomes_to_results, piles, Mode, Outcome, R};
use crate::geo_entities::{case, retarget};
use semio_s_artifact_norm_en1997_model::{Pile, RetainingWall};
use semio_s_plugin_norm_mechanics::geotechnics::earth_pressure::{critical_wedge, thrust, Acceleration, Interface, Side, Thrust, Water};

const LATERAL_LIMIT_ID: &str = "ndp.en1997.7.7.lateral-deflection-limit";
const SEISMIC_SLIDING_ID: &str = "ndp.en1997.9.seismic.gamma-sliding";

/// 📏️ Deflection limit of the pile head [m]: the registry entry for the annex (own assumption 10 mm; EN 1997-1 7.7.4 states no limit and 2.4.9 has it set for each design); a missing value refuses the check (`NdpGap`), it never defaults.
pub fn lateral_deflection_limit(annex: AnnexChoice) -> f64 {
    semio_s_plugin_norm_compliance::ndp_number(LATERAL_LIMIT_ID, annex)
}

/// 🌋 Partial factor on the seismic base sliding resistance: the registry entry for the annex (1.0, unverified, EN 1998-5 §3.1 leaves the seismic γ_M and γ_R to the National Annex); a missing value refuses the check (`NdpGap`), it never defaults.
pub fn seismic_sliding_factor(annex: AnnexChoice) -> f64 {
    semio_s_plugin_norm_compliance::ndp_number(SEISMIC_SLIDING_ID, annex)
}

/// 🪵️ The Winkler state of a pile from its snapshot row: characteristic length parameter λ, head deflection y₀ and extreme moment; `None` unless EI, k_h, the diameter and the head load are given.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LateralPile {
    pub lambda: f64,
    pub head_deflection: f64,
    pub max_moment: f64,
    pub long_pile: bool,
}

pub fn lateral_pile(pile: &Pile) -> Option<LateralPile> {
    let (ei, k, d, h) = (pile.bending_stiffness_ei, pile.horizontal_subgrade_modulus, pile.diameter, pile.lateral_head_load.abs());
    (ei > 0.0 && k > 0.0 && d > 0.0 && h > 0.0).then(|| {
        let lambda = piles::lateral_lambda(k, d, ei);
        LateralPile { lambda, head_deflection: piles::lateral_head_deflection(h, lambda, k, d, pile.length), max_moment: 0.322 * h / lambda, long_pile: lambda * pile.length >= std::f64::consts::PI }
    })
}

/// 🪵️ Design axial force of one pile of a group of `count` for the buckling interface: the largest combination of the design situation ([`pile_axial_actions`]) over the pile count.
pub fn buckling_force(pile: &Pile, approach: DesignApproach, annex: AnnexChoice, situation: &str) -> f64 {
    pile_axial_actions(&resolve_params(approach, annex, situation), pile, annex).0 / f64::from(pile.count.max(1))
}

/// 🪵️ Elastic critical load and effective length of a pile (pinned ends, Winkler support k_h·D): `l_eff = π·√(EI/N_cr)`.
pub fn buckling_state(pile: &Pile) -> Option<(f64, f64)> {
    (pile.bending_stiffness_ei > 0.0 && pile.length > 0.0).then(|| {
        let n_cr = piles::winkler_buckling_load(pile.bending_stiffness_ei, pile.length, pile.horizontal_subgrade_modulus, pile.diameter);
        (n_cr, std::f64::consts::PI * (pile.bending_stiffness_ei / n_cr).sqrt())
    })
}

fn informative(outcomes: R) -> R {
    outcomes.map(|list| list.into_iter().map(|o| if o.mode == Mode::Limit { Outcome::number(&o.key, &o.en, &o.de, o.utilization()) } else { o }).collect())
}

/// 💪️ The least bending stiffness [N·m²] in steps of 2 % above that of `pile` with which the pile passes `holds`, itself tested; `None` when 10^12 times the stiffness is not enough.
fn stiffer(pile: &Pile, holds: impl Fn(&Pile) -> bool) -> Option<f64> {
    semio_s_plugin_norm_compliance::record_ndp_reads(|| (1..=1_400).map(|step| pile.bending_stiffness_ei * 1.02_f64.powi(step)).find(|stiffness| holds(&Pile { bending_stiffness_ei: *stiffness, ..pile.clone() }))).0
}

/// 🪵️ PILE-04 lateral deflection and PILE-07 buckling of one pile with its remedies on `bendingStiffnessEi`.
pub fn check_pile(doc: &En1997Snapshot, pile: &Pile, approach: DesignApproach, annex: AnnexChoice, report: &mut CheckReport) {
    let (en, de) = (format!("Pile {}", pile.id), format!("Pfahl {}", pile.id));
    let ei_subject = || subject_entity(&pile.id, &id_path("piles", &pile.id, "bendingStiffnessEi"), &en, &de);
    let owner = missing_inputs::Owner { collection: "piles", id: &pile.id, en: en.clone(), de: de.clone(), annex };
    let stiffness = || owner.need("bendingStiffnessEi", "pile bending stiffness EI", "Pfahl-Biegesteifigkeit EI", pile.bending_stiffness_ei > 0.0);
    let length = || owner.need("length", "pile length L", "Pfahllänge L", pile.length > 0.0);
    let bedding = owner.need("horizontalSubgradeModulus", "horizontal subgrade modulus k_h", "horizontaler Bettungsmodul k_h", pile.horizontal_subgrade_modulus > 0.0);
    let diameter = owner.need("diameter", "pile diameter D", "Pfahldurchmesser D", pile.diameter > 0.0);
    let deflection = owner.catalogued("PILE-04", "deflection");
    if pile.lateral_head_load == 0.0 {
        report.push(owner.none(deflection, "No lateral head load: no head deflection to verify.", "Keine horizontale Kopflast: keine Kopfverschiebung nachzuweisen."));
    } else if let Some(open) = owner.missing(deflection, CheckStatus::Fail, &[stiffness(), bedding, diameter, length()]) {
        report.push(open);
    } else if let Some(state) = lateral_pile(pile) {
        let _ = semio_s_plugin_norm_compliance::drain_ndp_reads();
        let limit = lateral_deflection_limit(annex);
        let lateral = case(doc, &pile.id).with_n("d", pile.diameter).with_n("h_d", pile.lateral_head_load.abs()).with_n("k_s", pile.horizontal_subgrade_modulus).with_n("ei", pile.bending_stiffness_ei).with_n("y_lim", limit);
        let finite = evaluate_outcomes("PILE-04", &lateral).map(|list| {
            list.into_iter()
                .map(|o| match o.key.as_str() {
                    "deflection" => Outcome::limit(o.kind, &o.key, &o.en, &o.de, state.head_deflection, o.capacity),
                    "y0" => Outcome::info(o.kind, &o.key, &o.en, &o.de, state.head_deflection),
                    _ => o,
                })
                .collect()
        });
        let mut results = retarget(outcomes_to_results("PILE-04", &lateral, finite), "piles", &pile.id, &en, &de);
        for result in results.iter_mut().filter(|r| r.id.starts_with("en1997.pile-04.deflection.") && r.utilization > 1.0) {
            let required = stiffer(pile, |stiff| lateral_pile(stiff).is_some_and(|bent| bent.head_deflection <= limit));
            result.remedies.push(match required {
                Some(stiffness) => Remedy::at_least(
                    ei_subject(),
                    Quantity::new(QuantityKind::Dimensionless, pile.bending_stiffness_ei),
                    Quantity::new(QuantityKind::Dimensionless, stiffness),
                    loc("Raise the bending stiffness EI (larger diameter or reinforcement) to limit the head deflection.", "Biegesteifigkeit EI erhöhen (größerer Durchmesser oder Bewehrung), um die Kopfverschiebung zu begrenzen."),
                ),
                None => Remedy::advisory(ei_subject(), loc("No bending stiffness of this pile keeps the limit of the head deflection: make the pile longer or thicker, or reduce the head load.", "Keine Biegesteifigkeit dieses Pfahls hält die Grenze der Kopfverschiebung ein: Pfahl länger oder dicker machen oder die Kopflast verringern.")),
            });
        }
        report.extend(results);
    }
    let _ = semio_s_plugin_norm_compliance::drain_ndp_reads();
    let n_ed = project_design_situations(doc).iter().map(|situation| buckling_force(pile, approach, annex, situation)).fold(0.0, f64::max);
    let buckling = owner.catalogued("PILE-07", "buckling");
    let kept = n_ed <= 0.0 || buckling_state(pile).is_some_and(|(n_cr, _)| semio_s_plugin_norm_compliance::within_limit(n_ed / n_cr));
    if let Some(open) = owner.zero_or_forgotten(owner.catalogued("PILE-07", "buckling"), &pile_loads(pile)).filter(|_| kept) {
        report.push(open);
    } else if n_ed <= 0.0 {
        report.push(owner.none(buckling, "No design compression: no buckling to verify.", "Keine Bemessungsdruckkraft: kein Knicken nachzuweisen."));
    } else if let Some(open) = owner.missing(buckling, CheckStatus::UnverifiedBasis, &[stiffness(), length()]) {
        report.push(open);
    } else if let Some((n_cr, l_eff)) = buckling_state(pile) {
        let buckling = case(doc, &pile.id).with_n("ei", pile.bending_stiffness_ei).with_n("l_eff", l_eff).with_n("n_ed", n_ed);
        let largest = || verified_combinations(approach).into_iter().flat_map(|approach| project_design_situations(doc).into_iter().map(move |situation| buckling_force(pile, approach, annex, &situation))).fold(n_ed, f64::max);
        let mut results = retarget(outcomes_to_results("PILE-07", &buckling, evaluate_outcomes("PILE-07", &buckling)), "piles", &pile.id, &en, &de);
        for result in results.iter_mut().filter(|r| r.id.starts_with("en1997.pile-07.buckling.") && r.utilization > 1.0) {
            let largest = semio_s_plugin_norm_compliance::record_ndp_reads(largest).0;
            let Some(stiffness) = stiffer(pile, |stiff| buckling_state(stiff).is_some_and(|(capacity, _)| largest <= capacity)) else { continue };
            result.remedies.push(Remedy::at_least(
                ei_subject(),
                Quantity::new(QuantityKind::Dimensionless, pile.bending_stiffness_ei),
                Quantity::new(QuantityKind::Dimensionless, stiffness),
                loc("Raise the bending stiffness EI above the critical-load requirement.", "Biegesteifigkeit EI über die Anforderung der kritischen Last erhöhen."),
            ));
        }
        report.extend(results);
    }
}

/// 🌋 Weight of the wall assembly per metre [N/m]: the permanent vertical load plus the stem and base concrete.
pub fn wall_weight(wall: &RetainingWall) -> f64 {
    wall.vertical_permanent + wall.stem_thickness * (wall.height + wall.base_width) * wall.concrete_gamma.max(1_000.0)
}

/// ⛰️ Height [m] the thrust acts on: the wall height and the rise of the sloping ground over the base width, the ground above the heel at most.
pub fn thrust_height(wall: &RetainingWall, base_width: f64) -> f64 {
    wall.height + base_width.max(0.0) * wall.backfill_slope_deg.unwrap_or(0.0).to_radians().tan()
}

/// 🌋 Pseudo-static state of a wall under (k_h, k_v): Mononobe-Okabe thrust, base sliding demand and resistance per metre and the critical wedge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeismicWall {
    pub thrust: Thrust,
    pub surcharge_thrust: f64,
    pub static_thrust: f64,
    pub demand: f64,
    pub resistance: f64,
    pub wedge_deg: f64,
}

/// 🌋 The critical wedge angle is that of level ground and a vertical back; the thrust follows the entered slope and batter. The seismic state with the share `psi` of the surcharge on the wedge: a uniform surcharge scales the wedge weight and its inertia by `1 + 2ψq/(γH)` at every slip plane, so it keeps K_ae.
pub fn seismic_wall(wall: &RetainingWall, base_width: f64, psi: f64) -> Option<SeismicWall> {
    let kh = wall.seismic_kh.abs();
    if kh <= 0.0 || wall.height <= 0.0 {
        return None;
    }
    let (phi, h, gamma) = (wall.backfill_phi_deg.clamp(0.0, 50.0), thrust_height(wall, base_width), wall.backfill_gamma);
    let (batter, slope) = (wall.back_batter_deg.unwrap_or(0.0), wall.backfill_slope_deg.unwrap_or(0.0));
    let delta = wall.wall_friction_deg.clamp(0.0, phi);
    let load = thrust(Side::Active, &Interface { phi_deg: phi, delta_deg: delta, wall_deg: 90.0 - batter, slope_deg: slope }, gamma, h, Water::NONE, Acceleration { kh, kv: wall.seismic_kv })?;
    let vertical = load.vertical;
    let weight = wall_weight(&RetainingWall { base_width, ..wall.clone() });
    let (cos_d, sin_d) = ((delta + batter).to_radians().cos(), (delta + batter).to_radians().sin());
    let surcharge_thrust = if gamma > 0.0 { load.total() * 2.0 * psi * wall.surcharge.max(0.0) / (gamma * h) } else { 0.0 };
    let active = load.total() + surcharge_thrust;
    let demand = active * cos_d + wall.horizontal_permanent + kh * weight;
    let resistance = (weight * vertical + active * sin_d) * wall.base_friction_deg.unwrap_or(phi).to_radians().tan();
    let (wedge_deg, _) = critical_wedge(gamma, h, phi, delta, kh, vertical);
    Some(SeismicWall { thrust: load, surcharge_thrust, static_thrust: 0.5 * ep::ka_coulomb(phi, delta, batter, slope) * gamma * h * h, demand, resistance, wedge_deg })
}

/// 🎚️ The share of the surcharge in the seismic situation: ψ₂ needs the load category (EN 1990 Table A1.1), which the wall does not state, so 0 and the upper bound 1 enclose it.
const SURCHARGE_SHARES: [f64; 2] = [1.0, 0.0];

/// 🌋 The worse of the seismic states with the full surcharge and without it.
fn governing_seismic_wall(wall: &RetainingWall, base_width: f64) -> Option<SeismicWall> {
    SURCHARGE_SHARES.iter().filter_map(|psi| seismic_wall(wall, base_width, *psi)).reduce(|worst, next| if next.demand * worst.resistance > worst.demand * next.resistance { next } else { worst })
}

/// 🌋 RW-08 Mononobe-Okabe reference and the seismic base sliding of one wall; a wall without k_h has no seismic situation unless it states k_v ([`missing_coefficient`]).
pub fn check_wall(doc: &En1997Snapshot, wall: &RetainingWall, annex: AnnexChoice, report: &mut CheckReport) {
    let (en, de) = (format!("Wall {}", wall.id), format!("Wand {}", wall.id));
    let Some(state) = governing_seismic_wall(wall, wall.base_width) else {
        if wall.seismic_kh != 0.0 && wall.height > 0.0 {
            report.push(no_equilibrium(wall, annex, &en, &de));
        }
        report.extend(missing_coefficient(wall, annex, &en, &de));
        return;
    };
    let (phi, delta) = (wall.backfill_phi_deg.clamp(0.0, 50.0), wall.wall_friction_deg.clamp(0.0, wall.backfill_phi_deg.clamp(0.0, 50.0)));
    let reference = case(doc, &wall.id).with_n("gamma", wall.backfill_gamma).with_n("h", thrust_height(wall, wall.base_width)).with_n("phi_deg", phi).with_n("delta_deg", delta).with_n("alpha_deg", wall.back_batter_deg.unwrap_or(0.0)).with_n("beta_deg", wall.backfill_slope_deg.unwrap_or(0.0)).with_n("kh", wall.seismic_kh.abs()).with_n("kv", wall.seismic_kv);
    report.extend(retarget(outcomes_to_results("RW-08", &reference, crate::stand_ins::standing_on(informative(evaluate_standalone("RW-08", &reference)), &crate::stand_ins::level_ground(wall))), "retainingWalls", &wall.id, &en, &de));
    let factor = seismic_sliding_factor(annex);
    let resistance = state.resistance / factor;
    let path = id_path("retainingWalls", &wall.id, "baseWidth");
    let assumed = [crate::stand_ins::level_ground(wall), crate::stand_ins::base_friction(wall)].concat();
    let notes = crate::stand_ins::notes(&assumed, state.demand <= resistance);
    let mut sliding = CheckResult::assess(
        format!("en1998.5.7.3.seismic-sliding.{}", wall.id),
        "EN 1998-5",
        ClauseId::new("EN 1998-5", "7", "7.3.2.2"),
        subject_entity(&wall.id, &path, &en, &de),
        loc("Seismic sliding of the wall base", "Gleiten der Wandsohle im Erdbebenfall"),
    )
    .utilization(Quantity::new(QuantityKind::Force, state.demand), Quantity::new(QuantityKind::Force, resistance))
    .annex(annex)
    .explanation(loc(
        &format!("k_h={:.3}, k_v={:.3}: E_ae={:.1} kN/m (static {:.1} kN/m), K_ae={:.3}, critical wedge {:.1} deg, surcharge thrust {:.1} kN/m with the upper bound psi=1 because the load category is not stated; H_Ed={:.1} kN/m vs R_d={:.1} kN/m (gamma {:.2} unverified).{}", wall.seismic_kh, wall.seismic_kv, state.thrust.total() / 1000.0, state.static_thrust / 1000.0, state.thrust.coefficient, state.wedge_deg, state.surcharge_thrust / 1000.0, state.demand / 1000.0, resistance / 1000.0, factor, notes.en),
        &format!("k_h={}, k_v={}: E_ae={} kN/m (statisch {} kN/m), K_ae={}, kritischer Gleitkeil {} Grad, Auflastanteil {} kN/m mit der oberen Schranke psi=1, weil die Lastkategorie nicht angegeben ist; H_Ed={} kN/m gegen R_d={} kN/m (gamma {} ungeprüft).{}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.seismic_kh)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.seismic_kv)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", state.thrust.total() / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", state.static_thrust / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", state.thrust.coefficient)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", state.wedge_deg)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", state.surcharge_thrust / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", state.demand / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", resistance / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", factor)), notes.de),
    ));
    if state.demand <= resistance && assumed.iter().any(|value| value.open.is_some()) {
        sliding = sliding.status(CheckStatus::UnverifiedBasis);
    }
    if state.demand > resistance && seismic_wall(wall, wall.base_width, 0.0).is_some_and(|bare| bare.demand <= bare.resistance / factor) {
        sliding = sliding.status(CheckStatus::UnverifiedBasis);
    }
    if state.demand > resistance {
        let subject = subject_entity(&wall.id, &path, &en, &de);
        let required = least_length(wall.base_width, wall.base_width + 20.0, |base| governing_seismic_wall(wall, base).is_some_and(|s| s.demand <= s.resistance / factor));
        sliding = sliding.remedy(match required {
            Some(width) => Remedy::at_least(
                subject,
                Quantity::length_m(wall.base_width),
                Quantity::length_m(width),
                loc("Widen the base to raise the sliding resistance under the seismic thrust.", "Sohlbreite erhöhen, um den Gleitwiderstand unter dem Erdbebenerddruck zu steigern."),
            ),
            None => Remedy::advisory(
                subject,
                loc("No base up to 20 m wider resists the seismic thrust: raise the friction angle under the base or the weight of the wall, or anchor the wall.", "Keine bis zu 20 m breitere Sohle widersteht dem Erdbebenerddruck: Reibungswinkel unter der Sohle oder Wandgewicht erhöhen oder die Wand verankern."),
            ),
        });
    }
    report.push(sliding.ndp(SEISMIC_SLIDING_ID).build());
}

/// 🌋 A wall without k_h: with k_v it states an earthquake whose thrust cannot be formed, an input error of the seismic sliding; without k_v it states that no seismic situation is entered.
fn missing_coefficient(wall: &RetainingWall, annex: AnnexChoice, en: &str, de: &str) -> Option<CheckResult> {
    if wall.seismic_kh != 0.0 {
        return None;
    }
    let owner = missing_inputs::Owner { collection: "retainingWalls", id: &wall.id, en: en.into(), de: de.into(), annex };
    let sliding = missing_inputs::Verification {
        id: format!("en1998.5.7.3.seismic-sliding.{}", wall.id),
        part: "EN 1998-5".into(),
        clause: ClauseId::new("EN 1998-5", "7", "7.3.2.2"),
        title: loc("Seismic sliding of the wall base", "Gleiten der Wandsohle im Erdbebenfall"),
    };
    if wall.seismic_kv == 0.0 {
        return Some(owner.none(sliding, "k_h = 0 and k_v = 0: no seismic situation is entered for this wall.", "k_h = 0 und k_v = 0: Für diese Wand ist keine Erdbebensituation eingegeben."));
    }
    owner.missing(sliding, CheckStatus::Fail, &[owner.need("seismicKh", "horizontal seismic coefficient k_h", "horizontaler Erdbebenbeiwert k_h", false)])
}

/// 🕳️ The calculation model has no thrust for this wall, which is the end of the model and no failure of the wall, so the sliding stays open.
fn no_equilibrium(wall: &RetainingWall, annex: AnnexChoice, en: &str, de: &str) -> CheckResult {
    CheckResult::assess(
        format!("en1998.5.7.3.seismic-sliding.{}", wall.id),
        "EN 1998-5",
        ClauseId::new("EN 1998-5", "7", "7.3.2.2"),
        subject_entity(&wall.id, &id_path("retainingWalls", &wall.id, "seismicKh"), en, de),
        loc("Seismic sliding of the wall base", "Gleiten der Wandsohle im Erdbebenfall"),
    )
    .evidence_only(CheckStatus::UnverifiedBasis)
    .annex(annex)
    .explanation(loc(
        &format!("The sliding is not verified, because the calculation model ends here: k_h={:.3} with k_v={:.3} leaves no limit equilibrium of the backfill (θ > φ′), so the Mononobe-Okabe thrust does not exist.", wall.seismic_kh, wall.seismic_kv),
        &format!("Das Gleiten ist nicht nachgewiesen, weil das Rechenmodell hier endet: k_h={} mit k_v={} lässt kein Grenzgleichgewicht der Hinterfüllung zu (θ > φ′), daher existiert der Mononobe-Okabe-Erddruck nicht.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.seismic_kh)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.seismic_kv))),
    ))
    .remedy(Remedy::advisory(
        subject_entity(&wall.id, &id_path("retainingWalls", &wall.id, "seismicKh"), en, de),
        loc("Verify the wall with another method, or check k_h and the friction angle of the backfill: the model needs k_h below (1 − k_v)·tan φ′.", "Die Wand mit einem anderen Verfahren nachweisen oder k_h und den Reibungswinkel der Hinterfüllung prüfen: Das Modell braucht k_h unter (1 − k_v)·tan φ′."),
    ))
    .build()
}

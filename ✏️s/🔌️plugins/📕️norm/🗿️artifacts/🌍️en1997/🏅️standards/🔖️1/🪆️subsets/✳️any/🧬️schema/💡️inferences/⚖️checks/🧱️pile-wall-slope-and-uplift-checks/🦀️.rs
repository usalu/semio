//! 🧱️ EN 1997 pile, retaining wall, overall stability and uplift checks.

use super::*;
use crate::catalogue::slopes::WaterTable;
use semio_s_artifact_norm_en1997_model::{field_labels::yes_no, EarthPressureMode, RetainingWall};

/// 🧱️ Pile, retaining wall, overall stability and uplift checks of [`check_project`]: the second half of its design loop, moved out unchanged.
#[allow(clippy::too_many_arguments, reason = "the scope joins the locals of the original check_project phase")]
pub fn check_piles_walls_slopes_and_uplift(doc: &En1997Snapshot, report: &mut CheckReport, approach: DesignApproach, annex: AnnexChoice, gwl: f64, part1: &str, part1054: &str, design_situations: &[String], scope: Scope<'_>, step: &mut dyn FnMut(f32) -> bool) {
    check_pile_resistances(doc, report, approach, annex, gwl, part1, design_situations, scope);
    check_retaining_walls(doc, report, approach, annex, gwl, part1, part1054, design_situations, scope);
    check_slopes(doc, report, annex, gwl, part1, scope, step);
    check_uplift(doc, report, annex, gwl, part1, design_situations, scope);
}

/// 🧗️ Design compressive resistance R_c,d of the pile group and the terms it rests on, from the test profiles or the model resistances: characteristic value min{mean/ξ3; min/ξ4; model} per component, partial factors of the pile type.
pub struct PileDesignResistance {
    pub r_c_d: f64,
    pub r_s_k: f64,
    pub gamma_b: f64,
    pub gamma_s: f64,
    pub xi3: f64,
    pub xi4: f64,
}

pub fn pile_design_resistance(pile: &semio_s_artifact_norm_en1997_model::Pile, approach: DesignApproach, p: &AnnexParams) -> PileDesignResistance {
    let a_base = std::f64::consts::PI * (pile.diameter * 0.5).powi(2);
    let r_s_model = part_1::shaft_resistance_n(pile.alpha_s, pile.diameter, pile.unit_shaft_resistance, pile.length);
    let r_b_model = part_1::base_resistance_n(pile.unit_base_resistance, a_base);
    let (r_s_mean, r_s_min, r_b_mean, r_b_min, n) = if pile.test_profiles.is_empty() {
        (r_s_model, r_s_model, r_b_model, r_b_model, 1u32)
    } else {
        let shafts: Vec<f64> = pile.test_profiles.iter().map(|t| t.shaft_resistance).collect();
        let bases: Vec<f64> = pile.test_profiles.iter().map(|t| t.base_resistance).collect();
        let n = shafts.len() as u32;
        (shafts.iter().sum::<f64>() / n as f64, shafts.iter().cloned().fold(f64::INFINITY, f64::min), bases.iter().sum::<f64>() / n as f64, bases.iter().cloned().fold(f64::INFINITY, f64::min), n)
    };
    let r_s_model_k = part_1::pile_characteristic_resistance_n(r_s_model, r_s_model, 1);
    let r_b_model_k = part_1::pile_characteristic_resistance_n(r_b_model, r_b_model, 1);
    let (gamma_b, gamma_s, xi3, xi4) = part_1::pile_type_factors(pile.pile_type.as_str(), n, p, approach);
    let r_b_k = (r_b_mean / xi3).min(r_b_min / xi4).min(r_b_model_k);
    let r_s_k = (r_s_mean / xi3).min(r_s_min / xi4).min(r_s_model_k);
    let r_c_d = (part_1::pile_design_resistance_typed(r_b_k, r_s_k, gamma_b, gamma_s) * pile.count as f64).max(1.0);
    PileDesignResistance { r_c_d, r_s_k, gamma_b, gamma_s, xi3, xi4 }
}

/// 🔢️ Largest pile count and pile length [m] a remedy tries; they bound the search and are no values of a standard.
const MOST_PILES: u32 = 10_000;
const LONGEST_PILE: f64 = 100.0;

/// 🪝️ Design tension resistance [N] of the pile group from the characteristic shaft resistance of one pile.
fn pile_tension_resistance(r_s_k: f64, p: &AnnexParams, count: u32) -> f64 {
    (r_s_k / p.gamma_st * f64::from(count)).max(1.0)
}

/// 🧭️ The two axial checks of a pile.
#[derive(Clone, Copy, PartialEq, Eq)]
enum AxialCheck {
    Compression,
    Tension,
}

/// 🪵️ What an axial check of a pile has to clear: every design situation under every verified factor combination.
struct PileVerification<'a> {
    approach: DesignApproach,
    annex: AnnexChoice,
    situations: &'a [String],
}

impl PileVerification<'_> {
    fn ratios(&self, pile: &semio_s_artifact_norm_en1997_model::Pile, check: AxialCheck) -> Vec<(f64, f64)> {
        let one = |approach: DesignApproach, situation: &str| {
            let p = resolve_params(approach, self.annex, situation);
            let own = pile_design_resistance(pile, approach, &p);
            let (compression, tension) = pile_axial_actions(&p, pile, self.annex);
            match check {
                AxialCheck::Compression => (compression, own.r_c_d),
                AxialCheck::Tension => (tension, pile_tension_resistance(own.r_s_k, &p, pile.count)),
            }
        };
        semio_s_plugin_norm_compliance::record_ndp_reads(|| verified_combinations(self.approach).into_iter().flat_map(|approach| self.situations.iter().map(move |situation| (approach, situation))).map(|(approach, situation)| one(approach, situation)).collect()).0
    }

    fn carries(&self, pile: &semio_s_artifact_norm_en1997_model::Pile, check: AxialCheck) -> bool {
        self.ratios(pile, check).iter().all(|(demand, resistance)| demand <= resistance)
    }

    /// 🔢️ The least tested pile count that is enough, as a remedy, or the statement that none up to [`MOST_PILES`] is.
    fn more_piles(&self, pile: &semio_s_artifact_norm_en1997_model::Pile, check: AxialCheck, subject: SubjectRef, action: LocalizedCopy) -> Remedy {
        let present = semio_s_artifact_norm_en1997_model::Pile { count: pile.count.max(1), ..pile.clone() };
        let share = self.ratios(&present, check).into_iter().map(|(demand, resistance)| demand / resistance).fold(0.0, f64::max) * f64::from(present.count);
        let first = (share.ceil().min(f64::from(MOST_PILES)) as u32).max(pile.count.saturating_add(1));
        let required = (first..=first.saturating_add(1)).filter(|count| *count <= MOST_PILES).find(|count| self.carries(&semio_s_artifact_norm_en1997_model::Pile { count: *count, ..pile.clone() }, check));
        match required {
            Some(count) => Remedy::at_least(subject, Quantity::new(QuantityKind::Dimensionless, f64::from(pile.count)), Quantity::new(QuantityKind::Dimensionless, f64::from(count)), action),
            None => Remedy::advisory(subject, loc(&format!("No pile count up to {MOST_PILES} is enough: choose thicker or longer piles, or reduce the load."), &format!("Keine Pfahlanzahl bis {MOST_PILES} reicht aus: dickere oder längere Pfähle wählen oder die Last verringern."))),
        }
    }
}

/// 🏋️ The axial loads of a pile: a permanent one, compression or tension, and a load in every listed variable action.
pub fn pile_loads(pile: &semio_s_artifact_norm_en1997_model::Pile) -> Vec<missing_inputs::Need> {
    let permanent = missing_inputs::Need {
        path: id_path("piles", &pile.id, "compressionPermanent"),
        en: "permanent axial load of the pile, compression or tension",
        de: "ständige Axiallast des Pfahls, Druck oder Zug",
        given: pile_is_loaded(pile),
    };
    let variable = pile.variable_actions.iter().map(|action| missing_inputs::variable_load(format!("piles[id={}].variableActions[id={}].compression", pile.id, action.id), action.compression != 0.0 || action.tension != 0.0));
    std::iter::once(permanent).chain(variable).collect()
}

/// 🏋️ Whether a pile has a permanent axial load; without one its axial checks rest on variable actions alone or on nothing.
pub fn pile_is_loaded(pile: &semio_s_artifact_norm_en1997_model::Pile) -> bool {
    pile.compression_permanent != 0.0 || pile.tension_permanent != 0.0
}

/// 🪵️ Checks the axial resistance of every pile.
fn check_pile_resistances(
    doc: &En1997Snapshot,
    report: &mut CheckReport,
    approach: DesignApproach,
    annex: AnnexChoice,
    gwl: f64,
    part1: &str,
    design_situations: &[String],
    scope: Scope<'_>,
) {
    for (_, pile) in doc.piles.iter().enumerate().filter(|(index, _)| scope.admits("piles", *index)) {
        let label = loc(&format!("Pile {}", pile.id), &format!("Pfahl {}", pile.id));
        entity_catalogue_cases::pile_settlement_catalogue(doc, pile, report);
        entity_catalogue_cases::pile_ground_catalogue(doc, pile, report);
        let path_l = id_path("piles", &pile.id, "length");
        let accompanying = accompanying_rows(&pile.variable_actions);
        let owner = missing_inputs::Owner { collection: "piles", id: &pile.id, en: label.en.clone(), de: label.de.clone(), annex };
        let loads = pile_loads(pile);
        let verification = PileVerification { approach, annex, situations: design_situations };
        let path_count = id_path("piles", &pile.id, "count");
        let mut best_comp: Option<(f64, String, CheckResult)> = None;
        let mut best_ten: Option<(f64, CheckResult)> = None;
        for sit in design_situations.iter() {
            let p = resolve_params(approach, annex, sit);
            let (PileDesignResistance { r_c_d, r_s_k: r_s_k_t, gamma_b: gamma_b_t, gamma_s: gamma_s_t, xi3: xi3_t, xi4: xi4_t }, xi_ids) = semio_s_plugin_norm_compliance::record_ndp_reads(|| pile_design_resistance(pile, approach, &p));
            let (n_ed, t_ed) = pile_axial_actions(&p, pile, annex);
            let u = if r_c_d > 1e-9 { n_ed / r_c_d } else { 0.0 };
            let sit_lbl = situation_short(sit);
            let mut comp = CheckResult::assess(
                format!("en1997.7.6.2.compression.{}", pile.id),
                part1,
                ClauseId::new("EN 1997-1", "7", "7.6.2"),
                subject_entity(&pile.id, &path_l, &label.en, &label.de),
                loc("Pile axial compression", "Pfahldruckwiderstand"),
            )
            .utilization(Quantity::new(QuantityKind::Force, n_ed), Quantity::new(QuantityKind::Force, r_c_d))
            .annex(annex)
            .explanation(loc(
                &format!("Governing sit={sit_lbl}; N_ed={:.0} kN vs R_c,d={:.0} kN (type={}, γ_b={:.2}, γ_s={:.2}, ξ3={:.2}, ξ4={:.2}).", n_ed / 1000.0, r_c_d / 1000.0, pile.pile_type.labels().label_en, gamma_b_t, gamma_s_t, xi3_t, xi4_t),
                &format!("Maßgebend sit={sit_lbl}; N_ed={:.0} kN gegen R_c,d={:.0} kN (Typ={}, γ_b={}, γ_s={}, ξ3={}, ξ4={}).", n_ed / 1000.0, r_c_d / 1000.0, pile.pile_type.labels().label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", gamma_b_t)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", gamma_s_t)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", xi3_t)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", xi4_t))),
            ));
            if n_ed > r_c_d {
                comp = comp.remedy(verification.more_piles(pile, AxialCheck::Compression, subject_entity(&pile.id, &path_count, &label.en, &label.de), loc("Increase pile count or length for compression.", "Pfahlanzahl oder -länge für Druck erhöhen.")));
                if pile.test_profiles.is_empty() {
                    let subject = subject_entity(&pile.id, &path_l, &label.en, &label.de);
                    let required = least_length(pile.length, LONGEST_PILE, |length| verification.carries(&semio_s_artifact_norm_en1997_model::Pile { length, ..pile.clone() }, AxialCheck::Compression));
                    comp = comp.remedy(match required {
                        Some(length) => Remedy::at_least(subject, Quantity::length_m(pile.length), Quantity::length_m(length), loc("Increase pile length to raise compression resistance.", "Pfahllänge erhöhen, um den Druckwiderstand zu steigern.")),
                        None => Remedy::advisory(subject, loc(&format!("No pile length up to {LONGEST_PILE:.0} m is enough: add piles, choose a larger diameter or reduce the load."), &format!("Keine Pfahllänge bis {LONGEST_PILE:.0} m reicht aus: Pfähle ergänzen, einen größeren Durchmesser wählen oder die Last verringern."))),
                    });
                }
            }
            comp = comp.field("pile-shaft", station_fields::pile_shaft(&doc.layers, gwl, pile.length, r_s_k_t / gamma_s_t * pile.count as f64, n_ed, u));
            let built = owner.resting_on(comp, u, &loads).ndps(&factor_ndp_ids(annex)).ndps(&xi_ids).ndps(&accompanying).build();
            if best_comp.as_ref().map(|(bu, _, _)| u > *bu).unwrap_or(true) {
                best_comp = Some((u, sit.clone(), built));
            }
            let r_t_d = pile_tension_resistance(r_s_k_t, &p, pile.count);
            if t_ed > 1.0 || pile.tension_permanent > 0.0 || pile.variable_actions.iter().any(|action| action.tension > 0.0) {
                let u_t = if r_t_d > 1e-9 { t_ed / r_t_d } else { 0.0 };
                let mut ten = CheckResult::assess(
                    format!("en1997.7.6.3.tension.{}", pile.id),
                    part1,
                    ClauseId::new("EN 1997-1", "7", "7.6.3"),
                    subject_entity(&pile.id, &path_l, &label.en, &label.de),
                    loc("Pile tension resistance", "Pfahlzugwiderstand"),
                )
                .utilization(Quantity::new(QuantityKind::Force, t_ed), Quantity::new(QuantityKind::Force, r_t_d))
                .annex(annex)
                .explanation(loc(
                    &format!("Sit={sit_lbl}; T_ed={:.0} kN vs R_t,d={:.0} kN.", t_ed / 1000.0, r_t_d / 1000.0),
                    &format!("Sit={sit_lbl}; T_ed={:.0} kN gegen R_t,d={:.0} kN.", t_ed / 1000.0, r_t_d / 1000.0),
                ));
                if t_ed > r_t_d {
                    ten = ten.remedy(verification.more_piles(pile, AxialCheck::Tension, subject_entity(&pile.id, &path_count, &label.en, &label.de), loc("Increase pile count to raise tension resistance.", "Pfahlanzahl erhöhen, um den Zugwiderstand zu steigern.")));
                    let largest = (0..pile.variable_actions.len()).max_by(|a, b| pile.variable_actions[*a].tension.total_cmp(&pile.variable_actions[*b].tension));
                    let admissible = |at: usize| {
                        let parts = action_parts(&pile.variable_actions, annex, |a| a.tension);
                        let room = |approach: DesignApproach, situation: &str| {
                            let p = resolve_params(approach, annex, situation);
                            let resistance = pile_tension_resistance(pile_design_resistance(pile, approach, &p).r_s_k, &p, pile.count);
                            (p.gamma_q > 0.0).then(|| (resistance - design_maximum(&p, pile.tension_permanent, 0.0)) / p.gamma_q)
                        };
                        let bounds = verified_combinations(approach).into_iter().flat_map(|approach| design_situations.iter().map(move |situation| (approach, situation))).map(|(approach, situation)| admissible_part(&parts, at, room(approach, situation)?));
                        let least = bounds.collect::<Option<Vec<f64>>>()?.into_iter().fold(f64::INFINITY, f64::min);
                        let reduced = |tension: f64| {
                            let mut variant = pile.clone();
                            variant.variable_actions[at].tension = tension;
                            variant
                        };
                        [least, least * (1.0 - 1e-12)].into_iter().find(|bound| verification.carries(&reduced(*bound), AxialCheck::Tension)).map(|bound| (&pile.variable_actions[at], bound))
                    };
                    let bound = semio_s_plugin_norm_compliance::record_ndp_reads(|| largest.and_then(admissible)).0;
                    if let Some((action, bound)) = bound.filter(|(action, bound)| action.tension > *bound) {
                        ten = ten.remedy(Remedy::at_most(
                            subject_entity(&pile.id, &format!("piles[id={}].variableActions[id={}].tension", pile.id, action.id), &label.en, &label.de),
                            Quantity::new(QuantityKind::Force, action.tension),
                            Quantity::new(QuantityKind::Force, bound),
                            loc("Reduce the largest variable tension action.", "Größte veränderliche Zugeinwirkung reduzieren."),
                        ));
                    }
                }
                let tb = owner.resting_on(ten, u_t, &loads).ndps(&factor_ndp_ids(annex)).ndps(&xi_ids).ndps(&accompanying).build();
                if best_ten.as_ref().map(|(bu, _)| u_t > *bu).unwrap_or(true) {
                    best_ten = Some((u_t, tb));
                }
            }
        }
        if let Some((_, sit, governing)) = best_comp {
            report.push(governing.clone());
            push_governing_situation_summary(report, format!("en1997.governing.situation.pile.{}", pile.id), part1, annex, subject_entity(&pile.id, &path_l, &label.en, &label.de), &sit, doc.design_approach, &governing);
        }
        if let Some((_, c)) = best_ten { report.push(c); }
        lateral_and_seismic::check_pile(doc, pile, approach, annex, report);
    }

        if doc.retaining_walls.is_empty() && scope.part("wall-na") {
        report.push(
            CheckResult::assess("en1997.wall.na", part1, ClauseId::new("EN 1997-1", "9", "9.7"), SubjectRef::whole(loc("Project", "Projekt")), loc("Retaining wall checks", "Stützkonstruktionsnachweise"))
                .not_applicable(loc("No retaining walls in the subject.", "Keine Stützbauwerke im Gegenstand."))
                .annex(annex)
                .build(),
        );
    }
}

/// 📏️ How much wider or deeper [m] a wall a remedy tries, and the lowest wall [m] it tries; they bound the search and are no values of a standard.
const WALL_REACH: f64 = 20.0;
const LOWEST_WALL: f64 = 0.5;

/// 🧱️ The statics of a retaining wall with one factor combination: earth pressure, base sliding and overturning. The checks and the search of their remedies calculate with it.
struct WallStatics<'a> {
    wall: &'a RetainingWall,
    approach: DesignApproach,
    annex: AnnexChoice,
    gwl: f64,
}

impl WallStatics<'_> {
    fn phi(&self) -> f64 {
        self.wall.backfill_phi_deg.clamp(0.0, 50.0)
    }

    fn height(&self) -> f64 {
        lateral_and_seismic::thrust_height(self.wall, self.wall.base_width)
    }

    /// ⚖️ The wall with and without its relieving surcharge.
    fn surcharges(&self) -> [f64; 2] {
        [self.wall.surcharge, self.wall.surcharge.min(0.0)]
    }

    /// 🌍️ Coefficient, its name, the horizontal thrust of soil and surcharge, the vertical thrust, the design friction angles and the inclination of the thrust.
    fn earth(&self, p: &AnnexParams, surcharge: f64) -> (f64, &'static str, (f64, f64), f64, f64, f64, f64) {
        let (wall, height) = (self.wall, self.height());
        let (batter, slope) = (wall.back_batter_deg.unwrap_or(0.0), wall.backfill_slope_deg.unwrap_or(0.0));
        let phi_d = (self.phi().to_radians().tan() / p.gamma_phi).atan().to_degrees();
        let delta_d = wall.wall_friction_deg.clamp(0.0, self.phi()).min(phi_d);
        let (k, tag) = part_1::earth_pressure_coefficient(phi_d, wall.earth_pressure_mode.as_str(), wall.ocr, delta_d, (batter, slope));
        let (e_g, e_q) = (0.5 * k * wall.backfill_gamma * height.powi(2), k * surcharge * height);
        let dr = if tag == "K0" { 0.0 } else { (delta_d + batter).to_radians() };
        (k, tag, (e_g * dr.cos(), e_q * dr.cos()), (e_g + e_q) * dr.sin(), phi_d, delta_d, dr)
    }

    /// 🏋️ Weight [N/m] of stem and base, buoyant below the groundwater.
    fn self_weight(&self) -> f64 {
        let (wall, gwl) = (self.wall, self.gwl);
        let gamma_c = wall.concrete_gamma.max(1_000.0);
        let gamma_c_prime = (gamma_c - 9_810.0).max(1_000.0);
        let stem_vol = wall.stem_thickness * (wall.height + wall.base_width);
        if gwl >= wall.height + wall.embedment {
            stem_vol * gamma_c
        } else if gwl <= 0.0 {
            stem_vol * gamma_c_prime
        } else {
            let stem_below_gwl = (wall.embedment - gwl).max(0.0).min(wall.height + wall.embedment);
            let frac_sub = (stem_below_gwl / (wall.height + wall.embedment).max(0.1)).clamp(0.0, 1.0);
            stem_vol * (gamma_c * (1.0 - frac_sub) + gamma_c_prime * frac_sub)
        }
    }

    /// ↔️ Design thrust, base resistance and characteristic passive force [N/m].
    fn sliding(&self, p: &AnnexParams, surcharge: f64) -> (f64, f64, f64) {
        let wall = self.wall;
        let gamma_p = if self.gwl < wall.embedment { (wall.backfill_gamma - 9_810.0).max(1_000.0) } else { wall.backfill_gamma };
        let (_, _, (e_ah_g, e_ah_q), e_av, phi_d, delta_d, _) = self.earth(p, surcharge);
        let h_d = design_actions(p, e_ah_g, e_ah_q) + design_maximum(p, wall.horizontal_permanent, 0.0);
        let r_base = part_1::sliding_resistance_with_params(wall.base_friction_deg.unwrap_or(self.phi()), 0.0, wall.vertical_permanent + self.self_weight() + e_av, wall.base_width, p, 0.0, 0.0, wall.backfill_gamma, false);
        (h_d, r_base, part_1::passive_earth_force_n(phi_d, gamma_p, wall.embedment, 1.0, delta_d))
    }

    /// 🔄️ Destabilising and stabilising design moment [N·m/m] about the toe with the factors they come from.
    fn overturning(&self, situation: &str, surcharge: f64) -> (f64, f64, UplParams) {
        let (wall, height) = (self.wall, self.height());
        let arm = wall.weight_arm.unwrap_or(wall.base_width / 2.0);
        let equ = resolve_upl_params(self.annex, situation);
        let project = resolve_params(self.approach, self.annex, situation);
        let (_, _, (e_soil, e_surcharge), e_av, ..) = self.earth(&AnnexParams { gamma_phi: project.gamma_phi.max(equ.gamma_equ_phi), ..project }, surcharge);
        let permanent = [e_soil * height / 3.0, wall.horizontal_permanent * wall.height / 2.0, -wall.vertical_permanent * arm, -self.self_weight() * arm, -e_av * wall.base_width];
        let (m_dst, m_stb) = equilibrium_effects(&equ, &permanent, &[e_surcharge * height / 2.0]);
        (m_dst, m_stb, equ)
    }

    /// ✅️ Whether the base holds in every situation with and without the surcharge.
    fn holds_its_base(&self, situations: &[String]) -> bool {
        let passive_share = catalogue::cited("9.5.passive-share").0;
        situations.iter().all(|situation| {
            let p = resolve_params(self.approach, self.annex, situation);
            self.surcharges().into_iter().all(|surcharge| {
                let (thrust, base, passive) = self.sliding(&p, surcharge);
                thrust <= base + passive_share * passive / p.gamma_r_e
            })
        })
    }

    /// ✅️ Whether the wall stands in every situation with and without the surcharge.
    fn stands_upright(&self, situations: &[String]) -> bool {
        situations.iter().all(|situation| {
            self.surcharges().into_iter().all(|surcharge| {
                let (overturning, restoring, _) = self.overturning(situation, surcharge);
                restoring >= overturning
            })
        })
    }
}

/// 🔩️ Checks the earth pressure, sliding and overturning of every retaining wall.
fn check_retaining_walls(
    doc: &En1997Snapshot,
    report: &mut CheckReport,
    approach: DesignApproach,
    annex: AnnexChoice,
    gwl: f64,
    part1: &str,
    part1054: &str,
    design_situations: &[String],
    scope: Scope<'_>,
) {
    for (_, wall) in doc.retaining_walls.iter().enumerate().filter(|(index, _)| scope.admits("retainingWalls", *index)) {
        let label = loc(&format!("Wall {}", wall.id), &format!("Wand {}", wall.id));
        let owner = missing_inputs::Owner { collection: "retainingWalls", id: &wall.id, en: label.en.clone(), de: label.de.clone(), annex };
        let needs = [
            owner.need("height", "wall height", "Wandhöhe", wall.height > 0.0),
            owner.need("backfillGamma", "backfill unit weight γ", "Wichte der Hinterfüllung γ", wall.backfill_gamma > 0.0),
        ];
        report.extend(owner.missing(owner.inputs("Inputs of the earth pressure", "Eingaben des Erddrucks"), CheckStatus::Fail, &needs));
        let phi_w = wall.backfill_phi_deg.clamp(0.0, 50.0);
        let geometry_fail = !(0.0..=50.0).contains(&wall.backfill_phi_deg) || !(0.0..=wall.backfill_phi_deg.clamp(0.0, 50.0)).contains(&wall.wall_friction_deg);
        let (batter, slope) = (wall.back_batter_deg.unwrap_or(0.0), wall.backfill_slope_deg.unwrap_or(0.0));
        let least_phi = design_situations.iter().map(|sit| resolve_params(approach, annex, sit).gamma_phi.max(resolve_upl_params(annex, sit).gamma_equ_phi)).fold(1.0, f64::max);
        let steepest = (phi_w.to_radians().tan() / least_phi).atan().to_degrees();
        report.extend(owner.missing(owner.catalogued("RW-01", "backfill_slope"), CheckStatus::Fail, &[missing_inputs::Need { path: if wall.backfill_slope_deg.is_some() { id_path("retainingWalls", &wall.id, "backfillSlopeDeg") } else { format!("retainingWalls[id={}]", wall.id) }, en: "slope of the ground behind the wall below the design friction angle of the backfill, a steeper one slides by itself", de: "Neigung des Geländes hinter der Wand unter dem Bemessungsreibungswinkel der Hinterfüllung, ein steileres rutscht von selbst", given: slope < steepest || slope == 0.0 }]));
        let height = lateral_and_seismic::thrust_height(wall, wall.base_width);
        let statics = WallStatics { wall, approach, annex, gwl };
        let cleared = |variant: &RetainingWall, check: fn(&WallStatics<'_>, &[String]) -> bool| verified_combinations(approach).into_iter().all(|approach| check(&WallStatics { wall: variant, approach, annex, gwl }, design_situations));
        let surcharges = statics.surcharges();
        let (passive_share, passive_rows) = catalogue::cited("9.5.passive-share");
        let mut wall_sit = doc.design_situation.as_str().to_string();
        let mut wall_u = -1.0f64;
        let mut surcharge = wall.surcharge;
        for sit in design_situations.iter() {
            let p = resolve_params(approach, annex, sit);
            for candidate in &surcharges {
                let (h_try, r_base, e_p_k) = statics.sliding(&p, *candidate);
                let r_try = r_base + passive_share * e_p_k / p.gamma_r_e;
                let u = if r_try > 1e-9 { h_try / r_try } else { 0.0 };
                if u > wall_u {
                    (wall_u, wall_sit, surcharge) = (u, sit.clone(), *candidate);
                }
            }
        }
        let p_project = resolve_params(approach, annex, &wall_sit);
        let (k_ep, k_label, _, _, phi_d, delta_d, delta_rad) = statics.earth(&p_project, surcharge);
        let (h_d, r_base, e_p_k) = statics.sliding(&p_project, surcharge);
        let r_passive = e_p_k / p_project.gamma_r_e;
        let r_slide = r_base + passive_share * r_passive;
        let regime_rows = if k_label == "Ka*" { catalogue::cited("9.5.2.increased-active-share").1 } else { Vec::new() };
        let passive_rows = if e_p_k > 0.0 { passive_rows } else { Vec::new() };
        let at_rest = [owner.need("ocr", "overconsolidation ratio OCR (1 for normally consolidated ground)", "Überkonsolidierungsgrad OCR (1 bei normalkonsolidiertem Boden)", wall.ocr != 0.0 || k_label == "Ka-Coulomb")];
        let path_b = id_path("retainingWalls", &wall.id, "baseWidth");
        let assumed = stand_ins::notes(&[stand_ins::level_ground(wall), stand_ins::base_friction(wall)].concat(), h_d <= r_slide);
        let mut slide = CheckResult::assess(
            format!("en1997.9.sliding.{}", wall.id),
            part1,
            ClauseId::new("EN 1997-1", "9", "9.7.3"),
            subject_entity(&wall.id, &path_b, &label.en, &label.de),
            loc("Retaining wall sliding", "Gleiten der Stützwand"),
        )
        .utilization(Quantity::new(QuantityKind::Force, h_d), Quantity::new(QuantityKind::Force, r_slide))
        .annex(annex)
        .explanation(loc(
            &format!("Sit={}; H_d={:.0} kN, R_slide={:.0} kN, {k_label}={:.3}, embed={:.2} m, γ_R,e={:.2}.{}", situation_short(&wall_sit), h_d/1000.0, r_slide/1000.0, k_ep, wall.embedment, p_project.gamma_r_e, assumed.en),
            &format!("Sit={}; H_d={:.0} kN, R_Gleiten={:.0} kN, {k_label}={}, Einbindung={} m, γ_R,e={}.{}", situation_short(&wall_sit), h_d/1000.0, r_slide/1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", k_ep)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", wall.embedment)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", p_project.gamma_r_e)), assumed.de),
        ));
        if h_d <= r_slide && !(stand_ins::level_ground(wall).iter().all(|value| value.open.is_none()) && stand_ins::base_friction(wall).is_empty()) {
            slide = slide.status(CheckStatus::UnverifiedBasis);
        }
        if h_d > r_slide {
            let path_h = id_path("retainingWalls", &wall.id, "height");
            let path_e = id_path("retainingWalls", &wall.id, "embedment");
            let reach = wall.base_width + WALL_REACH;
            let base = least_length(wall.base_width, reach, |base_width| cleared(&RetainingWall { base_width, ..wall.clone() }, |statics, situations| statics.holds_its_base(situations)));
            let base_subject = subject_entity(&wall.id, &path_b, &label.en, &label.de);
            slide = slide.remedy(match base {
                Some(width) => Remedy::at_least(base_subject, Quantity::length_m(wall.base_width), Quantity::length_m(width), loc("Widen wall base to raise sliding resistance.", "Sohlbreite erhöhen, um den Gleitwiderstand zu steigern.")),
                None => Remedy::advisory(base_subject, loc(&format!("No base up to {WALL_REACH:.0} m wider is enough on its own: raise the friction angle under the base or the weight of the wall as well."), &format!("Keine bis zu {WALL_REACH:.0} m breitere Sohle reicht allein aus: auch den Reibungswinkel unter der Sohle oder das Wandgewicht erhöhen."))),
            });
            let embedment = least_length(wall.embedment, wall.embedment + WALL_REACH, |embedment| cleared(&RetainingWall { embedment, ..wall.clone() }, |statics, situations| statics.holds_its_base(situations)));
            let embedment_subject = subject_entity(&wall.id, &path_e, &label.en, &label.de);
            slide = slide.remedy(match embedment {
                Some(depth) => Remedy::at_least(embedment_subject, Quantity::length_m(wall.embedment), Quantity::length_m(depth), loc("Increase wall embedment to raise passive resistance.", "Wand-Einbindung erhöhen, um den Passivwiderstand zu steigern.")),
                None => Remedy::advisory(embedment_subject, loc(&format!("No embedment up to {WALL_REACH:.0} m deeper is enough on its own."), &format!("Keine bis zu {WALL_REACH:.0} m tiefere Einbindung reicht allein aus."))),
            });
            let height = greatest_length(wall.height, LOWEST_WALL, |height| cleared(&RetainingWall { height, ..wall.clone() }, |statics, situations| statics.holds_its_base(situations)));
            let height_subject = subject_entity(&wall.id, &path_h, &label.en, &label.de);
            slide = slide.remedy(match height {
                Some(height) => Remedy::at_most(height_subject, Quantity::length_m(wall.height), Quantity::length_m(height), loc("Reduce retained height to lower active earth pressure.", "Stützhöhe reduzieren, um den aktiven Erddruck zu verringern.")),
                None => Remedy::advisory(height_subject, loc(&format!("No height down to {LOWEST_WALL:.1} m is enough on its own."), &format!("Keine Höhe bis hinunter zu {} m reicht allein aus.", semio_s_plugin_norm_compliance::german_number(format_args!("{LOWEST_WALL:.1}"))))),
            });
        }
        slide = slide.field("earth-pressure", station_fields::earth_pressure_profile(k_ep, wall.backfill_gamma, surcharge, height, delta_rad.cos(), if r_slide > 1e-9 { h_d / r_slide } else { 0.0 }));
        report.push(owner.resting_on(slide, if r_slide > 1e-9 { h_d / r_slide } else { f64::INFINITY }, &at_rest).ndps(&factor_ndp_ids(annex)).ndps(&passive_rows).ndps(&regime_rows).build());

        let path_mode = id_path("retainingWalls", &wall.id, "earthPressureMode");
        let path_move = id_path("retainingWalls", &wall.id, "wallMovement");
        let ka_r = part_1::ka_rankine(phi_w);
        let k0 = part_1::k0_jaky(phi_w, wall.ocr);
        let mode_key = wall.earth_pressure_mode.as_str().to_ascii_lowercase().replace(['-','_',' '], "");
        let move_key = wall.wall_movement.as_str().to_ascii_lowercase().replace(['-','_',' '], "");
        let mode_ok = matches!(mode_key.as_str(), "active" | "atrest" | "k0" | "increasedactive" | "ruhe");
        let move_ok = matches!(move_key.as_str(), "free" | "rigid" | "propped" | "gestuetzt" | "gestützt" | "steif" | "");
        let consistent = match move_key.as_str() {
            "free" | "" => true,
            "rigid" | "steif" | "propped" | "gestuetzt" | "gestützt" => matches!(mode_key.as_str(), "atrest" | "k0" | "increasedactive" | "ruhe"),
            _ => false,
        };
        let regime_fail = !mode_ok || !move_ok || !consistent;
        let regime = if matches!(move_key.as_str(), "free" | "") { EarthPressureMode::Active } else { EarthPressureMode::IncreasedActive };
        let agrees = yes_no(!regime_fail);
        let ((k_required, _), required_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1::earth_pressure_coefficient(phi_d, regime.as_str(), wall.ocr, delta_d, (batter, slope)));
        let mut ep = CheckResult::assess(
            format!("en1997.9.earthPressure.{}", wall.id),
            part1054,
            ClauseId::new("DIN 4085", "6", "6.1"),
            subject_entity(&wall.id, &path_mode, &label.en, &label.de),
            loc("Earth-pressure regime vs wall movement (DIN 4085)", "Erddruckansatz vs Wandbewegung (DIN 4085)"),
        )
        .utilization(Quantity::new(QuantityKind::Dimensionless, k_required), Quantity::new(QuantityKind::Dimensionless, k_ep))
        .annex(annex)
        .explanation(loc(
            &format!("Earth pressure: {}; wall: {}; {k_label}={:.3} against the minimum {k_required:.3} ({}) of the movement class (Ka,R={:.3}, K0={:.3}); utilisation K_required/K_used; consistent: {}.", wall.earth_pressure_mode.labels().label_en, wall.wall_movement.labels().label_en, k_ep, regime.labels().label_en, ka_r, k0, agrees.0),
            &format!("Erddruck: {}; Wand: {}; {k_label}={} gegen das Minimum {} ({}) der Bewegungsklasse (Ka,R={}, K0={}); Ausnutzung K_erf/K_ansatz; konsistent: {}.", wall.earth_pressure_mode.labels().label_de, wall.wall_movement.labels().label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", k_ep)), semio_s_plugin_norm_compliance::german_number(format_args!("{k_required:.3}")), regime.labels().label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", ka_r)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", k0)), agrees.1),
        ));
        if geometry_fail {
            let path_phi = id_path("retainingWalls", &wall.id, "backfillPhiDeg");
            let path_delta = id_path("retainingWalls", &wall.id, "wallFrictionDeg");
            ep = ep.status(CheckStatus::Fail).remedy(Remedy::at_most(
                subject_entity(&wall.id, &path_delta, &label.en, &label.de),
                Quantity::new(QuantityKind::Dimensionless, wall.wall_friction_deg),
                Quantity::new(QuantityKind::Dimensionless, phi_w),
                loc("Limit the wall friction to 0 ≤ δ ≤ φ′ (EN 1997-1 9.5.1).", "Wandreibung auf 0 ≤ δ ≤ φ′ begrenzen (EN 1997-1 9.5.1)."),
            )).remedy(Remedy::at_most(
                subject_entity(&wall.id, &path_phi, &label.en, &label.de),
                Quantity::new(QuantityKind::Dimensionless, wall.backfill_phi_deg),
                Quantity::new(QuantityKind::Dimensionless, 50.0),
                loc("Keep the backfill friction angle within 0°…50°.", "Reibungswinkel der Hinterfüllung im Bereich 0°…50° halten."),
            ));
        } else if !mode_ok || !move_ok {
            ep = ep.status(CheckStatus::Fail).remedy(Remedy::one_of(
                subject_entity(&wall.id, &path_mode, &label.en, &label.de),
                vec!["active".into(), "atRest".into(), "increasedActive".into()],
                loc("Select active, atRest, or increasedActive per DIN 4085.", "active, atRest oder increasedActive nach DIN 4085 wählen."),
            )).remedy(Remedy::one_of(
                subject_entity(&wall.id, &path_move, &label.en, &label.de),
                vec!["free".into(), "rigid".into(), "propped".into()],
                loc("Select free, rigid, or propped wall movement class.", "Wandbewegungsklasse free, rigid oder propped wählen."),
            ));
        } else if !consistent {
            ep = ep.status(CheckStatus::Fail).remedy(Remedy::one_of(
                subject_entity(&wall.id, &path_mode, &label.en, &label.de),
                if matches!(move_key.as_str(), "free" | "") {
                    vec!["active".into()]
                } else {
                    vec!["atRest".into(), "increasedActive".into()]
                },
                loc(
                    "Align earth-pressure mode with wall movement (DIN 4085 Table): free→active; rigid/propped→atRest or increasedActive.",
                    "Erddruckansatz an Wandbewegung anpassen (DIN 4085 Tabelle): frei→active; starr/gestützt→atRest oder increasedActive.",
                ),
            )).remedy(Remedy::one_of(
                subject_entity(&wall.id, &path_move, &label.en, &label.de),
                vec!["free".into(), "rigid".into(), "propped".into()],
                loc("Or change wall movement class to match the selected earth-pressure mode.", "Oder Wandbewegungsklasse dem gewählten Erddruckansatz anpassen."),
            ));
        }
        report.push(owner.resting_on(ep, if geometry_fail || regime_fail { f64::INFINITY } else { k_required / k_ep }, &at_rest).ndps(&factor_ndp_ids(annex)).ndps(&regime_rows).ndps(&required_rows).build());

        let ratio = |(m_dst, m_stb, _): &(f64, f64, UplParams)| if *m_stb > 1e-9 { m_dst / m_stb } else { f64::INFINITY };
        let (mut equ_sit, mut worst) = (doc.design_situation.as_str().to_string(), statics.overturning(doc.design_situation.as_str(), wall.surcharge));
        for sit in design_situations.iter() {
            for candidate in &surcharges {
                let next = statics.overturning(sit, *candidate);
                if ratio(&next) > ratio(&worst) {
                    (equ_sit, worst) = (sit.clone(), next);
                }
            }
        }
        let (m_dst, m_stb, equ) = worst;
        let path_e = id_path("retainingWalls", &wall.id, "embedment");
        let level = stand_ins::notes(&[stand_ins::level_ground(wall), stand_ins::weight_arm(wall)].concat(), m_stb >= m_dst);
        let mut ot = CheckResult::assess(
            format!("en1997.9.overturning.{}", wall.id),
            part1,
            ClauseId::new("EN 1997-1", "2", "2.4.7.2"),
            subject_entity(&wall.id, &path_e, &label.en, &label.de),
            loc("Retaining wall overturning (EQU)", "Kippen der Stützwand (EQU)"),
        )
        .minimum(Quantity::new(QuantityKind::Moment, m_stb), Quantity::new(QuantityKind::Moment, m_dst))
        .annex(annex)
        .explanation(loc(&format!("Sit={}; M_stb,d={:.0} kNm vs M_dst,d={:.0} kNm (γ_stb={:.2}, γ_dst={:.2}, γ_Q={:.2}, γ_φ={:.2}).{}", situation_short(&equ_sit), m_stb/1000.0, m_dst/1000.0, equ.gamma_equ_stb, equ.gamma_equ_dst, equ.gamma_equ_q, equ.gamma_equ_phi, level.en), &format!("Sit={}; M_stb,d={:.0} kNm gegen M_dst,d={:.0} kNm (γ_stb={}, γ_dst={}, γ_Q={}, γ_φ={}).{}", situation_short(&equ_sit), m_stb/1000.0, m_dst/1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", equ.gamma_equ_stb)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", equ.gamma_equ_dst)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", equ.gamma_equ_q)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", equ.gamma_equ_phi)), level.de)));
        if m_stb >= m_dst && !(stand_ins::level_ground(wall).iter().all(|value| value.open.is_none()) && stand_ins::weight_arm(wall).is_empty()) {
            ot = ot.status(CheckStatus::UnverifiedBasis);
        }
        if m_stb < m_dst {
            let subject = subject_entity(&wall.id, &path_b, &label.en, &label.de);
            let base = least_length(wall.base_width, wall.base_width + WALL_REACH, |base_width| cleared(&RetainingWall { base_width, ..wall.clone() }, |statics, situations| statics.stands_upright(situations)));
            ot = ot.remedy(match base {
                Some(width) => Remedy::at_least(subject, Quantity::length_m(wall.base_width), Quantity::length_m(width), loc("Widen base to increase restoring moment.", "Sohlbreite erhöhen, um das rückstellende Moment zu steigern.")),
                None => Remedy::advisory(subject, loc(&format!("No base up to {WALL_REACH:.0} m wider is enough on its own: raise the weight of the wall, or enter the lever arm of the weight that belongs to the wider base."), &format!("Keine bis zu {WALL_REACH:.0} m breitere Sohle reicht allein aus: Wandgewicht erhöhen oder den Hebelarm der Wandlast eingeben, der zur breiteren Sohle gehört."))),
            });
        }
        report.push(owner.resting_on(ot, if m_stb > 1e-9 { m_dst / m_stb } else { f64::INFINITY }, &at_rest).ndps(&factor_ndp_ids(annex)).ndps(&regime_rows).build());
        entity_catalogue_cases::check_wall_catalogue(doc, wall, report);
        lateral_and_seismic::check_wall(doc, wall, annex, report);
        let governing = report.checks.iter().find(|c| wall_u >= 0.0 && c.id == format!("en1997.9.sliding.{}", wall.id)).cloned();
        if let Some(governing) = governing {
            push_governing_situation_summary(report, format!("en1997.governing.situation.wall.{}", wall.id), part1, annex, subject_entity(&wall.id, &id_path("retainingWalls", &wall.id, "baseWidth"), &label.en, &label.de), &wall_sit, doc.design_approach, &governing);
        }
    }

    if doc.slopes.is_empty() && scope.part("slope-na") {
        report.push(
            CheckResult::assess("en1997.slope.na", part1, ClauseId::new("EN 1997-1", "11", "11.5"), SubjectRef::whole(loc("Project", "Projekt")), loc("Slope stability", "Böschungsbruch"))
                .not_applicable(loc("No slopes in the subject.", "Keine Böschungen im Gegenstand."))
                .annex(annex)
                .build(),
        );
    }
}

/// 🌀️ Where a slip circle comes from. The search always runs and its worst circle governs; a circle entered by the user adds rows of its own and never replaces the search.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CircleSource {
    Searched,
    Entered,
}

/// 🏷️ Row families of the plane check, searched and entered circle.
const PLANE_ROWS: [&str; 2] = ["en1997.11.bishop.", "en1997.11.bishop-entered."];

/// 🏷️ Row families of the extruded body, searched and entered circle.
const BODY_ROWS: [&str; 2] = ["en1997.11.bishop3d.", "en1997.11.bishop3d-entered."];

/// ⛰️ What the four stability rows of one slope share.
struct SlopeRows<'a> {
    slope: &'a semio_s_artifact_norm_en1997_model::Slope,
    layers: &'a [SoilLayer],
    annex: AnnexChoice,
    gwl: f64,
    part1: &'a str,
    geo3: AnnexParams,
    label: LocalizedCopy,
}

impl SlopeRows<'_> {
    fn subject(&self, field: &str) -> SubjectRef {
        subject_entity(&self.slope.id, &id_path("slopes", &self.slope.id, field), &self.label.en, &self.label.de)
    }

    fn start(&self, [searched, entered]: [&str; 2], source: CircleSource, subject: SubjectRef, title: LocalizedCopy) -> CheckBuilder {
        let missing_inputs::Verification { id, part, clause, title } = self.row([searched, entered], source, title);
        CheckResult::assess(id, part, clause, subject, title).annex(self.annex)
    }

    fn row(&self, [searched, entered]: [&str; 2], source: CircleSource, title: LocalizedCopy) -> missing_inputs::Verification {
        let (family, name) = match source {
            CircleSource::Searched => (searched, loc("worst slip circle of the search", "ungünstigster Gleitkreis der Suche")),
            CircleSource::Entered => (entered, loc("entered slip circle", "eingegebener Gleitkreis")),
        };
        missing_inputs::Verification { id: format!("{family}{}", self.slope.id), part: self.part1.into(), clause: ClauseId::new("EN 1997-1", "11", "11.5"), title: loc(&format!("{}, {}", title.en, name.en), &format!("{}, {}", title.de, name.de)) }
    }

    /// 🌀️ The circle in words, with what its row decides.
    fn circle_words(&self, source: CircleSource, [xc, yc, r]: [f64; 3]) -> LocalizedCopy {
        let role = match source {
            CircleSource::Searched if self.slope.circle_radius > 1e-6 => loc(" This circle governs; the entered circle has its own row.", " Dieser Kreis ist maßgebend; der eingegebene Kreis hat eine eigene Zeile."),
            CircleSource::Searched => loc("", ""),
            CircleSource::Entered => loc(" The entered circle alone does not verify the slope; the worst circle of the search governs.", " Der eingegebene Kreis allein weist die Böschung nicht nach; der ungünstigste Kreis der Suche ist maßgebend."),
        };
        loc(&format!(" Circle: centre ({xc:.2}, {yc:.2}) m, radius {r:.2} m.{}", role.en), &format!(" Kreis: Mittelpunkt ({}; {}) m, Radius {} m.{}", semio_s_plugin_norm_compliance::german_number(format_args!("{xc:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{yc:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{r:.2}")), role.de))
    }

    fn owner(&self) -> missing_inputs::Owner<'_> {
        missing_inputs::Owner { collection: "slopes", id: &self.slope.id, en: self.label.en.clone(), de: self.label.de.clone(), annex: self.annex }
    }

    /// 🕳️ The entries without which no factor of the slope counts: its angle, its length, which bounds the search, and a strength (φ′ or c′) of every layer above the lowest point of the circles. A circle in ground without strength has no factor and would drop out of the search.
    fn needs(&self, source: CircleSource) -> Vec<missing_inputs::Need> {
        let slope = self.slope;
        let lowest = match source {
            CircleSource::Searched => part_1::slope_search_depth(self.layers, slope.height, slope.angle_deg, slope.length),
            CircleSource::Entered => slope.height - slope.circle_centre_z + slope.circle_radius,
        };
        let owner = self.owner();
        let shape = [owner.need("angleDeg", "slope angle β", "Böschungswinkel β", slope.angle_deg != 0.0), owner.need("length", "slope length", "Böschungslänge", slope.length != 0.0)];
        let strengths = self.layers.iter().filter(|layer| layer.depth_top < lowest).map(|layer| missing_inputs::Need {
            path: id_path("layers", &layer.id, "phiPrimeDeg"),
            en: "strength of the soil layer, friction angle φ′ or cohesion c′",
            de: "Festigkeit der Bodenschicht, Reibungswinkel φ′ oder Kohäsion c′",
            given: layer.phi_prime_deg > 0.0 || layer.cohesion_effective > 0.0,
        });
        shape.into_iter().chain(strengths).collect()
    }

    /// ⛰️ The tested flatter angle as a remedy, or the statement that none is enough.
    fn flatter(&self, tested: Option<f64>) -> Remedy {
        match tested {
            Some(angle) => Remedy::at_most(
                self.subject("angleDeg"),
                Quantity::new(QuantityKind::Dimensionless, self.slope.angle_deg),
                Quantity::new(QuantityKind::Dimensionless, angle),
                loc("Flatten the slope angle to raise the factor of safety.", "Böschungswinkel abflachen, um die Sicherheit zu erhöhen."),
            ),
            None => Remedy::advisory(self.subject("angleDeg"), loc("No flatter angle that was tried is enough: improve the ground, lower the groundwater or reduce the load on the crest.", "Kein flacherer geprüfter Winkel reicht aus: Baugrund verbessern, Grundwasser absenken oder die Auflast auf der Böschungskrone verringern.")),
        }
    }

    /// 📐️ The plane check of the searched or the entered circle.
    fn plane(&self, source: CircleSource, stability: &part_1::SlopeStability, flatter: Option<f64>) -> CheckResult {
        let (slope, uncovered, fos) = (self.slope, stability.uncovered, stability.factor);
        let title = loc("Overall stability (Bishop slices / GEO-3)", "Gesamtstandsicherheit (Bishop-Lamellen / GEO-3)");
        let ground = || subject_entity(&slope.id, "layers", &self.label.en, &self.label.de);
        let deeper = || Remedy::advisory(ground(), loc(&format!("Enter the soil layers down to at least {uncovered:.2} m below the crest."), &format!("Die Bodenschichten bis mindestens {} m unter der Böschungskrone eingeben.", semio_s_plugin_norm_compliance::german_number(format_args!("{uncovered:.2}")))));
        let gap = loc(&format!("Slip circles reach {uncovered:.2} m below the crest, where no soil layer is entered; they have no factor."), &format!("Gleitkreise reichen {} m unter die Böschungskrone, wo keine Bodenschicht eingegeben ist; sie haben keinen Sicherheitswert.", semio_s_plugin_norm_compliance::german_number(format_args!("{uncovered:.2}"))));
        let (owner, needs) = (self.owner(), self.needs(source));
        let Some(circle) = stability.circle.filter(|_| fos.is_finite()) else {
            if let Some(open) = owner.missing(self.row(PLANE_ROWS, source, title.clone()), CheckStatus::UnverifiedBasis, &needs).filter(|_| uncovered <= 0.0) {
                return open;
            }
            let (subject, reason, remedy) = if uncovered > 0.0 {
                (ground(), gap, deeper())
            } else if source == CircleSource::Searched {
                let advice = loc("Check the height and angle of the slope and run the check again.", "Höhe und Winkel der Böschung prüfen und den Nachweis erneut ausführen.");
                (self.subject("angleDeg"), loc("the slip-circle search was cancelled or found no admissible circle.", "Gleitkreissuche abgebrochen oder kein zulässiger Gleitkreis gefunden."), Remedy::advisory(self.subject("angleDeg"), advice))
            } else {
                let advice = loc("Correct the entered slip circle, or enter the radius 0 to use the search alone.", "Den eingegebenen Gleitkreis berichtigen oder den Radius 0 eingeben und nur die Suche verwenden.");
                (self.subject("circleRadius"), loc("the entered circle cuts no sliding mass.", "Der eingegebene Kreis schneidet keinen Gleitkörper ab."), Remedy::advisory(self.subject("circleRadius"), advice))
            };
            return self.start(PLANE_ROWS, source, subject, title).evidence_only(CheckStatus::UnverifiedBasis).explanation(loc(&format!("Not verified: {}", reason.en), &format!("Nicht nachgewiesen: {}", reason.de))).remedy(remedy).build();
        };
        let (water, circle) = (water_table_words(stability.water), self.circle_words(source, circle));
        let other = part_1::SLOPE_WATER_TABLES.into_iter().find(|table| *table != stability.water).zip(stability.other).map_or_else(|| loc("", ""), |(table, factor)| {
            let words = water_table_words(table);
            loc(&format!("; {}: {factor:.2}", words.en), &format!("; {}: {}", words.de, semio_s_plugin_norm_compliance::german_number(format_args!("{factor:.2}"))))
        });
        let gap = if uncovered > 0.0 { loc(&format!(" {}", gap.en), &format!(" {}", gap.de)) } else { loc("", "") };
        let searched = match source {
            CircleSource::Searched => {
                let (thinnest, lowest) = (part_1::SLIP_LEAST_THICKNESS * slope.height, part_1::slope_search_depth(self.layers, slope.height, slope.angle_deg, slope.length));
                loc(&format!(" Searched: slip bodies at least {thinnest:.2} m thick, down to {lowest:.2} m below the crest."), &format!(" Gesucht: Gleitkörper ab {} m Dicke bis {} m unter der Böschungskrone.", semio_s_plugin_norm_compliance::german_number(format_args!("{thinnest:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{lowest:.2}"))))
            }
            CircleSource::Entered => loc("", ""),
        };
        let circle = loc(&format!("{}{}", circle.en, searched.en), &format!("{}{}", circle.de, searched.de));
        let load = stand_ins::notes(&stand_ins::crest_load(slope), fos >= 1.0);
        let mut check = self.start(PLANE_ROWS, source, self.subject("angleDeg"), title).minimum(Quantity::new(QuantityKind::Dimensionless, fos), Quantity::new(QuantityKind::Dimensionless, 1.0)).explanation(loc(
            &format!("FoS={fos:.2} (GEO-3 per EN 1997-1 §2.4.7.3.4 / DIN 1054 NA; slices by depth, governing layer {}, L={:.1} m, GWL={:.1} m, γ_φ={:.2}). Governing water table: {}{}.{}{}{}", slope.governing_layer_id, slope.length, self.gwl, self.geo3.gamma_phi, water.en, other.en, circle.en, gap.en, load.en),
            &format!("η={} (GEO-3 nach EN 1997-1 §2.4.7.3.4 / DIN 1054 NA; Lamellen nach Tiefe, maßgebende Schicht {}, L={} m, GW={} m, γ_φ={}). Maßgebender Wasserspiegel: {}{}.{}{}{}", semio_s_plugin_norm_compliance::german_number(format_args!("{fos:.2}")), slope.governing_layer_id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", slope.length)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", self.gwl)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", self.geo3.gamma_phi)), water.de, other.de, circle.de, gap.de, load.de),
        ));
        if fos < 1.0 {
            check = check.remedy(self.flatter(flatter));
        } else if uncovered > 0.0 {
            check = check.status(CheckStatus::UnverifiedBasis).remedy(deeper());
        } else if slope.crest_load.is_none() {
            check = check.status(CheckStatus::UnverifiedBasis);
        }
        if !stability.slices.is_empty() {
            check = check.field("slip-slice", station_fields::slip_slices(&stability.slices, if fos > 1e-9 { 1.0 / fos } else { 0.0 }));
        }
        owner.resting_on(check, 1.0 / fos, &needs).ndps(&factor_ndp_ids(self.annex)).build()
    }

    /// 🧱️ The extruded 3D slip body of a slope with a stated width ([`part_1::SlipBody`]). The method is an own simplification, so a factor of at least 1 stays unverified.
    fn extruded(&self, source: CircleSource, body: Option<part_1::SlipBody>, flatter: Option<f64>) -> CheckResult {
        let title = loc("Overall stability, extruded 3D slip body", "Gesamtstandsicherheit, extrudierter 3D-Gleitkörper");
        let check = self.start(BODY_ROWS, source, self.subject("width"), title);
        let Some(part_1::SlipBody { plane, gain, extruded, volume, circle, water }) = body else {
            return check
                .evidence_only(CheckStatus::UnverifiedBasis)
                .explanation(loc("Not verified: a width is entered, but the 2D check gives no factor to build on.", "Nicht nachgewiesen: Eine Breite ist eingegeben, aber der 2D-Nachweis liefert keine Sicherheit, auf der er aufbauen kann."))
                .remedy(Remedy::advisory(self.subject("width"), loc("Resolve the 2D check first: slope geometry, entered slip circle and soil layers. Or enter the width 0.", "Zuerst den 2D-Nachweis klären: Böschungsgeometrie, eingegebener Gleitkreis und Bodenschichten. Oder die Breite 0 eingeben.")))
                .build();
        };
        let load = stand_ins::notes(&stand_ins::crest_load(self.slope), extruded >= 1.0);
        let (water, circle, width) = (water_table_words(water), self.circle_words(source, circle), self.slope.width);
        let check = check.minimum(Quantity::new(QuantityKind::Dimensionless, extruded), Quantity::new(QuantityKind::Dimensionless, 1.0)).explanation(loc(
            &format!("F_3D = {extruded:.2} = F_2D {plane:.2} + {gain:.3} from the end faces; body width {width:.1} m, volume {volume:.0} m3, {}, GEO-3 factors.{} Our own simplification, not stated in EN 1997-1: the layered 2D factor of the same circle plus the cohesion of the layers the two end faces cut; friction on the end faces is left out.{}", water.en, circle.en, load.en),
            &format!("F_3D = {} = F_2D {} + {} aus den Stirnflächen; Körperbreite {} m, Volumen {volume:.0} m3, {}, GEO-3-Beiwerte.{} Eigene Vereinfachung, nicht in EN 1997-1 angegeben: 2D-Sicherheit desselben Gleitkreises im geschichteten Baugrund plus Kohäsion der Schichten, die die beiden Stirnflächen schneiden; Reibung an den Stirnflächen bleibt außer Ansatz.{}", semio_s_plugin_norm_compliance::german_number(format_args!("{extruded:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{plane:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{gain:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{width:.1}")), water.de, circle.de, load.de),
        ));
        let check = if extruded < 1.0 {
            check.remedy(self.flatter(flatter))
        } else {
            check.status(CheckStatus::UnverifiedBasis).remedy(Remedy::advisory(self.subject("width"), loc("Verify the three-dimensional effect with a recognised method, or enter the width 0 to rely on the 2D check.", "Die räumliche Wirkung mit einem anerkannten Verfahren nachweisen oder die Breite 0 eingeben und nur den 2D-Nachweis verwenden.")))
        };
        self.owner().resting_on(check, 1.0 / extruded, &self.needs(source)).ndps(&factor_ndp_ids(self.annex)).build()
    }
}

/// 💧 The water table of a slope in words.
pub fn water_table_words(water: WaterTable) -> LocalizedCopy {
    match water {
        WaterTable::Standing => loc("standing water in front of the slope", "freies Wasser vor der Böschung"),
        WaterTable::Horizontal => loc("horizontal groundwater level that leaves the ground at the slope face", "waagerechter Grundwasserspiegel, der an der Böschung austritt"),
        WaterTable::Parallel => loc("groundwater table following the ground surface", "Grundwasserspiegel parallel zur Geländeoberfläche"),
    }
}

/// ⛰️ Flattest slope [°] a remedy tries; the calculation goes no lower.
const FLATTEST_SLOPE: f64 = 3.0;

/// ⛰️ The steepest of nine flatter angles [°], tenths of the entered one rounded down to half degrees, that a bisection finds stable, itself tested; `None` when the flattest is not. Every try is a whole circle search, so there are five at most.
fn tested_angle(entered: f64, mut stable: impl FnMut(f64) -> bool) -> Option<f64> {
    let angles: Vec<f64> = (1..=9).map(|tenth| (entered * f64::from(tenth) / 5.0).floor() / 2.0).filter(|angle| *angle >= FLATTEST_SLOPE).collect();
    semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        let mut found = *angles.first().filter(|angle| stable(**angle))?;
        let (mut low, mut high) = (0, angles.len());
        while high - low > 1 {
            let middle = (low + high) / 2;
            if stable(angles[middle]) {
                (found, low) = (angles[middle], middle);
            } else {
                high = middle;
            }
        }
        Some(found)
    })
    .0
}

/// ⚙️ Checks the overall stability of every slope.
fn check_slopes(doc: &En1997Snapshot, report: &mut CheckReport, annex: AnnexChoice, gwl: f64, part1: &str, scope: Scope<'_>, step: &mut dyn FnMut(f32) -> bool) {
    for (_, slope) in doc.slopes.iter().enumerate().filter(|(index, _)| scope.admits("slopes", *index)) {
        let geo3 = DesignApproach::Geo3.annex_params(annex);
        let crest = part_1::design_crest_load(slope, &geo3);
        let label = loc(&format!("Slope {}", slope.id), &format!("Böschung {}", slope.id));
        let path_gov = id_path("slopes", &slope.id, "governingLayerId");
        let searched = part_1::slope_search(&doc.layers, &slope.governing_layer_id, slope.height, slope.angle_deg, slope.length, crest, gwl, geo3.gamma_phi, geo3.gamma_c, slope.width, step);
        let circle = [slope.circle_centre_x, slope.circle_centre_z, slope.circle_radius];
        let entered = (slope.circle_radius > 1e-6)
            .then(|| part_1::bishop_circle(&doc.layers, &slope.governing_layer_id, slope.height, slope.angle_deg, slope.length, crest, gwl, geo3.gamma_phi, geo3.gamma_c, slope.circle_centre_x, slope.circle_centre_z, slope.circle_radius))
            .flatten();
        let governing = entered.as_ref().or(searched.as_ref().map(|(plane, _)| plane)).map_or((part_1::SLOPE_WATER_TABLES[0], None), |stability| (stability.water, stability.circle));
        entity_catalogue_cases::keep_governing(doc, slope, governing);
        let flat_searched = searched.as_ref().filter(|(plane, _)| plane.factor < 1.0).and_then(|_| {
            tested_angle(slope.angle_deg, |angle| part_1::slope_stands(&doc.layers, &slope.governing_layer_id, slope.height, angle, slope.length, crest, gwl, geo3.gamma_phi, geo3.gamma_c, &mut |_| step(1.0)))
        });
        let flat_entered = entered.as_ref().filter(|plane| plane.factor < 1.0).and_then(|_| {
            tested_angle(slope.angle_deg, |angle| part_1::bishop_circle(&doc.layers, &slope.governing_layer_id, slope.height, angle, slope.length, crest, gwl, geo3.gamma_phi, geo3.gamma_c, slope.circle_centre_x, slope.circle_centre_z, slope.circle_radius).is_some_and(|plane| plane.factor >= 1.0))
        });
        if let Some((plane, body)) = &searched {
            let rows = SlopeRows { slope, layers: &doc.layers, annex, gwl, part1, geo3, label: label.clone() };
            report.push(rows.plane(CircleSource::Searched, plane, flat_searched));
            if slope.width > 1e-6 {
                report.push(rows.extruded(CircleSource::Searched, *body, flat_searched));
            }
            if let Some(plane) = &entered {
                report.push(rows.plane(CircleSource::Entered, plane, flat_entered));
                if slope.width > 1e-6 {
                    let body = part_1::SLOPE_WATER_TABLES
                        .into_iter()
                        .filter_map(|water| part_1::slip_body(&doc.layers, slope.height, slope.angle_deg, slope.length, crest, gwl, water, geo3.gamma_phi, geo3.gamma_c, circle, slope.width))
                        .min_by(|a, b| a.extruded.total_cmp(&b.extruded));
                    report.push(rows.extruded(CircleSource::Entered, body, flat_entered));
                }
            }
        } else {
            let choices: Vec<String> = doc.layers.iter().map(|l| l.id.clone()).collect();
            let st = CheckResult::assess(
                format!("en1997.11.bishop.{}", slope.id),
                part1,
                ClauseId::new("EN 1997-1", "11", "11.5"),
                subject_entity(&slope.id, &path_gov, &label.en, &label.de),
                loc("Overall stability (Bishop slices / GEO-3)", "Gesamtstandsicherheit (Bishop-Lamellen / GEO-3)"),
            )
            .utilization(Quantity::new(QuantityKind::Dimensionless, 0.0), Quantity::new(QuantityKind::Dimensionless, 1.0))
            .status(CheckStatus::Fail)
            .annex(annex)
            .explanation(loc(
                &format!("Governing layer id '{}' is missing or unknown — Bishop slices cannot run.", slope.governing_layer_id),
                &format!("Maßgebende Schicht-Id '{}' fehlt oder unbekannt — Bishop-Lamellen nicht möglich.", slope.governing_layer_id),
            ))
            .remedy(if choices.is_empty() {
                Remedy::at_least(
                    subject_entity(&slope.id, &path_gov, &label.en, &label.de),
                    Quantity::new(QuantityKind::Dimensionless, 0.0),
                    Quantity::new(QuantityKind::Dimensionless, 1.0),
                    loc("Add a soil layer and choose it as the governing layer of the slope.", "Bodenschicht anlegen und als maßgebende Schicht der Böschung wählen."),
                )
            } else {
                Remedy::one_of(
                    subject_entity(&slope.id, &path_gov, &label.en, &label.de),
                    choices,
                    loc("Choose an existing layer as the governing layer of the slope.", "Eine bestehende Schicht als maßgebende Schicht der Böschung wählen."),
                )
            });
            report.push(st.ndps(&factor_ndp_ids(annex)).build());
        }
        entity_catalogue_cases::check_slope_catalogue(doc, slope, annex, gwl, governing, report);
    }

    if doc.uplift_cases.is_empty() && scope.part("upl-na") {
        report.push(
            CheckResult::assess("en1997.upl.na", part1, ClauseId::new("EN 1997-1", "10", "10.2"), SubjectRef::whole(loc("Project", "Projekt")), loc("Uplift / heave", "Aufschwimmen / hydraulischer Grundbruch"))
                .not_applicable(loc("No uplift/heave cases in the subject.", "Keine Aufschwimm-/HYD-Fälle im Gegenstand."))
                .annex(annex)
                .build(),
        );
    }
}

/// 🧲️ Checks the buoyancy uplift of every uplift case.
fn check_uplift(doc: &En1997Snapshot, report: &mut CheckReport, annex: AnnexChoice, gwl: f64, part1: &str, design_situations: &[String], scope: Scope<'_>) {
    for (_, u) in doc.uplift_cases.iter().enumerate().filter(|(index, _)| scope.admits("upliftCases", *index)) {
        let label = loc(&format!("Uplift {}", u.id), &format!("Aufschwimmen {}", u.id));
        let variable = uplift_variable(u, annex);
        let pore_given = u.pore_pressure > 1.0;
        let pore = u.pore_pressure.max(0.0);
        let mut upl_sit = doc.design_situation.as_str().to_string();
        let mut upl_u = -1.0f64;
        let mut upl_p = resolve_upl_params(annex, doc.design_situation.as_str());
        for sit in design_situations.iter() {
            let p = resolve_upl_params(annex, sit);
            let stab_try = u.permanent_stabilizing * p.gamma_g_stb;
            let dest_try = p.gamma_g_dst * u.permanent_destabilizing.max(0.0) + p.gamma_q_dst * variable;
            let u_try = if stab_try > 1e-9 { dest_try / stab_try } else { 0.0 };
            if u_try > upl_u {
                upl_u = u_try;
                upl_sit = sit.clone();
                upl_p = p;
            }
        }
        let stab = u.permanent_stabilizing * upl_p.gamma_g_stb;
        let dest = upl_p.gamma_g_dst * u.permanent_destabilizing.max(0.0) + upl_p.gamma_q_dst * variable;
        let path_s = id_path("upliftCases", &u.id, "permanentStabilizing");
        let mut upl = CheckResult::assess(
            format!("en1997.10.upl.{}", u.id),
            part1,
            ClauseId::new("EN 1997-1", "10", "10.2"),
            subject_entity(&u.id, &path_s, &label.en, &label.de),
            loc("Uplift equilibrium (UPL)", "Aufschwimmen (UPL)"),
        )
        .minimum(Quantity::new(QuantityKind::Force, stab), Quantity::new(QuantityKind::Force, dest))
        .annex(annex)
        .explanation(loc(
            &format!("G_stb,d={:.0} kN vs V_dst,d={:.0} kN (γ_stb={:.2}, γ_dst={:.2}/γ_Q={:.2}).", stab/1000.0, dest/1000.0, upl_p.gamma_g_stb, upl_p.gamma_g_dst, upl_p.gamma_q_dst),
            &format!("G_stb,d={:.0} kN gegen V_dst,d={:.0} kN (γ_stb={}, γ_dst={}/γ_Q={}).", stab/1000.0, dest/1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", upl_p.gamma_g_stb)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", upl_p.gamma_g_dst)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", upl_p.gamma_q_dst))),
        ));
        if stab < dest {
            let g_req = dest / upl_p.gamma_g_stb.max(0.5);
            upl = upl.remedy(Remedy::at_least(
                subject_entity(&u.id, &path_s, &label.en, &label.de),
                Quantity::new(QuantityKind::Force, u.permanent_stabilizing),
                Quantity::new(QuantityKind::Force, g_req),
                loc(&format!("Increase permanent stabilizing force to at least {:.0} kN.", g_req/1000.0), &format!("Ständige stabilisierende Einwirkung auf mindestens {:.0} kN erhöhen.", g_req/1000.0)),
            ));
        }
        let owner = missing_inputs::Owner { collection: "upliftCases", id: &u.id, en: label.en.clone(), de: label.de.clone(), annex };
        let permanent = owner.need("permanentDestabilizing", "permanent destabilising action", "ständige destabilisierende Einwirkung", u.permanent_destabilizing != 0.0);
        let variable = u.variable_actions.iter().map(|action| missing_inputs::variable_load(format!("upliftCases[id={}].variableActions[id={}].destabilizing", u.id, action.id), action.destabilizing != 0.0));
        let destabilizing: Vec<missing_inputs::Need> = std::iter::once(permanent).chain(variable).collect();
        report.push(owner.resting_on(upl, if stab > 1e-9 { dest / stab } else { f64::INFINITY }, &destabilizing).ndps(&factor_ndp_ids(annex)).ndps(&accompanying_rows(&u.variable_actions)).build());

        let hyd_p = design_situations.iter().map(|sit| resolve_upl_params(annex, sit)).fold(resolve_upl_params(annex, doc.design_situation.as_str()), |worst, p| if p.gamma_hyd / p.gamma_hyd_stb > worst.gamma_hyd / worst.gamma_hyd_stb { p } else { worst });
        let sigma_d = u.total_stress * hyd_p.gamma_hyd_stb;
        let u_d = pore * hyd_p.gamma_hyd;
        let path_t = id_path("upliftCases", &u.id, "totalStress");
        let mut hyd = CheckResult::assess(
            format!("en1997.10.hyd.{}", u.id),
            part1,
            ClauseId::new("EN 1997-1", "10", "10.3"),
            subject_entity(&u.id, &path_t, &label.en, &label.de),
            loc("Hydraulic heave (HYD)", "Hydraulischer Grundbruch (HYD)"),
        )
        .minimum(Quantity::new(QuantityKind::Pressure, sigma_d), Quantity::new(QuantityKind::Pressure, u_d))
        .annex(annex)
        .explanation(loc(
            &format!("σ={:.0} kPa vs u_d={:.0} kPa (γ_HYD={:.2}, GWL={:.1} m).", sigma_d/1000.0, u_d/1000.0, hyd_p.gamma_hyd, gwl),
            &format!("σ={:.0} kPa gegen u_d={:.0} kPa (γ_HYD={}, GW={} m).", sigma_d/1000.0, u_d/1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", hyd_p.gamma_hyd)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", gwl))),
        ));
        if sigma_d < u_d {
            hyd = hyd.remedy(Remedy::at_least(
                subject_entity(&u.id, &path_t, &label.en, &label.de),
                Quantity::new(QuantityKind::Pressure, u.total_stress),
                Quantity::new(QuantityKind::Pressure, u_d / hyd_p.gamma_hyd_stb.max(0.5)),
                loc("Increase total stress or lower groundwater / pore pressure.", "Totalspannung erhöhen oder Grundwasser / Porenwasserdruck absenken."),
            )).remedy(Remedy::at_most(
                subject_entity(&u.id, &id_path("upliftCases", &u.id, "porePressure"), &label.en, &label.de),
                Quantity::new(QuantityKind::Pressure, u.pore_pressure),
                Quantity::new(QuantityKind::Pressure, sigma_d / hyd_p.gamma_hyd.max(0.5)),
                loc("Lower the pore pressure at the base.", "Porenwasserdruck an der Sohle absenken."),
            ));
        }
        if pore_given {
            if semio_s_plugin_norm_compliance::within_limit(u_d / sigma_d.max(1e-9)) {
                hyd = hyd.status(CheckStatus::UnverifiedBasis).explanation(loc(
                    &format!("σ={:.0} kPa vs u_d={:.0} kPa (γ_HYD={:.2}). The pore pressure is entered and not checked: the document has no base depth to compare it with the groundwater level.", sigma_d / 1000.0, u_d / 1000.0, hyd_p.gamma_hyd),
                    &format!("σ={:.0} kPa gegen u_d={:.0} kPa (γ_HYD={}). Der Porenwasserdruck ist eingegeben und nicht geprüft: Im Dokument fehlt die Sohltiefe für den Vergleich mit dem Grundwasserstand.", sigma_d / 1000.0, u_d / 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", hyd_p.gamma_hyd))),
                ));
            }
            report.push(hyd.ndps(&factor_ndp_ids(annex)).build().citing(&[]));
        } else {
            let heave = missing_inputs::Verification { id: format!("en1997.10.hyd.{}", u.id), part: part1.into(), clause: ClauseId::new("EN 1997-1", "10", "10.3"), title: loc("Hydraulic heave (HYD)", "Hydraulischer Grundbruch (HYD)") };
            let pore = owner.need("porePressure", "pore pressure at the base", "Porenwasserdruck an der Sohle", false);
            if u.total_stress == 0.0 {
                report.extend(owner.zero_or_forgotten(heave, &[owner.need("totalStress", "total stress at the base", "Totalspannung an der Sohle", false), pore]));
            } else {
                report.extend(owner.missing(heave, CheckStatus::UnverifiedBasis, &[pore]));
            }
        }
        entity_catalogue_cases::check_uplift_catalogue(doc, u, report);
        let governing = report.checks.iter().find(|c| upl_u >= 0.0 && c.id == format!("en1997.10.upl.{}", u.id)).cloned();
        if let Some(governing) = governing {
            push_governing_situation_summary(report, format!("en1997.governing.situation.uplift.{}", u.id), part1, annex, subject_entity(&u.id, &path_s, &label.en, &label.de), &upl_sit, doc.design_approach, &governing);
        }
    }
}

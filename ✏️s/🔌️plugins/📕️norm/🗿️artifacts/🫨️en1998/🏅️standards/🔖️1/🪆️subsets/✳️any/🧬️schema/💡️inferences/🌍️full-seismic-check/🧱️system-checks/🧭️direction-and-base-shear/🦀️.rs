//! 🧭️ Direction and base shear checks: the analysis direction and the seismic base shear of one structural system. See [`super`].

use super::*;
use semio_s_artifact_norm_en1998_schema::building_effects::{self, GroundMotion};
use semio_s_artifact_norm_en1998_schema::lateral_effects::LateralEffects;
use semio_s_plugin_norm_compliance::record_ndp_reads;

/// 🏗️ The system type, material and ductility class of a system in words.
fn kind_of(system: &semio_s_artifact_norm_en1998_model::En1998System) -> (String, String) {
    use semio_s_artifact_norm_en1998_model::{DuctilityClass, StructuralMaterial, SystemType};
    let (type_en, type_de) = match system.system_type {
        SystemType::Frame => ("frame", "Rahmen"),
        SystemType::Wall => ("wall", "Wand"),
        SystemType::Dual => ("dual system", "Mischsystem"),
        SystemType::Masonry => ("masonry", "Mauerwerk"),
    };
    let (material_en, material_de) = match system.material {
        StructuralMaterial::Rc => ("reinforced concrete", "Stahlbeton"),
        StructuralMaterial::Steel => ("steel", "Stahl"),
        StructuralMaterial::Composite => ("composite", "Verbund"),
        StructuralMaterial::Timber => ("timber", "Holz"),
        StructuralMaterial::Masonry => ("masonry", "Mauerwerk"),
    };
    let class = match system.ductility_class {
        DuctilityClass::Dcl => "DCL",
        DuctilityClass::Dcm => "DCM",
        DuctilityClass::Dch => "DCH",
    };
    (format!("{type_en}, {material_en}, {class}"), format!("{type_de}, {material_de}, {class}"))
}

/// ⚖️ Registry row of the least share of the total mass the considered modes must excite (EN 1998-1 4.3.3.3.1(3)).
const MODAL_MASS_SHARE: &str = "ndp.en1998.en1.modal.min-mass-participation";

/// 🪶️ Largest permanent load of the lowest storey for which the lateral force method gives F_b ≤ V_Rd, with the mass and the period of the lighter building (EN 1998-1 4.3.3.2.2); `None` when even an unloaded storey does not suffice.
fn largest_lowest_load(building: &semio_s_artifact_norm_en1998_model::En1998Building, system: &semio_s_artifact_norm_en1998_model::En1998System, ground: &GroundMotion) -> Option<f64> {
    let count = building.storeys.len();
    let mut lighter = building.clone();
    let mut carries = |load: f64| {
        lighter.storeys[0].permanent_gk_n = load;
        let masses: Vec<f64> = lighter.storeys.iter().enumerate().map(|(i, storey)| part_1::storey_seismic_mass_kg(storey, i + 1 == count)).collect();
        let t1 = building_effects::periods(&lighter, &masses).of(system.direction);
        part_1::design_base_shear(Some(system), building.elevation_regular, count, masses.iter().sum(), t1, ground.a_g, ground.gamma_i, ground.s, ground.tb, ground.tc, ground.td).f_b <= system.base_shear_resistance_n
    };
    if !carries(0.0) {
        return None;
    }
    let (mut low, mut high) = (0.0, building.storeys[0].permanent_gk_n);
    for _ in 0..48 {
        let mid = 0.5 * (low + high);
        if carries(mid) { low = mid } else { high = mid }
    }
    (low > 0.0).then_some(low)
}

/// 🧭 Checks that the analysis direction of the system is known and unique.
pub fn check_system_direction(
    annex: AnnexChoice,
    report: &mut CheckReport,
    building: &semio_s_artifact_norm_en1998_model::En1998Building,
    bid: &str,
    bpath: &str,
    system: &semio_s_artifact_norm_en1998_model::En1998System,
) {
    {
        let dup = building
            .systems
            .iter()
            .filter(|s| s.direction == system.direction)
            .count()
            > 1;
        let mut dch = CheckResult::assess(
            format!("en1998.1.{bid}.{}.direction", system.id),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "4.3.3.2.1"),
            SubjectRef::new(bid, format!("{}.systems[id={}].direction", bpath, system.id), lc(&system.id, &system.id)),
            lc("Horizontal analysis direction", "Horizontale Analyserichtung"),
        )
        .status(if dup { semio_s_plugin_norm_compliance::CheckStatus::Fail } else { semio_s_plugin_norm_compliance::CheckStatus::Pass })
        .annex(annex)
        .explanation(lc(
            &format!("Direction {}; declared for more than one system: {}", system.direction.token(), names::yes_no(dup).0),
            &format!("Richtung {}; für mehr als ein System angegeben: {}", system.direction.token(), names::yes_no(dup).1),
        ));
        if dup {
            dch = dch.remedy(Remedy::exactly(
                SubjectRef::new(bid, format!("{}.systems[id={}].direction", bpath, system.id), lc("Direction", "Richtung")),
                q_dim(0.0),
                q_dim(1.0),
                lc(
                    "Assign unique orthogonal directions x and y to resisting systems.",
                    "Den Aussteifungssystemen eindeutige orthogonale Richtungen x und y zuweisen.",
                ),
            ));
        }
        report.push(dch.build());
    }
}

/// 🪨 Checks the behaviour factor, the design spectrum and the base shear of the system against its resistance.
pub fn check_system_base_shear(
    annex: AnnexChoice,
    report: &mut CheckReport,
    gamma_i: f64,
    a_g: f64,
    s: f64,
    tb: f64,
    tc: f64,
    td: f64,
    building: &semio_s_artifact_norm_en1998_model::En1998Building,
    bid: &str,
    bpath: &str,
    masses: &[f64],
    heights: &[f64],
    total_mass: f64,
    t1: f64,
    system: &semio_s_artifact_norm_en1998_model::En1998System,
    demand_ndps: &[&'static str],
) -> (f64, LateralEffects, Vec<&'static str>) {
    let (base, q_ndps) = record_ndp_reads(|| part_1::design_base_shear(Some(system), building.elevation_regular, building.storeys.len(), total_mass, t1, a_g, gamma_i, s, tb, tc, td));
    let part_1::DesignBaseShear { q, q_max, q_design, s_d, lambda, .. } = base;
    let (effects, effect_ndps) = record_ndp_reads(|| building_effects::of(building, system.direction, &base, masses, heights, GroundMotion { a_g, gamma_i, s, tb, tc, td }));
    let effects = effects.unwrap_or_else(|| LateralEffects::unknown(masses.len()));
    let f_b = effects.base_shear_n;
    let spath = format!("{}.systems[id={}]", bpath, system.id);

    {
        let ok = semio_s_plugin_norm_compliance::within_limit(q / q_max);
        let kind = kind_of(system);
        let mut c = CheckResult::assess(
            format!("en1998.1.{bid}.{}.qLimit", system.id),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "5.2.2.2"),
            SubjectRef::new(bid, format!("{spath}.q0"), lc(
        &format!("System {}", system.id),
        &format!("Nachweis: System {}", system.id),
    )),
            lc("Behaviour factor q within tabulated limit", "Verhaltensbeiwert q innerhalb Tabellengrenze"),
        )
        .utilization(q_dim(if ok { q.min(q_max) } else { q }), q_dim(q_max))
        .ndps(&q_ndps.iter().copied().filter(|id| *id != part_1::ELEVATION_Q_FACTOR).collect::<Vec<_>>())
        .annex(annex)
        .explanation(lc(
            &format!("q={q:.2} from q0={:.2}·αu/α1·kw; q_max={q_max:.2} for {}", system.q0, kind.0),
            &format!("q={} aus q0={}·αu/α1·kw; q_max={} für {}", semio_s_plugin_norm_compliance::german_number(format_args!("{q:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", system.q0)), semio_s_plugin_norm_compliance::german_number(format_args!("{q_max:.2}")), kind.1),
        ));
        if !ok {
            let req_q0 = (q_max / (system.alpha_u_over_alpha_1 * system.k_w).max(1e-9)).max(1.0);
            c = c.remedy(Remedy::at_most(
                SubjectRef::new(bid, format!("{spath}.q0"), lc("q₀", "q₀")),
                q_dim(system.q0),
                q_dim(req_q0),
                lc(&format!("Reduce q0 to at most {req_q0:.2} so q ≤ {q_max:.2}.",), &format!("q0 auf höchstens {} senken, damit q ≤ {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{req_q0:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{q_max:.2}")))),
            ));
        }
        report.push(c.build());
    }

    let shear_ndps = [demand_ndps, &q_ndps, &effect_ndps].concat();
    let modal = modal_needs(building, Some(system));
    if building_effects::is_modal(building) {
        report.push(modal_mass_check(annex, bid, &spath, system, &effects, &modal).ndp(MODAL_MASS_SHARE).ndps(&effect_ndps).build());
    }
    let basis = match &effects.modes {
        Some(modes) => lc(
            &format!("modal response spectrum analysis with {} modes, T1={:.3} s, {}, q={q_design:.2}", modes.periods_s.len(), modes.periods_s[0], modes.combination.token()),
            &format!("modales Antwortspektrenverfahren mit {} Eigenformen, T1={} s, {}, q={}", modes.periods_s.len(), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", modes.periods_s[0])), modes.combination.token(), semio_s_plugin_norm_compliance::german_number(format_args!("{q_design:.2}"))),
        ),
        None => lc(
            &format!("lateral force method, Sd(T1={t1:.3}s)={s_d:.3} m/s², λ={lambda:.2}, q={q_design:.2}"),
            &format!("vereinfachtes Antwortspektrenverfahren, Sd(T1={}s)={} m/s², λ={}, q={}", semio_s_plugin_norm_compliance::german_number(format_args!("{t1:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{s_d:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{lambda:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{q_design:.2}"))),
        ),
    };
    let mut shear = CheckResult::assess(
        format!("en1998.1.{bid}.{}.baseShear", system.id),
        "DIN EN 1998-1",
        ClauseId::new("EN 1998-1", "1", "4.3.3.2.2"),
        SubjectRef::new(bid, format!("{spath}.baseShearResistanceN"), lc(
        &format!("System {}", system.id),
        &format!("Nachweis: System {}", system.id),
    )),
        lc("Seismic base shear F_b ≤ V_Rd", "Erdbeben-Querkraft F_b ≤ V_Rd"),
    )
    .utilization(q_force(f_b), floor_limit(q_force(system.base_shear_resistance_n)))
    .annex(annex)
    .explanation(with_soil_factor_note(lc(
        &format!("Direction {}, {}: F_b={f_b:.0} N, V_Rd={:.0} N", system.direction.token(), basis.en, system.base_shear_resistance_n),
        &format!("Richtung {}, {}: F_b={f_b:.0} N, V_Rd={:.0} N", system.direction.token(), basis.de, system.base_shear_resistance_n),
    ), &shear_ndps));
    if f_b > system.base_shear_resistance_n {
        let req_v = f_b;
        shear = shear
            .remedy(Remedy::at_least(
                SubjectRef::new(bid, format!("{spath}.baseShearResistanceN"), lc("Base shear resistance", "Querkrafttragfähigkeit")),
                q_force(system.base_shear_resistance_n),
                q_force(req_v),
                lc(&format!("Increase V_Rd from {:.0} N to at least {:.0} N (or add walls).", system.base_shear_resistance_n, req_v), &format!("V_Rd von {:.0} N auf mindestens {:.0} N erhöhen (oder Wände ergänzen).", system.base_shear_resistance_n, req_v)),
            ));
        if let Some(lowest) = building.storeys.first().filter(|lowest| effects.modes.is_none() && lowest.permanent_gk_n > 0.0) {
            let target = SubjectRef::new(bid, format!("{bpath}.storeys[id={}].permanentGkN", lowest.id), lc("Permanent G_k", "Ständige Einwirkung G_k"));
            let ground = GroundMotion { a_g, gamma_i, s, tb, tc, td };
            shear = shear.remedy(match record_ndp_reads(|| largest_lowest_load(building, system, &ground)).0 {
                Some(load) => Remedy::at_most(
                    target,
                    q_force(lowest.permanent_gk_n),
                    q_force(load),
                    lc(&format!("Reduce the permanent load of storey {} to at most {:.0} N; the shorter period of the lighter building is included.", lowest.id, load.floor()), &format!("Ständige Last des Geschosses {} auf höchstens {:.0} N verringern; die kürzere Periode des leichteren Gebäudes ist berücksichtigt.", lowest.id, load.floor())),
                ),
                None => Remedy::advisory(
                    target,
                    lc(&format!("A lighter storey {} alone does not suffice: reduce the mass of several storeys or raise the resistance.", lowest.id), &format!("Ein leichteres Geschoss {} allein reicht nicht aus: Masse mehrerer Geschosse verringern oder den Widerstand erhöhen.", lowest.id)),
                ),
            });
        }
    }

    let coefficient = (building.t1_method == semio_s_artifact_norm_en1998_model::T1Method::Ct).then(|| Need::new(bid, bpath, "ct", "coefficient C_t of the fundamental period", "Beiwert C_t der Grundperiode", building.ct));
    let storeys = Need::new(bid, bpath, "storeys", "storeys of the building", "Geschosse des Gebäudes", building.storeys.len() as f64);
    let loads = building.storeys.iter().flat_map(|storey| {
        let path = format!("{bpath}.storeys[id={}]", storey.id);
        [
            Need::new(bid, &path, "permanentGkN", &format!("permanent load of storey {}", storey.id), &format!("ständige Last des Geschosses {}", storey.id), storey.permanent_gk_n),
            Need::new(bid, &path, "heightM", &format!("height of storey {}", storey.id), &format!("Höhe des Geschosses {}", storey.id), storey.height_m),
        ]
    });
    report.push(require(open(shear, &modal), &std::iter::once(storeys).chain(coefficient).chain(loads).collect::<Vec<_>>()).ndps(&shear_ndps).build());
    (q, effects, shear_ndps)
}

/// 🎼️ Checks that the modes of the analysis excite at least 90 % of the mass (EN 1998-1 4.3.3.3.1(3)).
fn modal_mass_check(annex: AnnexChoice, bid: &str, spath: &str, system: &semio_s_artifact_norm_en1998_model::En1998System, effects: &LateralEffects, needs: &[Need]) -> semio_s_plugin_norm_compliance::CheckBuilder {
    let (share, listed, rule) = effects.modes.as_ref().map_or((0.0, String::new(), ""), |modes| {
        let listed = modes.periods_s.iter().zip(&modes.mass_shares).map(|(t, m)| format!("{t:.3} s/{:.1} %", m * 100.0)).collect::<Vec<_>>().join(", ");
        (modes.mass_shares.iter().sum(), listed, modes.combination.token())
    });
    let listed_de = semio_s_plugin_norm_compliance::german_number(listed.replace(", ", "; "));
    let check = CheckResult::assess(
        format!("en1998.1.{bid}.{}.modalMass", system.id),
        "DIN EN 1998-1",
        ClauseId::new("EN 1998-1", "1", "4.3.3.3.1"),
        SubjectRef::new(bid, spath, lc(&system.id, &system.id)),
        lc("Effective modal mass at least 90 %", "Effektive modale Masse mindestens 90 %"),
    )
    .utilization(q_dim(semio_s_plugin_norm_compliance::ndp_number(MODAL_MASS_SHARE, annex)), floor_limit(q_dim(share)))
    .annex(annex)
    .explanation(lc(
        &format!("Period/effective mass of the modes: {listed}; together {:.1} % of the mass, combined by {rule}.", share * 100.0),
        &format!("Periode/effektive Masse der Eigenformen: {listed_de}; zusammen {} % der Masse, überlagert nach {rule}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", share * 100.0))),
    ));
    if effects.modes.is_some() || needs.iter().any(|need| !need.is_met()) {
        return open(check, needs);
    }
    outside_model(check, lc("the storey masses and stiffnesses give no modes.", "Die Massen und Steifigkeiten der Geschosse ergeben keine Eigenformen.")).remedy(Remedy::advisory(
        SubjectRef::new(bid, spath, lc(&system.id, &system.id)),
        lc("Check the loads and the stiffness of every storey.", "Lasten und Steifigkeit jedes Geschosses prüfen."),
    ))
}

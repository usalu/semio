//! 🔥️ Fire (EN 1994-1-2) and bridge (EN 1994-2) checks (C-44..C-54).

use semio_s_artifact_norm_en1994_compliance_shared::*;

/// 🗯️ Registry id of the load ratio η_fi for a beam without a demand at ambient temperature: an own assumption without a source, never a proof.
const ASSUMED_FIRE_LOAD_RATIO: &str = "ndp.en1994.1-2.assumed-fire-load-ratio";

/// 🔖️ Registry ids (`ndp.en1994.*`) of the unverified composite-column fire constants.
const FIRE_NDPS: &[&str] = &[
    "ndp.en1994.1-2.kc-theta",
    "ndp.en1994.1-2.eps-c1-theta",
    "ndp.en1994.1-2.ke-theta",
    "ndp.en1994.1-2.concrete-conduction",
    "ndp.en1994.1-2.surface-exchange",
    "ndp.en1994.1-2.stiffness-phi",
    "ndp.en1994.1-2.buckling-curve",
    "ndp.en1994.1-2.interaction",
    "ndp.en1994.1-2.tables",
    "ndp.en1994.1-2.rho-concrete",
];

/// 🔖️ Registry ids (`ndp.en1994.*`) of the unverified bridge girder constants.
const BRIDGE_NDPS: &[&str] = &[
    "ndp.en1994.2.shear-lag",
    "ndp.en1994.2.rebar-fatigue-range",
];

/// 🔖️ Registry ids (`ndp.en1994.*`) of the unverified girder detailing constants (C-54).
const DETAIL_NDPS: &[&str] = &[
    "ndp.en1994.2.stud-edge-distance",
    "ndp.en1994.2.stud-cross-spacing",
    "ndp.en1994.2.min-transverse-reinforcement",
    "ndp.en1994.2.end-plate-bearing",
];

fn ins_ref(owner: &str) -> SubjectRef {
    SubjectRef::new(owner, "insulationThicknessM", lc("Fire insulation", "Brandschutzdämmung"))
}

fn fire_rem(owner: &str, cur: f64, req: f64, en: &str, de: &str) -> Remedy {
    Remedy::at_least(ins_ref(owner), length(cur), length(req), lc(en, de))
}

/// 🔁️ The limit of the sum of both utilisations of a stud weld on a flange in tension (EN 1994-2, 6.8.7.2(2)), recalled, not compared with the printed standard.
const STUD_AND_FLANGE_LIMIT: f64 = 1.3;

/// 📏️ The thickest board [m] the remedies offer.
const THICKEST_BOARD_M: f64 = 0.2;

/// 📏️ Names a board thicker than [`THICKEST_BOARD_M`]: the temperature model is not used beyond it, and such a number is often one in millimetres.
fn beyond_boards(thickness_m: f64) -> Option<LocalizedCopy> {
    (thickness_m > THICKEST_BOARD_M).then(|| {
        lc(
            format!("Outside the range of our model: {thickness_m} m of insulation are entered, but only boards up to {THICKEST_BOARD_M} m are calculated. Is the number meant in millimetres?"),
            format!("Außerhalb des Bereichs unseres Modells: Eingegeben sind {} m Dämmung, gerechnet wird nur bis {} m. Ist die Zahl in Millimetern gemeint?", semio_s_plugin_norm_compliance::german_number(thickness_m), semio_s_plugin_norm_compliance::german_number(THICKEST_BOARD_M)),
        )
    })
}

/// 🧱️ Names a board that stores too much heat beside the steel for the formula of the steel temperature.
fn beyond_formula(thickness_m: f64, section_factor_m_inv: f64) -> Option<LocalizedCopy> {
    let most = part_1_2::thickest_board_m(section_factor_m_inv);
    (thickness_m > most).then(|| {
        lc(
            format!("Outside the range of our model: a board of {:.0} mm on A_p/V = {section_factor_m_inv:.0} 1/m stores so much heat (φ > {}) that the formula of EN 1993-1-2, 4.2.5.2 can give too low a steel temperature; it is used up to {:.0} mm here.", thickness_m * 1e3, cat::LARGEST_PROTECTION_SHARE, most * 1e3),
            format!("Außerhalb des Bereichs unseres Modells: Eine Bekleidung von {:.0} mm bei A_p/V = {section_factor_m_inv:.0} 1/m speichert so viel Wärme (φ > {}), dass die Formel aus EN 1993-1-2, 4.2.5.2 eine zu niedrige Stahltemperatur liefern kann; sie wird hier bis {:.0} mm verwendet.", thickness_m * 1e3, cat::LARGEST_PROTECTION_SHARE, most * 1e3),
        )
    })
}

/// 📏️ The thickest whole millimetre of board [m] a remedy offers for a section factor.
fn thickest_offer_m(section_factor_m_inv: f64) -> f64 {
    (THICKEST_BOARD_M.min(part_1_2::thickest_board_m(section_factor_m_inv)) * 1e3 + 1e-6).floor() / 1e3
}

/// 🧯️ The smallest whole millimetre of board above `current` that satisfies `ok`, up to `thickest`; none where even that board does not.
fn insulation_for(ok: impl Fn(f64) -> bool, current: f64, thickest: f64) -> Option<f64> {
    let (mut fails, mut holds) = ((current.max(0.0) * 1e3).floor() as u32, (thickest * 1e3).round() as u32);
    if fails >= holds || !ok(thickest) {
        return None;
    }
    while holds - fails > 1 {
        let middle = (fails + holds) / 2;
        if ok(f64::from(middle) / 1e3) { holds = middle } else { fails = middle }
    }
    Some(f64::from(holds) / 1e3)
}

/// ⬆️ The largest fire moment that pulls the slab: over a support, or in the span under net uplift.
fn m_fi_reversed(effects: &part_en1990::DesignEffects) -> f64 {
    [effects.m_hog_nm, effects.m_rev_nm, effects.m_hog_rev_nm].into_iter().fold(0.0, f64::max)
}

/// 🧯️ The remedy of a fire row of a beam: the tested board, or what else to change where no board up to `most` is enough.
fn board_remedy(beam: &CompositeBeam, current: f64, most: f64, ok: impl Fn(f64) -> bool) -> Remedy {
    match insulation_for(ok, current, most) {
        Some(need) => fire_rem(&beam.id, current, need, &format!("Increase the insulation to ≥ {:.0} mm.", need * 1e3), &format!("Dämmung auf ≥ {:.0} mm erhöhen.", need * 1e3)),
        None => {
            let thickest = most * 1e3;
            let section = SubjectRef::new(beam.id.clone(), format!("beams[id={}].steel.designation", beam.id), lc(format!("Composite beam {}", names::short(&beam.id)), format!("Verbundträger {}", names::short(&beam.id))));
            Remedy::advisory(section, lc(format!("Insulation alone is not enough: {thickest:.0} mm do not satisfy the check either. Use a larger steel section or reduce the actions."), format!("Dämmung allein genügt nicht: Auch {thickest:.0} mm erfüllen den Nachweis nicht. Größeres Stahlprofil wählen oder Einwirkungen verringern.")))
        }
    }
}

pub fn evaluate_fire(report: &mut CheckReport, doc: &En1994Snapshot, scope: Scope<'_>) {
    let a = doc.annex;
    let Some(rating) = doc.fire_rating.rated() else {
        if scope.part("fire-rating") {
            for (key, en, de, present) in [("beams", "beams", "Träger", !doc.beams.is_empty()), ("slabs", "slabs", "Decken", !doc.slabs.is_empty()), ("columns", "columns", "Stützen", !doc.columns.is_empty())] {
                if present {
                    let subject = SubjectRef::new("", "fireRating", lc("Fire rating", "Feuerwiderstandsklasse"));
                    report.push(head(a, format!("en1994.1-2.requirement.{key}"), "1994-1-2", "4.2", subject, "Fire requirement", "Brandschutzanforderung").not_applicable(lc(format!("No fire requirement is entered for the {en} (fire rating: none)."), format!("Für die {de} ist keine Brandschutzanforderung eingegeben (Feuerwiderstandsklasse: ohne)."))).build());
                }
            }
        }
        return;
    };
    let t_min = part_1_2::rating_minutes(rating);
    let theta_g = cat::iso834_c(t_min * 60.0);
    let beyond = beyond_boards(doc.insulation_thickness_m);
    for (_, beam) in doc.beams.iter().enumerate().filter(|(index, _)| scope.admits("fireBeams", *index)) {
        inputs::fire_inputs(report, doc, beam);
        let own = with_plate_strength(doc, beam);
        let doc = &*own;
        let steel = SteelSection::resolve(&beam.steel);
        let t_req = part_1_2::insulation_thickness_m(rating, beam.sheeting.profile, steel.height_m, a);
        let mut tab = head(a, format!("en1994.1-2.4.2.insulation.{}", beam.id), "1994-1-2", "4.2", ins_ref(&beam.id), "Tabulated fire insulation thickness", "Tabellarische Brandschutzdämmstärke")
            .minimum(length(doc.insulation_thickness_m), length(t_req))
            .explanation(lc(format!("Provided {:.0} mm, required {:.0} mm for {rating:?} / {} / h = {:.3} m.", doc.insulation_thickness_m * 1e3, t_req * 1e3, beam.sheeting.profile, steel.height_m), format!("Vorhanden {:.0} mm, erforderlich {:.0} mm für {rating:?} / {} / h = {} m.", doc.insulation_thickness_m * 1e3, t_req * 1e3, semio_s_artifact_norm_en1994_checks::german::sheeting(beam.sheeting.profile), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", steel.height_m)))));
        if doc.insulation_thickness_m < t_req {
            tab = tab.remedy(fire_rem(&beam.id, doc.insulation_thickness_m, t_req, &format!("Increase the insulation to ≥ {:.0} mm.", t_req * 1e3), &format!("Dämmstärke auf ≥ {:.0} mm erhöhen.", t_req * 1e3)));
        }
        report.push(model_limits::opened(tab.ndps(&["ndp.en1994.1-2.tables"]).build(), &beyond));

        let am_v = part_1_2::section_factor_m_inv(&steel);
        let theta_a = part_1_2::steel_temperature_c(rating, am_v, doc.insulation_thickness_m);
        let limits: Vec<LocalizedCopy> = beyond.clone().or_else(|| beyond_formula(doc.insulation_thickness_m, am_v)).into_iter().collect();
        let most = thickest_offer_m(am_v);
        let (fire_e, combination) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_en1990::fire_combination(&beam.actions, beam.span_m, beam.adjacent_span_m, beam.support, beam.spacing_m, a, doc.reliability_class));
        let uls_e = part_en1990::uls_composite(&beam.actions, beam.span_m, beam.adjacent_span_m, beam.support, beam.spacing_m, a, doc.reliability_class);
        let share = |fire: f64, ambient: f64| if ambient.abs() > 1.0 { fire.abs() / ambient.abs() } else { 0.0 };
        let eta = share(fire_e.m_nm, uls_e.m_nm).max(share(fire_e.m_hog_nm, uls_e.m_hog_nm)).max(share(fire_e.m_rev_nm, uls_e.m_rev_nm)).max(share(fire_e.m_hog_rev_nm, uls_e.m_hog_rev_nm));
        let known = eta > 0.0;
        let eta_fi = if known { eta.clamp(0.02, 0.99) } else { semio_s_plugin_norm_compliance::ndp_number(ASSUMED_FIRE_LOAD_RATIO, a) };
        let theta_cr = part_1_2::critical_temperature_c(eta_fi);
        let mut crit = head(a, format!("en1994.1-2.4.3.theta.{}", beam.id), "1994-1-2", "4.3", ins_ref(&beam.id), "Critical temperature method", "Kritische-Temperatur-Verfahren").ndps(&combination)
            .utilization(temperature_c(theta_a), temperature_c(theta_cr))
            .explanation(lc(format!("θ_g({t_min:.0} min) = {theta_g:.0} °C, θ_a = {theta_a:.0} °C (A_p/V = {am_v:.0} 1/m, board {:.0} mm), θ_cr = {theta_cr:.0} °C (η_fi = {eta_fi:.2}, {}).", doc.insulation_thickness_m * 1e3, fire_e.label_en), format!("θ_g({t_min:.0} min) = {theta_g:.0} °C, θ_a = {theta_a:.0} °C (A_p/V = {am_v:.0} 1/m, Platte {:.0} mm), θ_cr = {theta_cr:.0} °C (η_fi = {}, {}).", doc.insulation_thickness_m * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{eta_fi:.2}")), fire_e.label_de)));
        if theta_a > theta_cr {
            crit = crit.remedy(board_remedy(beam, doc.insulation_thickness_m, most, |d| part_1_2::steel_temperature_c(rating, am_v, d) <= theta_cr));
        }
        if !known {
            crit = crit.ndp(ASSUMED_FIRE_LOAD_RATIO);
        }
        if !known && theta_a <= theta_cr {
            crit = crit.status(CheckStatus::UnverifiedBasis).explanation(lc(
                format!("The load ratio η_fi cannot be computed, because the beam has no demand at ambient temperature. η_fi = {eta_fi:.2} is an own assumption without a source: θ_a = {theta_a:.0} °C, θ_cr = {theta_cr:.0} °C. Enter the actions of the beam."),
                format!("Der Lastausnutzungsgrad η_fi ist nicht berechenbar, weil der Träger bei Normaltemperatur keine Beanspruchung hat. η_fi = {} ist eine eigene Annahme ohne Quelle: θ_a = {theta_a:.0} °C, θ_cr = {theta_cr:.0} °C. Einwirkungen des Trägers eingeben.", semio_s_plugin_norm_compliance::german_number(format_args!("{eta_fi:.2}"))),
            ));
        }
        report.push(model_limits::opened(part_1_2::rated_in_celsius(crit.build(), theta_a, theta_cr), &limits));

        let fire = part_1_2::beam_fire(beam, doc.steel_f_y_pa, doc.insulation_thickness_m);
        let sag = fire_e.m_nm;
        let hog = m_fi_reversed(&fire_e);
        let bars_c = if hog > 1.0 && beam.has_hogging() { fire.evolve(&[t_min]).points.first().map_or(20.0, |point| point.rebar_c) } else { 20.0 };
        let width = part_1_1::isection(&steel);
        let as_total = if beam.has_hogging() { beam.as_hogging_m2_per_m * cat::effective_width_m(cat::le_over_support_m(beam.support, beam.span_m, beam.neighbour_span_m()), 0.0, beam.spacing_m / 2.0, beam.spacing_m / 2.0, false) } else { 0.0 };
        let fsk = cat::constants::REBAR_FSK * fire.rebar.reduction().at(bars_c);
        let over = |theta: f64| cat::plastic_hogging(&width, fire.fyd * cat::ky_theta(theta), beam.slab_thickness_m, as_total, fsk, cat::constants::HOGGING_REBAR_DEPTH_M).0;
        let both = |theta: f64| {
            let (span, support) = ((sag, fire.reduced(theta, None).m_nm), (hog, over(theta)));
            if support.0 * span.1 > span.0 * support.1 { (support.0, support.1, true) } else { (span.0, span.1, false) }
        };
        let (m_fi, m_rd, pulled) = both(theta_a);
        let (where_en, where_de) = if pulled {
            (format!(" The slab is in tension here: steel section and bars at {bars_c:.0} °C, concrete left out."), format!(" Die Platte wird hier gezogen: Stahlprofil und Bewehrung bei {bars_c:.0} °C, Beton nicht angesetzt."))
        } else {
            (String::new(), String::new())
        };
        let mut mf = head(a, format!("en1994.1-2.4.3.mfi.{}", beam.id), "1994-1-2", "4.3.4", ins_ref(&beam.id), "Fire bending resistance at the steel temperature", "Brandbiegetragfähigkeit bei Stahltemperatur").ndps(&combination)
            .utilization(moment(m_fi), moment(m_rd))
            .explanation(lc(format!("M_fi,Ed = {:.1} kNm, M_fi,Rd(θ_a = {theta_a:.0} °C, k_y,θ = {:.2}) = {:.1} kNm (uniform steel temperature, γ_M,fi = 1.0; k_y,θ of EN 1993-1-2 Table 3.1, unverified: ndp.en1993.1-2.t31.ky.*; the slab counts with its strength at 20 °C).{where_en}", m_fi / 1e3, cat::ky_theta(theta_a), m_rd / 1e3), format!("M_fi,Ed = {} kNm, M_fi,Rd(θ_a = {theta_a:.0} °C, k_y,θ = {}) = {} kNm (gleichmäßige Stahltemperatur, γ_M,fi = 1,0; k_y,θ nach EN 1993-1-2 Tabelle 3.1, ungeprüft: ndp.en1993.1-2.t31.ky.*; die Platte zählt mit ihrer Festigkeit bei 20 °C).{where_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_fi / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", cat::ky_theta(theta_a))), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_rd / 1e3)))));
        if m_fi > m_rd {
            mf = mf.remedy(board_remedy(beam, doc.insulation_thickness_m, most, |d| { let (demand, held, _) = both(part_1_2::steel_temperature_c(rating, am_v, d)); held >= demand }));
        }
        let steel_ky = cat::beam_fire::steel_reduction_ndp_ids();
        report.push(model_limits::opened(mf.ndps(&steel_ky.iter().map(String::as_str).collect::<Vec<_>>()).build(), &limits));
    }
    for (_, slab) in doc.slabs.iter().enumerate().filter(|(index, _)| scope.admits("fireSlabs", *index)) {
        let hp = slab.sheeting.height_m;
        let hc = (slab.concrete_thickness_m - hp).max(0.04);
        let heff = hc + hp * part_slab::rib_fill_fraction(slab);
        let req = if rating == semio_s_artifact_norm_en1994_model::FireRating::Unrated { 0.0 } else { cat::registry_rows::value(cat::registry_rows::SLAB_INSULATION, &format!("{rating:?}")) / 1000.0 };
        let sref = SubjectRef::new(slab.id.clone(), format!("slabs[id={}].concreteThicknessM", slab.id), lc(format!("Composite slab {}", names::short(&slab.id)), format!("Verbunddecke {}", names::short(&slab.id))));
        let mut sl = head(a, format!("en1994.1-2.slab.insulation.{}", slab.id), "1994-1-2", "4.3.2", sref.clone(), "Slab insulation criterion h_eff", "Deckenwärmedämmkriterium h_eff")
            .minimum(length(heff), length(req))
            .explanation(lc(format!("h_eff = h_c + h_p·b_0/pitch = {:.0} mm (idealisation, unverified: ndp.en1994.1-2.heff), required {:.0} mm for {rating:?}.", heff * 1e3, req * 1e3), format!("h_eff = h_c + h_p·b_0/Teilung = {:.0} mm (Idealisierung, ungeprüft: ndp.en1994.1-2.heff), erforderlich {:.0} mm für {rating:?}.", heff * 1e3, req * 1e3)));
        if heff < req {
            sl = sl.remedy(Remedy::at_least(sref, length(slab.concrete_thickness_m), length(slab.concrete_thickness_m + (req - heff) * 1.02), lc("Increase the slab thickness.", "Plattendicke erhöhen.")));
        }
        report.push(sl.ndps(&["ndp.en1994.1-2.heff"]).build());
    }
    for (_, col) in doc.columns.iter().enumerate().filter(|(index, _)| scope.admits("fireColumns", *index)) {
        column_fire(report, doc, &part_column::with_plate_strength(col), t_min);
    }
}

/// 📏️ The smallest outer size of a hollow section in wall thicknesses that Table 4.7 covers.
const HOLLOW_SIZE_TO_WALL: f64 = 25.0;
/// 🔩 The strength of the steel [Pa] and the largest share of bars behind the load level of Table 4.7 (4.2.3.4, recalled), and the grade of its bars [Pa].
const HOLLOW_STEEL_PA: f64 = 235e6;
const HOLLOW_BARS: f64 = 0.03;
const HOLLOW_BAR_GRADE_PA: f64 = 500e6;

/// 📗 The lowest load level of Table 4.7 for `rating_min` whose share of the resistance at 20 °C carries the fire actions, and its row. The resistance is that of the entered column with S235 and at most 3 % bars, with the entered length: twice the buckling length between ends that are fixed in fire.
fn hollow_section_row(col: &CompositeColumn, a: AnnexChoice, rating_min: u32, pairs: &[part_en1990::ColumnForces]) -> Option<cat::column_fire::ColumnRow> {
    let mut cold = col.clone();
    cold.steel_f_y_pa = HOLLOW_STEEL_PA.min(col.steel_f_y_pa);
    cold.reinforcement_as_m2 = col.reinforcement_as_m2.min(HOLLOW_BARS / (1.0 - HOLLOW_BARS) * col.concrete_a_m2).max(0.0);
    let carries = |level: f64| {
        part_column::local_buckling_util(&cold) <= 1.0
            && pairs.iter().all(|pair| {
                let forces = part_en1990::ColumnForces { n_n: pair.n_n / level, m_nm: pair.m_nm / level, n_permanent_n: pair.n_permanent_n / level, ..pair.clone() };
                let state = part_column::state(&cold, a, &forces);
                state.axial <= 1.0 && state.interaction <= 1.0
            })
    };
    let mut rows: Vec<_> = cat::column_fire::FILLED_COLUMN_TABLE.iter().copied().filter(|row| row.rating_min == rating_min).collect();
    rows.sort_by(|x, y| x.load_level.total_cmp(&y.load_level));
    rows.into_iter().find(|row| carries(row.load_level))
}

/// 📗 The check of a concrete-filled hollow section by EN 1994-1-2, 4.2.3.4 and Table 4.7. Outside the table nothing is calculated, and the row names the entry and the limit.
fn hollow_section_fire(check: semio_s_plugin_norm_compliance::CheckBuilder, col: &CompositeColumn, a: AnnexChoice, t_min: f64, pairs: &[part_en1990::ColumnForces]) -> CheckResult {
    use semio_s_plugin_norm_compliance::german_number;
    let cref = |leaf: &str| SubjectRef::new(col.id.clone(), format!("columns[id={}].{leaf}", col.id), lc(format!("Column {}", names::short(&col.id)), format!("Stütze {}", names::short(&col.id))));
    let (size, wall, bars) = (col.outer_size_m, col.wall_thickness_m, col.reinforcement_as_m2.max(0.0));
    let core = col.concrete_a_m2.max(std::f64::consts::FRAC_PI_4 * (size - 2.0 * wall).max(0.0).powi(2));
    let (en, de) = ("Not calculated, outside Table 4.7", "Nicht berechnet, außerhalb der Tabelle 4.7");
    let compressed = pairs.iter().all(|pair| pair.n_n >= 0.0) && pairs.iter().any(|pair| pair.n_n > 1.0);
    let outside = if size <= 1e-6 || wall <= 1e-6 {
        let leaf = if size <= 1e-6 { "outerSizeM" } else { "wallThicknessM" };
        let (name_en, name_de) = names::field(&format!("columns[].{leaf}"));
        Some((leaf, lc(format!("{en}: the outer size and the wall of the hollow section are needed ({name_en} is 0)."), format!("{de}: Außenmaß und Wanddicke des Hohlprofils werden gebraucht ({name_de} ist 0)."))))
    } else if size < wall * HOLLOW_SIZE_TO_WALL * (1.0 - 1e-9) {
        let (ratio, thinnest) = (size / wall, size / HOLLOW_SIZE_TO_WALL * 1e3);
        Some(("wallThicknessM", lc(
            format!("{en}: the outer size must be at least {HOLLOW_SIZE_TO_WALL} times the wall; {:.0} mm / {:.1} mm is {ratio:.1}. It covers a wall of up to {thinnest:.1} mm or an outer size from {:.0} mm. We have no other fire model for hollow sections.", size * 1e3, wall * 1e3, wall * HOLLOW_SIZE_TO_WALL * 1e3),
            format!("{de}: Das Außenmaß muss mindestens das {HOLLOW_SIZE_TO_WALL}-Fache der Wand sein; {:.0} mm / {} mm ergibt {}. Sie gilt für eine Wand bis {} mm oder ein Außenmaß ab {:.0} mm. Ein anderes Brandmodell für Hohlprofile haben wir nicht.", size * 1e3, german_number(format_args!("{:.1}", wall * 1e3)), german_number(format_args!("{ratio:.1}")), german_number(format_args!("{thinnest:.1}")), wall * HOLLOW_SIZE_TO_WALL * 1e3),
        )))
    } else if bars > 0.0 && (col.reinforcement_f_yk_pa - HOLLOW_BAR_GRADE_PA).abs() > 1e3 {
        let grade = col.reinforcement_f_yk_pa / 1e6;
        Some(("reinforcementFYkPa", lc(format!("{en}: its bars have f_yk = 500 MPa, entered are {grade:.0} MPa."), format!("{de}: Ihre Bewehrung hat f_yk = 500 MPa, eingegeben sind {grade:.0} MPa."))))
    } else if !compressed {
        Some(("actions", lc(format!("{en}: the column needs an axial compression force in every fire combination."), format!("{de}: Die Stütze braucht in jeder Brandkombination eine Druckkraft."))))
    } else {
        None
    };
    let open = |leaf: &'static str, reason: LocalizedCopy| {
        let action = lc("Change this entry so that Table 4.7 covers the column, or prove its fire resistance elsewhere.", "Diese Eingabe so ändern, dass Tabelle 4.7 für die Stütze gilt, oder den Brandwiderstand anders nachweisen.");
        (reason, Remedy::advisory(cref(leaf), action))
    };
    if let Some((leaf, reason)) = outside {
        let (reason, remedy) = open(leaf, reason);
        return check.evidence_only(CheckStatus::UnverifiedBasis).explanation(reason).remedy(remedy).build();
    }
    let (row, reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| hollow_section_row(col, a, t_min.round() as u32, pairs));
    let check = check.ndps(&reads).ndp("ndp.en1994.1-2.tables");
    let Some((level, width, axis, share)) = row.and_then(|row| Some((row.load_level, row.min_width_m.value?, row.min_axis_distance_m.value?, row.min_reinforcement_ratio.value?))) else {
        let (reason, remedy) = open("actions", lc(
            format!("{en}: for R{t_min:.0} it has no row for so high a load. The fire actions exceed its largest share of the resistance at 20 °C, calculated with S235 and at most 3 % bars."),
            format!("{de}: Für R{t_min:.0} hat sie keine Zeile für eine so hohe Last. Die Brandeinwirkungen übersteigen ihren größten Anteil an der Tragfähigkeit bei 20 °C, berechnet mit S235 und höchstens 3 % Bewehrung."),
        ));
        return check.evidence_only(CheckStatus::UnverifiedBasis).explanation(reason).remedy(remedy).build();
    };
    let ratio = bars / (core + bars).max(1e-12);
    let inside = if bars > 0.0 { (part_column::rebar_axis_m(col) - wall).max(0.0) } else { 0.0 };
    let short = |needed: f64, held: f64| if needed <= 0.0 { 0.0 } else { (needed / held.max(1e-9)).min(part_column::NO_EQUILIBRIUM) };
    let (by_size, by_axis, by_bars) = (short(width, size), short(axis, inside), short(share, ratio));
    let mut check = check.utilization(dim(by_size.max(by_axis).max(by_bars)), dim(1.0)).explanation(lc(
        format!("Table 4.7, R{t_min:.0}, load level η_fi,t ≤ {level:.2} of the resistance with S235 and at most 3 % bars: outer size {:.0} mm (at least {:.0}), bar axis {:.0} mm from the inner face of the tube (at least {:.0}), bars {:.2} % of the core (at least {:.1}).", size * 1e3, width * 1e3, inside * 1e3, axis * 1e3, ratio * 100.0, share * 100.0),
        format!("Tabelle 4.7, R{t_min:.0}, Lastniveau η_fi,t ≤ {} der Tragfähigkeit mit S235 und höchstens 3 % Bewehrung: Außenmaß {:.0} mm (mindestens {:.0}), Bewehrungsachse {:.0} mm von der Rohrinnenseite (mindestens {:.0}), Bewehrung {} % des Kerns (mindestens {}).", german_number(format_args!("{level:.2}")), size * 1e3, width * 1e3, inside * 1e3, axis * 1e3, german_number(format_args!("{:.2}", ratio * 100.0)), german_number(format_args!("{:.1}", share * 100.0))),
    ));
    if by_bars > 1.0 {
        let needed = share / (1.0 - share) * core * 1.001;
        check = check.remedy(Remedy::at_least(cref("reinforcementAsM2"), area(bars), area(needed), lc(format!("Increase the bars to ≥ {:.0} mm².", needed * 1e6), format!("Bewehrung auf ≥ {:.0} mm² erhöhen.", needed * 1e6))));
    }
    if by_axis > 1.0 {
        let needed = axis + wall;
        check = check.remedy(Remedy::at_least(cref("rebarCoverM"), length(col.rebar_cover_m), length(needed), lc(format!("Move the bars to ≥ {:.0} mm from the outer face.", needed * 1e3), format!("Bewehrung ≥ {:.0} mm von der Außenseite anordnen.", needed * 1e3))));
    }
    if by_size > 1.0 {
        check = check.remedy(Remedy::at_least(cref("outerSizeM"), length(size), length(width), lc(format!("Increase the outer size to ≥ {:.0} mm.", width * 1e3), format!("Außenmaß auf ≥ {:.0} mm erhöhen.", width * 1e3))));
    }
    let held = lc(
        "The table holds for a column in a braced frame whose ends are fixed in fire, heated from all sides; the document does not say whether this is so.",
        "Die Tabelle gilt für eine Stütze in einem ausgesteiften Tragwerk, deren Enden im Brandfall eingespannt sind, bei allseitigem Brand; ob das zutrifft, steht nicht im Dokument.",
    );
    model_limits::resting_on(model_limits::opened(check.build(), &columns::unplaced_bars(col)), &held)
}

fn column_fire(report: &mut CheckReport, doc: &En1994Snapshot, col: &CompositeColumn, t_min: f64) {
    let a = doc.annex;
    let cref = |leaf: &str| SubjectRef::new(col.id.clone(), format!("columns[id={}].{leaf}", col.id), lc(format!("Column {}", names::short(&col.id)), format!("Stütze {}", names::short(&col.id))));
    let ((fire_e, uls_e, pairs), combination) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (part_en1990::fire_column(&col.actions, a, doc.reliability_class), part_en1990::uls_column(&col.actions, a, doc.reliability_class), part_en1990::column_combinations(&col.actions, a, doc.reliability_class, "fire")));
    let eta_fi = if uls_e.n_n.abs() > 1.0 { (fire_e.n_n.abs() / uls_e.n_n.abs()).clamp(0.0, 1.0) } else { 0.0 };
    let (clause, number, case_en, case_de) = match col.kind {
        semio_s_artifact_norm_en1994_model::ColumnKind::PartiallyEncased => ("4.2.3.3", "4.6", "partially encased column", "Verbundstützen mit Kammerbeton"),
        semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled => ("4.2.3.4", "4.7", "concrete-filled hollow section", "betongefüllte Hohlprofile"),
        _ => ("4.2.3.2", "4.4", "fully encased column", "vollständig einbetonierte Verbundstützen"),
    };
    let table = head(a, format!("en1994.1-2.4.2.table-column.{}", col.id), "1994-1-2", clause, cref("kind"), "Tabulated data of composite columns", "Tabellarische Daten von Verbundstützen");
    if col.kind == semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled {
        report.push(hollow_section_fire(table.ndps(&combination), col, a, t_min, &pairs));
        report.push(head(a, format!("en1994.1-2.4.3.5.column.{}", col.id), "1994-1-2", "4.3.5", cref("kind"), "Fire resistance of the composite column (simple calculation model)", "Brandwiderstand der Verbundstütze (einfaches Rechenmodell)").not_applicable(lc(
            "This calculation model covers I-sections with concrete around or between the flanges. A concrete-filled hollow section is checked by Table 4.7 instead, see the row \"Tabulated data of composite columns\".",
            "Dieses Rechenmodell gilt für I-Profile mit Beton um das Profil oder zwischen den Flanschen. Ein betongefülltes Hohlprofil wird stattdessen nach Tabelle 4.7 nachgewiesen, siehe Zeile „Tabellarische Daten von Verbundstützen“.",
        )).build());
        return;
    }
    report.push(table.not_applicable(lc(
        format!("Table {number} is not evaluated here: it needs values the column does not hold. Enter them in the design case for a {case_en}."),
        format!("Tabelle {number} wird hier nicht ausgewertet: Sie braucht Werte, die die Stütze nicht enthält. Diese Werte im Bemessungsfall für {case_de} eingeben."),
    )).build());

    let model = head(a, format!("en1994.1-2.4.3.5.column.{}", col.id), "1994-1-2", "4.3.5", cref("actions"), "Fire resistance of the composite column (simple calculation model)", "Brandwiderstand der Verbundstütze (einfaches Rechenmodell)").ndps(&combination);
    let Some(g) = part_column::true_geometry(col) else {
        let reason = lc("Enter the I-section height, width, web and flange thickness of the column so the temperature field and the fibre resistance can be computed.", "Höhe, Breite, Steg- und Flanschdicke des I-Profils der Stütze eingeben, damit Temperaturfeld und Faserwiderstand berechnet werden können.");
        report.push(model.evidence_only(CheckStatus::UnverifiedBasis).explanation(reason).build());
        return;
    };
    if !cat::column_fire::covers(&g) {
        let leaf = if g.kind == cat::encased::Encasement::Full { "outerSizeM" } else if g.b <= g.h { "sectionWidthM" } else { "sectionHeightM" };
        let limit = cat::column_fire::SMALLEST_SIDE_M * 1e3;
        let reason = lc(
            format!("Outside the range of our model: the temperature field needs a section of at least {limit:.0} mm on each side."),
            format!("Außerhalb des Bereichs unseres Modells: Das Temperaturfeld braucht einen Querschnitt von mindestens {limit:.0} mm je Seite."),
        );
        let action = lc("Check the dimensions of the column section.", "Abmessungen des Stützenquerschnitts prüfen.");
        report.push(model.evidence_only(CheckStatus::UnverifiedBasis).explanation(reason).remedy(Remedy::advisory(cref(leaf), action)).build());
        return;
    }
    let product = cat::column_fire::RebarProduct::from(col.reinforcement_product);
    let strengths = cat::column_fire::FireStrengths::new(col.steel_f_y_pa, col.concrete_f_ck_pa, col.reinforcement_f_yk_pa, product);
    let evaluate = |geometry: &cat::encased::EncasedI| {
        let field = cat::column_fire::temperature_field(geometry, t_min * 60.0);
        (cat::column_fire::resistance(geometry, &field, &strengths, col.length_m), field)
    };
    let worst = |res: &cat::column_fire::Resistance| pairs.iter().map(|c| {
        let k = if c.n_n >= res.n_cr_strong { part_column::NO_EQUILIBRIUM } else { cat::second_order_k(c.n_n.max(0.0), res.n_cr_strong, 1.0) };
        ((c.n_n.abs() / res.n_rd.max(1.0) + k * c.m_nm.abs() / res.m_pl.max(1.0)).min(part_column::NO_EQUILIBRIUM), c.n_n.abs(), k * c.m_nm.abs(), k)
    }).fold((0.0, 0.0, 0.0, 1.0), |best, c| if c.0 > best.0 { c } else { best });
    let g = part_column::resisting_geometry(col).unwrap_or(g);
    let (res, field) = evaluate(&g);
    let (util, n_ed, m_ed, k) = worst(&res);
    let (axis_en, axis_de) = if res.weak { ("weak", "schwache") } else { ("strong", "starke") };
    let ids = format!("{}, ndp.en1994.1-2.ks.{}.*", FIRE_NDPS.join(", "), if product == cat::column_fire::RebarProduct::HotRolled { "hot" } else { "cold" });
    let unverified_en = format!("{ids} (strength reduction of {} bars, EN 1992-1-2 Table 3.2a)", product.wire().replace('_', " "));
    let unverified_de = format!("{ids} (Festigkeitsabminderung für {}, EN 1992-1-2 Tabelle 3.2a)", product.german());
    let mut chk = model.utilization(dim(util), dim(1.0)).explanation(lc(
        format!("R{t_min:.0}: N_fi,Ed = {:.0} kN, M_fi,Ed = {:.1} kNm with the second-order factor {k:.2} (η_fi = {eta_fi:.2}); N_fi,pl = {:.0} kN, (EI)_fi = {:.1} MNm², N_fi,cr = {:.0} kN, λ̄_θ = {:.2}, χ_fi = {:.3}, N_fi,Rd = {:.0} kN, M_fi,pl,Rd = {:.1} kNm; steel mean {:.0} °C, hottest point {:.0} °C. Buckling about the {axis_en} axis governs, the moment acts about the strong axis. Linear N–M interaction; unverified: {unverified_en}.", n_ed / 1e3, m_ed / 1e3, res.n_pl / 1e3, res.ei / 1e6, res.n_cr / 1e3, res.lambda, res.chi, res.n_rd / 1e3, res.m_pl / 1e3, field.steel_mean(), field.max()),
        format!("R{t_min:.0}: N_fi,Ed = {:.0} kN, M_fi,Ed = {} kNm mit dem Faktor {} nach Theorie II. Ordnung (η_fi = {}); N_fi,pl = {:.0} kN, (EI)_fi = {} MNm², N_fi,cr = {:.0} kN, λ̄_θ = {}, χ_fi = {}, N_fi,Rd = {:.0} kN, M_fi,pl,Rd = {} kNm; Stahl im Mittel {:.0} °C, heißester Punkt {:.0} °C. Knicken um die {axis_de} Achse maßgebend, das Moment wirkt um die starke Achse. Lineare N–M-Interaktion; ungeprüft: {unverified_de}.", n_ed / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{k:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{eta_fi:.2}")), res.n_pl / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", res.ei / 1e6)), res.n_cr / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", res.lambda)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", res.chi)), res.n_rd / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", res.m_pl / 1e3)), field.steel_mean(), field.max()),
    ));
    if util > 1.0 {
        let grown = [1.1, 1.2, 1.35, 1.5, 1.75, 2.0].into_iter().find(|k| {
            let mut bigger = g;
            bigger.b_c *= k;
            bigger.h_c *= k;
            worst(&evaluate(&bigger).0).0 <= 1.0
        });
        if let Some(k) = grown {
            chk = chk.remedy(Remedy::at_least(cref("outerSizeM"), length(col.outer_size_m), length(col.outer_size_m * k), lc(format!("Increase the outer size to ≥ {:.0} mm (more cover lowers the section temperatures).", col.outer_size_m * k * 1e3), format!("Außenabmessung auf ≥ {:.0} mm erhöhen (mehr Überdeckung senkt die Querschnittstemperaturen).", col.outer_size_m * k * 1e3))));
        }
    } else {
        chk = chk.status(CheckStatus::Warning);
    }
    let cited: Vec<String> = FIRE_NDPS.iter().map(|id| (*id).to_string()).chain(product.ndp_ids()).collect();
    let open = model_limits::opened(chk.ndps(&cited.iter().map(String::as_str).collect::<Vec<_>>()).build(), &columns::unplaced_bars(col));
    report.push(model_limits::resting_on(open, &columns::buckling_length(col)));
}

/// 🔁️ The stress range at `n` cycles that does the damage of `equivalent_pa` at the reference cycles of `curve`.
fn at_cycles(equivalent_pa: f64, curve: &semio_s_artifact_norm_en1994_checks_catalogue_fatigue::Curve, n: f64) -> f64 {
    equivalent_pa * (curve.n_ref / n.max(1.0)).powf(1.0 / curve.m)
}

/// 🔁️ A computed stress range: its place, the plain range, the damage equivalence factor and their product.
#[derive(Clone, Debug, Default)]
struct Equivalent {
    stud: String,
    x_m: f64,
    range_pa: f64,
    factor: f64,
    equivalent_pa: f64,
}

/// 🚚️ Fatigue load model 3 on one girder: one vehicle wholly on the girder, its lorries as heavy as the vehicle, the entered cycles as crossings of the design life.
struct Crossing<'a> {
    beam: &'a semio_s_artifact_norm_en1994_model::CompositeBeam,
    sections: Vec<cat::fatigue_vehicle::Extremes>,
    lanes: usize,
    steel_factors: [f64; 2],
    whole: cat::Elastic,
    flow_per_n: f64,
}

impl<'a> Crossing<'a> {
    fn of(beam: &'a semio_s_artifact_norm_en1994_model::CompositeBeam, sec: &cat::ISection) -> Self {
        let whole = Self::uncracked(beam, sec);
        let (hc, half) = (part_1_1::concrete_height_m(beam), beam.spacing_m / 2.0);
        let beff = cat::effective_width_m(cat::equivalent_span_m(beam.support, beam.span_m, false), 0.0, half, half, false);
        let concrete = beff * hc / cat::modular_ratio(beam.concrete_e_cm_pa, 0.0, 0.0);
        let lanes = cat::notional_lanes(beam.bridge_lanes, beam.spacing_m);
        Self {
            beam,
            sections: cat::fatigue_vehicle::crossing(cat::span_position(beam.support), beam.span_m, beam.adjacent_span_m, &cat::fatigue_vehicle::Vehicle::model_3()),
            lanes,
            steel_factors: [false, true].map(|near_support| cat::fatigue_vehicle::steel_factor(near_support, beam.span_m, beam.n_cycles, lanes)),
            whole,
            flow_per_n: concrete * (whole.y_na - hc / 2.0).abs() / whole.i,
        }
    }

    fn uncracked(beam: &semio_s_artifact_norm_en1994_model::CompositeBeam, sec: &cat::ISection) -> cat::Elastic {
        let half = beam.spacing_m / 2.0;
        let beff = cat::effective_width_m(cat::equivalent_span_m(beam.support, beam.span_m, false), 0.0, half, half, false);
        cat::transformed(sec, beam.slab_thickness_m, beff, part_1_1::concrete_height_m(beam), cat::modular_ratio(beam.concrete_e_cm_pa, 0.0, 0.0))
    }

    /// 🔁️ The largest equivalent range at the outer steel fibre: sagging on the uncracked, hogging on the cracked section.
    fn steel(&self, sec: &cat::ISection) -> Equivalent {
        let (beam, half) = (self.beam, self.beam.spacing_m / 2.0);
        let (top, bottom) = (beam.slab_thickness_m, beam.slab_thickness_m + sec.h);
        let fibre = |el: &cat::Elastic| (bottom - el.y_na).max(el.y_na - top) / el.i;
        let beff_h = cat::effective_width_m(if beam.has_hogging() { cat::le_over_support_m(beam.support, beam.span_m, beam.neighbour_span_m()) } else { beam.span_m }, 0.0, half, half, false);
        let (sagging, hogging) = (fibre(&Self::uncracked(beam, sec)), fibre(&cat::cracked(sec, top, beam.as_hogging_m2_per_m * beff_h, cat::constants::HOGGING_REBAR_DEPTH_M)));
        self.sections.iter().fold(Equivalent::default(), |worst, e| {
            let range_pa = e.m_max_nm * sagging - e.m_min_nm * hogging;
            let factor = self.steel_factors[usize::from(e.near_support)];
            if range_pa * factor > worst.equivalent_pa { Equivalent { stud: String::new(), x_m: e.x_m, range_pa, factor, equivalent_pa: range_pa * factor } } else { worst }
        })
    }

    /// 🔩️ The largest equivalent range of a stud: the elastic shear flow of the uncracked section on the cell of every station, shared by its studs.
    fn studs(&self, studs: &part_studs::BeamStuds) -> Equivalent {
        let factor = cat::fatigue_vehicle::stud_factor(self.beam.n_cycles, self.lanes);
        let flow = |x: f64| self.flow_per_n * cat::fatigue_vehicle::shear_range_n(&self.sections, x - studs.origin_m);
        studs.forces(&flow).iter().filter_map(|force| Some((force, studs.rows.iter().find(|s| s.id == force.id)?))).fold(Equivalent { factor, ..Equivalent::default() }, |worst, (force, stud)| {
            let range_pa = force.force_n / (std::f64::consts::PI * stud.diameter_m * stud.diameter_m / 4.0).max(1e-9);
            if range_pa > worst.range_pa { Equivalent { stud: stud.id.clone(), x_m: stud.x_m, range_pa, factor, equivalent_pa: range_pa * factor } } else { worst }
        })
    }

    /// 📐️ The largest moment range beside an internal support, without equivalence factor.
    fn support_moment_range_nm(&self) -> f64 {
        self.sections.iter().filter(|e| e.near_support).map(|e| e.m_max_nm - e.m_min_nm).fold(0.0, f64::max)
    }

    fn beyond(&self) -> bool {
        let [shortest, longest] = cat::fatigue_vehicle::factor_spans_m();
        !(shortest..=longest).contains(&self.beam.span_m)
    }

    /// 🛣️ The lanes asked for beyond the ones the model counts.
    fn uncounted_lanes(&self) -> usize {
        cat::requested_lanes(self.beam.bridge_lanes, self.beam.spacing_m) - self.lanes
    }

    fn basis_en(&self) -> String {
        format!("; one vehicle wholly on this girder, N as crossings of lorries of 480 kN on each of {} lane(s){}, factors λ not found in a source{}, no proof", self.lanes, match self.uncounted_lanes() { 0 => String::new(), more => format!(" ({more} more not counted)") }, if self.beyond() { format!(" and given for spans of {} m only", cat::fatigue_vehicle::factor_spans_m().map(|l| format!("{l:.0}")).join(" to ")) } else { String::new() })
    }

    fn basis_de(&self) -> String {
        format!("; ein Fahrzeug ganz auf diesem Träger, N als Überfahrten von Lkw mit 480 kN auf je {} Fahrstreifen{}, Beiwerte λ ohne gefundene Quelle{}, kein Nachweis", self.lanes, match self.uncounted_lanes() { 0 => String::new(), more => format!(" ({more} weitere nicht gerechnet)") }, if self.beyond() { format!(" und nur für Stützweiten von {} m gegeben", cat::fatigue_vehicle::factor_spans_m().map(|l| format!("{l:.0}")).join(" bis ")) } else { String::new() })
    }
}

pub fn evaluate_bridge(report: &mut CheckReport, doc: &En1994Snapshot, scope: Scope<'_>) {
    let a = doc.annex;
    if doc.structure_kind != semio_s_artifact_norm_en1994_model::StructureKind::Bridge {
        if scope.part("bridge-kind") {
            report.push(head(a, "en1994.2.fatigue".into(), "1994-2", "6.8", SubjectRef::new("", "structureKind", lc("Structure kind", "Tragwerkstyp")), "Bridge fatigue", "Brückenermüdung").not_applicable(lc("Structure is not a bridge — EN 1994-2 fatigue not applicable.", "Kein Brückentragwerk — EN 1994-2 Ermüdung nicht anwendbar.")).build());
        }
        return;
    }
    for (_, beam_in) in doc.beams.iter().enumerate().filter(|(index, _)| scope.admits("bridgeBeams", *index)) {
        inputs::bridge_inputs(report, doc, beam_in);
        let own = with_plate_strength(doc, beam_in);
        let doc = &*own;
        let mut beam = beam_in.clone();
        beam.steel = SteelSection::resolve(&beam.steel);
        let sec = part_1_1::isection(&beam.steel);
        let bref = |leaf: &str| SubjectRef::new(beam.id.clone(), format!("beams[id={}].{leaf}", beam.id), lc(format!("Composite beam {}", names::short(&beam.id)), format!("Verbundträger {}", names::short(&beam.id))));
        let fatigue_gap = |leaf: &str, en: &'static str, de: &'static str| {
            let action = beam.actions.iter().find(|x| x.kind == semio_s_artifact_norm_en1994_model::ActionKind::Fatigue);
            [inputs::Gap::new(action.map_or_else(|| "actions".to_owned(), |x| format!("actions[id={}].{leaf}", x.id)), en, de)]
        };
        let sigma_gap = fatigue_gap("deltaSigmaKPa", "stress range Δσ of the fatigue action", "Spannungsschwingbreite Δσ der Ermüdungseinwirkung");
        let tau_gap = fatigue_gap("deltaTauKPa", "shear stress range Δτ of the fatigue action", "Schubspannungsschwingbreite Δτ der Ermüdungseinwirkung");
        let studded = doc.studs.iter().any(|stud| stud.beam_id == beam.id);
        let detail = part_2::detail_beside_studs(doc.fatigue_detail, studded);
        let steel_curve = part_2::steel_curve(detail, a);
        let crossing = Crossing::of(&beam, &sec);
        let mut delta = beam.actions.iter().filter(|x| x.kind == semio_s_artifact_norm_en1994_model::ActionKind::Fatigue).map(|x| x.delta_sigma_k_pa).fold(0.0_f64, f64::max);
        let sigma_entered = delta >= 1.0;
        let (mut origin_en, mut origin_de) = ("entered".to_owned(), "eingegeben".to_owned());
        if !sigma_entered {
            let found = crossing.steel(&sec);
            delta = at_cycles(found.equivalent_pa, &steel_curve, beam.n_cycles);
            (origin_en, origin_de) = (
                format!("not entered; from fatigue load model 3 at x = {:.2} m: range {:.1} MPa, λ = {:.2}, so {:.1} MPa at 2·10⁶ cycles{}", found.x_m, found.range_pa / 1e6, found.factor, found.equivalent_pa / 1e6, crossing.basis_en()),
                format!("nicht eingegeben; aus dem Ermüdungslastmodell 3 bei x = {} m: Schwingbreite {} MPa, λ = {}, also {} MPa bei 2·10⁶ Lastwechseln{}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", found.x_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", found.range_pa / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", found.factor)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", found.equivalent_pa / 1e6)), crossing.basis_de()),
            );
        }
        let limit = steel_curve.resistance_pa(beam.n_cycles);
        let mut fat = head(a, format!("en1994.2.6.8.2.delta-sigma.{}", beam.id), "1994-2", "6.8.2", bref("actions"), "Bridge steel fatigue Δσ (FLM3)", "Brückenstahl Ermüdung Δσ (FLM3)")
            .utilization(stress(delta), stress(limit))
            .explanation(lc(format!("Δσ = {:.1} MPa ({origin_en}), Δσ_R = {:.1} MPa (detail {}, N = {:.2e}), damage D = n/N_R = {:.3}.", delta / 1e6, limit / 1e6, detail.as_str().replace('_', " "), beam.n_cycles, steel_curve.damage(delta, beam.n_cycles)), format!("Δσ = {} MPa ({origin_de}), Δσ_R = {} MPa (Detail {}, N = {}), Schädigung D = n/N_R = {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", delta / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limit / 1e6)), semio_s_artifact_norm_en1994_checks::german::fatigue_detail(detail), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2e}", beam.n_cycles)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", steel_curve.damage(delta, beam.n_cycles))))));
        if delta > limit {
            let fatigue_action = beam.actions.iter().filter(|x| x.kind == semio_s_artifact_norm_en1994_model::ActionKind::Fatigue && x.delta_sigma_k_pa >= 1.0).max_by(|x, y| x.delta_sigma_k_pa.total_cmp(&y.delta_sigma_k_pa));
            if let Some(action) = fatigue_action {
                fat = fat.remedy(Remedy::at_most(bref(&format!("actions[id={}].deltaSigmaKPa", action.id)), stress(action.delta_sigma_k_pa), stress(limit), lc("Reduce the FLM stress range Δσ_k.", "Spannungsschwingbreite Δσ_k des FLM verringern.")));
            } else {
                let range = |t: &CompositeBeam| at_cycles(crossing.steel(&part_1_1::isection(&t.steel)).equivalent_pa, &steel_curve, beam.n_cycles) / limit;
                fat = fat.remedy(section_choice(&beam, lc("Select a heavier steel section.", "Schwereren Stahlquerschnitt wählen."), range));
            }
        }
        if !sigma_entered {
            fat = fat.ndps(&cat::fatigue_vehicle::VEHICLE_NDPS).ndps(&[cat::registry_rows::DAMAGE_EQUIVALENCE]);
        }
        report.push(inputs::open(fat, !sigma_entered && delta <= limit, bref, &sigma_gap).build());

        let studs = part_studs::of(&beam, &doc.studs, a);
        let mut governing = studs.rows.iter().min_by(|x, y| x.diameter_m.total_cmp(&y.diameter_m));
        let mut dtau = beam.actions.iter().filter(|x| x.kind == semio_s_artifact_norm_en1994_model::ActionKind::Fatigue).map(|x| x.delta_tau_k_pa).fold(0.0_f64, f64::max);
        let tau_entered = dtau >= 1.0;
        let stud_curve = part_2::stud_curve(a);
        let (mut origin_en, mut origin_de) = ("entered".to_owned(), "eingegeben".to_owned());
        if !tau_entered {
            let found = crossing.studs(&studs);
            governing = studs.rows.iter().find(|s| s.id == found.stud).or(governing);
            dtau = at_cycles(found.equivalent_pa, &stud_curve, beam.n_cycles);
            (origin_en, origin_de) = (
                format!("not entered; from the shear range of fatigue load model 3 at x = {:.2} m: range {:.1} MPa, λ_v = {:.2}, so {:.1} MPa at 2·10⁶ cycles{}", found.x_m, found.range_pa / 1e6, found.factor, found.equivalent_pa / 1e6, crossing.basis_en()),
                format!("nicht eingegeben; aus der Querkraftschwingbreite des Ermüdungslastmodells 3 bei x = {} m: Schwingbreite {} MPa, λ_v = {}, also {} MPa bei 2·10⁶ Lastwechseln{}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", found.x_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", found.range_pa / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", found.factor)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", found.equivalent_pa / 1e6)), crossing.basis_de()),
            );
        }
        let stud_lim = stud_curve.resistance_pa(beam.n_cycles);
        let (flange, shear) = (delta / limit.max(1.0), dtau / stud_lim.max(1.0));
        let joint = if beam.has_hogging() { (flange + shear) / STUD_AND_FLANGE_LIMIT } else { 0.0 };
        let (joint_en, joint_de) = if beam.has_hogging() {
            (
                format!(" Over a support the flange is in tension, so both ranges act on the weld together: ({flange:.2} + {shear:.2})/{STUD_AND_FLANGE_LIMIT} = {joint:.2} (EN 1994-2, 6.8.7.2, limit not compared with the printed standard)."),
                format!(" Über einer Stütze wird der Gurt gezogen, daher wirken beide Schwingbreiten zusammen auf die Schweißnaht: ({} + {})/{} = {} (EN 1994-2, 6.8.7.2, Grenzwert nicht mit der gedruckten Norm verglichen).", semio_s_plugin_norm_compliance::german_number(format_args!("{flange:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{shear:.2}")), semio_s_plugin_norm_compliance::german_number(STUD_AND_FLANGE_LIMIT), semio_s_plugin_norm_compliance::german_number(format_args!("{joint:.2}"))),
            )
        } else {
            (String::new(), String::new())
        };
        let u_stud = shear.max(joint);
        let mut sf = head(a, format!("en1994.2.6.8.3.stud.{}", beam.id), "1994-2", "6.8.3", governing.map_or_else(|| SubjectRef::new(beam.id.clone(), "studs", lc(format!("Shear studs of beam {}", names::short(&beam.id)), format!("Kopfbolzendübel von Träger {}", names::short(&beam.id)))), |s| SubjectRef::new(beam.id.clone(), format!("studs[id={}].diameterM", s.id), lc(format!("Shear stud {} of beam {}", names::stud(&s.id), names::short(&beam.id)), format!("Kopfbolzendübel {} von Träger {}", names::stud(&s.id), names::short(&beam.id))))), "Stud fatigue Δτ (FLM3)", "Bolzenermüdung Δτ (FLM3)")
            .utilization(if joint > shear { dim(joint) } else { stress(dtau) }, if joint > shear { dim(1.0) } else { stress(stud_lim) })
            .explanation(lc(format!("Δτ = {:.1} MPa ({origin_en}), Δτ_R = {:.1} MPa (Δτ_c = {:.0} MPa, m = {:.0}), damage D = n/N_R = {:.3}.{joint_en}", dtau / 1e6, stud_lim / 1e6, stud_curve.delta_c_pa / 1e6, stud_curve.m, stud_curve.damage(dtau, beam.n_cycles)), format!("Δτ = {} MPa ({origin_de}), Δτ_R = {} MPa (Δτ_c = {:.0} MPa, m = {:.0}), Schädigung D = n/N_R = {}.{joint_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", dtau / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", stud_lim / 1e6)), stud_curve.delta_c_pa / 1e6, stud_curve.m, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", stud_curve.damage(dtau, beam.n_cycles))))));
        let fatigue_action = beam.actions.iter().filter(|x| x.kind == semio_s_artifact_norm_en1994_model::ActionKind::Fatigue && x.delta_tau_k_pa >= 1.0).max_by(|x, y| x.delta_tau_k_pa.total_cmp(&y.delta_tau_k_pa));
        let room = if beam.has_hogging() { (STUD_AND_FLANGE_LIMIT - flange).min(1.0) } else { 1.0 };
        if let Some(s) = governing.filter(|_| u_stud > 1.0) {
            if room <= 0.0 {
                sf = sf.remedy(Remedy::advisory(bref("actions"), lc("Reduce the stress range of the flange first; it leaves nothing for the studs.", "Zuerst die Spannungsschwingbreite des Gurts verringern; sie lässt nichts für die Bolzen übrig.")));
            } else if let Some(action) = fatigue_action {
                sf = sf.remedy(Remedy::at_most(bref(&format!("actions[id={}].deltaTauKPa", action.id)), stress(action.delta_tau_k_pa), stress(stud_lim * room), lc("Reduce the FLM shear stress range Δτ_k.", "Schubspannungsschwingbreite Δτ_k des FLM verringern.")));
            } else {
                let required = s.diameter_m * (dtau / (stud_lim * room)).sqrt() * 1.001;
                let raised: Vec<_> = studs.rows.iter().filter(|r| r.diameter_m < required).collect();
                let paths: Vec<String> = raised.iter().map(|r| format!("studs[id={}].diameterM", r.id)).collect();
                if paths.len() <= semio_s_plugin_norm_compliance::MAX_REMEDY_WRITES {
                    for (row, path) in raised.iter().zip(&paths) {
                        let mut remedy = Remedy::at_least(SubjectRef::new(beam.id.clone(), path.clone(), lc(format!("Shear stud {} of beam {}", names::stud(&row.id), names::short(&beam.id)), format!("Kopfbolzendübel {} von Träger {}", names::stud(&row.id), names::short(&beam.id)))), length(row.diameter_m), length(required), lc(format!("Raise the diameter of all {} governing studs of beam {} to {:.1} mm.", paths.len(), names::short(&beam.id), required * 1e3), format!("Durchmesser aller {} maßgebenden Bolzen von Träger {} auf {} mm erhöhen.", paths.len(), names::short(&beam.id), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", required * 1e3)))));
                        remedy.options = paths.clone();
                        sf = sf.remedy(remedy);
                    }
                }
            }
        }
        if beam.has_hogging() && u_stud <= 1.0 {
            sf = sf.status(CheckStatus::UnverifiedBasis);
        }
        if !tau_entered {
            sf = sf.ndps(&cat::fatigue_vehicle::VEHICLE_NDPS).ndps(&[cat::registry_rows::DAMAGE_EQUIVALENCE]);
        }
        if governing.is_none() {
            sf = sf.not_applicable(lc("No studs on the beam.", "Keine Bolzen am Träger."));
        }
        report.push(inputs::open(sf, governing.is_some() && u_stud <= 1.0 && !(tau_entered && (sigma_entered || !beam.has_hogging())), bref, if tau_entered { &sigma_gap } else { &tau_gap }).build());

        let le = cat::equivalent_span_m(beam.support, beam.span_m, false);
        let le_h = if beam.has_hogging() { cat::le_over_support_m(beam.support, beam.span_m, beam.neighbour_span_m()) } else { beam.span_m };
        let half = beam.spacing_m / 2.0;
        let (ys, hc) = (beam.slab_thickness_m, part_1_1::concrete_height_m(&beam));
        let (beff, beff_h) = (cat::effective_width_m(le, 0.0, half, half, false), cat::effective_width_m(le_h, 0.0, half, half, false));

        if doc.fatigue_detail == semio_s_artifact_norm_en1994_model::FatigueDetail::Reinforcement {
            let as_total = beam.as_hogging_m2_per_m * beff_h;
            let cr = cat::cracked(&sec, ys, as_total, cat::constants::HOGGING_REBAR_DEPTH_M);
            let rho_s = as_total / (beff_h * hc).max(1e-9);
            let d_ts = cat::delta_sigma_ts_fatigue(cat::fctm_pa(beam.concrete_f_ck_pa), cr.area, cr.i, sec.area(), sec.i_y, rho_s);
            let m_range = if sigma_entered { delta * cr.i / (ys + sec.h - cr.y_na).max(cr.y_na - ys) } else { crossing.support_moment_range_nm() };
            let m_hog = part_en1990::sls_characteristic(&beam.actions, beam.span_m, beam.adjacent_span_m, beam.support, beam.spacing_m, a, doc.reliability_class).m_hog_nm.abs().max(m_range);
            let st = cat::bridge::rebar_fatigue(m_hog, m_range, cr.y_na, cat::constants::HOGGING_REBAR_DEPTH_M, cr.i, d_ts);
            let d_s = st.delta_equ_pa;
            let rebar_curve = semio_s_artifact_norm_en1994_checks_catalogue_fatigue::rebar_curve();
            let r_lim = rebar_curve.resistance_pa(beam.n_cycles);
            let mut rf = head(a, format!("en1994.2.6.8.2.rebar.{}", beam.id), "1994-2", "6.8.5.4", bref("asHoggingM2PerM"), "Reinforcement fatigue with tension stiffening", "Bewehrungsermüdung mit Zugversteifung")
                .utilization(stress(d_s), stress(r_lim))
                .explanation(lc(
                    format!("σ_s,0 = {:.1} MPa on the cracked section (M = {:.1} kNm), Δσ_s = {:.1} MPa tension stiffening (ρ_s = {:.2} %), σ_s,max,f = σ_s,0 + Δσ_s = {:.1} MPa; Δσ_s,equ = {:.1} MPa (cracked range {:.1} MPa from {:.1} kNm, plus Δσ_s) ≤ Δσ_Rsk(N)/γ_s,fat = {:.1} MPa (straight bars, k₂ = 9), damage D = n/N_R = {:.3}; unverified: ndp.en1994.2.fatigue-tension-stiffening, ndp.en1994.2.rebar-fatigue-range.", st.sigma_0_pa / 1e6, m_hog / 1e3, d_ts / 1e6, rho_s * 100.0, st.sigma_max_f_pa / 1e6, d_s / 1e6, st.delta_cracked_pa / 1e6, m_range / 1e3, r_lim / 1e6, rebar_curve.damage(d_s, beam.n_cycles)),
                    format!("σ_s,0 = {} MPa am gerissenen Querschnitt (M = {} kNm), Δσ_s = {} MPa Zugversteifung (ρ_s = {} %), σ_s,max,f = σ_s,0 + Δσ_s = {} MPa; Δσ_s,equ = {} MPa (gerissene Schwingbreite {} MPa aus {} kNm, plus Δσ_s) ≤ Δσ_Rsk(N)/γ_s,fat = {} MPa (gerade Stäbe, k₂ = 9), Schädigung D = n/N_R = {}; ungeprüft: ndp.en1994.2.fatigue-tension-stiffening, ndp.en1994.2.rebar-fatigue-range.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", st.sigma_0_pa / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_hog / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", d_ts / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", rho_s * 100.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", st.sigma_max_f_pa / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", d_s / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", st.delta_cracked_pa / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_range / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", r_lim / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", rebar_curve.damage(d_s, beam.n_cycles)))),
                ));
            if d_s > r_lim {
                rf = rf.remedy(Remedy::at_least(bref("asHoggingM2PerM"), area(beam.as_hogging_m2_per_m), area(beam.as_hogging_m2_per_m * d_s / r_lim.max(1.0) * 1.05), lc("Increase the hogging reinforcement.", "Stützbewehrung erhöhen.")));
            }
            rf = inputs::open(rf, !sigma_entered && d_s <= r_lim, bref, &sigma_gap);
            report.push(rf.ndps(&["ndp.en1994.2.rebar-fatigue-range", "ndp.en1994.2.fatigue-tension-stiffening"]).build());
        }

        let b0 = ((beam.steel.width_m - beam.steel.tw_m) / 2.0).max(0.0);
        let (kappa, kappa_h) = (cat::bridge::kappa(b0, le, 1.0), cat::bridge::kappa(b0, le_h, 1.0));
        let (beta, beta_h) = (cat::bridge::beta_sagging(kappa), if beam.has_hogging() { cat::bridge::beta_hogging(kappa_h) } else { 1.0 });
        let uls = part_en1990::uls_composite(&beam.actions, beam.span_m, beam.adjacent_span_m, beam.support, beam.spacing_m, a, doc.reliability_class);
        let n0 = cat::modular_ratio(beam.concrete_e_cm_pa, 0.0, 0.0);
        let fyd = doc.steel_f_y_pa / AnnexParams::for_annex(a).gamma_m0;
        let bottom = |section: &cat::ISection| {
            let el = cat::transformed(section, ys, beff, hc, n0);
            uls.m_nm * (ys + section.h - el.y_na) / el.i
        };
        let casting = part_en1990::uls_construction(&beam.actions, beam.span_m, beam.adjacent_span_m, beam.support, beam.spacing_m, a, doc.reliability_class);
        let bare = |moment_nm: f64, section: &cat::ISection| if beam.construction == semio_s_artifact_norm_en1994_model::ConstructionMethod::Unpropped { moment_nm / section.w_el() } else { 0.0 };
        let nominal = bottom(&sec) + bare(casting.m_nm, &sec);
        let support = |section: &cat::ISection| {
            let el = cat::cracked(section, ys, beam.as_hogging_m2_per_m * beff_h, cat::constants::HOGGING_REBAR_DEPTH_M);
            uls.m_hog_nm * (ys + section.h - el.y_na).max(el.y_na - ys) / el.i + bare(casting.m_hog_nm, section)
        };
        let lag_of = |section: &cat::ISection, beta: f64, beta_h: f64| {
            let reduced = cat::bridge::shear_lag_section(section, beta);
            (bottom(&reduced) + bare(casting.m_nm, &reduced), if beam.has_hogging() { support(&cat::bridge::shear_lag_section(section, beta_h)) } else { 0.0 })
        };
        let (sagging, hogging) = lag_of(&sec, beta, beta_h);
        let lagged = sagging.max(hogging);
        let mut lag = head(a, format!("en1994.2.5.4.1.shear-lag.{}", beam.id), "1994-2", "5.4.1.2", bref("steel.widthM"), "Shear lag of the steel flanges", "Schubverzerrung der Stahlgurte")
            .utilization(stress(lagged), stress(fyd))
            .explanation(lc(
                format!("b₀ = {:.0} mm: κ = {kappa:.3}, β = {beta:.3} (sagging, L_e = {le:.1} m), κ_hog = {kappa_h:.3}, β₂ = {beta_h:.3} (hogging, L_e = {le_h:.1} m); span: bottom-flange stress {:.1} MPa on the reduced flanges against {:.1} MPa unreduced; support: flange stress {:.1} MPa on the cracked section; f_yd = {:.0} MPa; factors of EN 1993-1-5 Table 3.1 (unverified: en1994.2.shear-lag).", b0 * 1e3, sagging / 1e6, nominal / 1e6, hogging / 1e6, fyd / 1e6),
                format!("b₀ = {:.0} mm: κ = {}, β = {} (Feld, L_e = {} m), κ_Stütz = {}, β₂ = {} (Stütze, L_e = {} m); Feld: Spannung im Untergurt {} MPa mit abgeminderten Gurten gegen {} MPa ungemindert; Stütze: Gurtspannung {} MPa am gerissenen Querschnitt; f_yd = {:.0} MPa; Beiwerte nach EN 1993-1-5 Tabelle 3.1 (ungeprüft: en1994.2.shear-lag).", b0 * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{kappa:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{beta:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{le:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{kappa_h:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{beta_h:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{le_h:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sagging / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", nominal / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", hogging / 1e6)), fyd / 1e6),
            ));
        if lagged > fyd {
            let flanges = |t: &CompositeBeam| {
                let half_flange = ((t.steel.width_m - t.steel.tw_m) / 2.0).max(0.0);
                let over = if beam.has_hogging() { cat::bridge::beta_hogging(cat::bridge::kappa(half_flange, le_h, 1.0)) } else { 1.0 };
                let (span, support) = lag_of(&part_1_1::isection(&t.steel), cat::bridge::beta_sagging(cat::bridge::kappa(half_flange, le, 1.0)), over);
                span.max(support) / fyd
            };
            lag = lag.remedy(section_choice(&beam, lc("Select a heavier steel section.", "Schwereren Stahlquerschnitt wählen."), flanges));
        }
        report.push(lag.ndps(&["ndp.en1994.2.shear-lag"]).build());
        girder_detail(report, doc, &beam);
    }
}

/// 🌉️ Bridge girder detailing of one beam (C-54): stud edge distance and transverse spacing, minimum transverse reinforcement and the bearing of the end plate (width, height and end zone all 0 = not declared, check not applicable; some of them 0 = open).
fn girder_detail(report: &mut CheckReport, doc: &En1994Snapshot, beam: &CompositeBeam) {
    let a = doc.annex;
    let p = AnnexParams::for_annex(a);
    let bref = |leaf: &str| SubjectRef::new(beam.id.clone(), format!("beams[id={}].{leaf}", beam.id), lc(format!("Composite beam {}", names::short(&beam.id)), format!("Verbundträger {}", names::short(&beam.id))));
    let studs = part_studs::of(beam, &doc.studs, a);
    let d = studs.max_diameter_m();
    let hc = part_1_1::concrete_height_m(beam);

    let edge_min = cat::bridge::STUD_EDGE_DISTANCE_MIN_M;
    let mut edge = head(a, format!("en1994.2.6.6.5.edge.{}", beam.id), "1994-2", "6.6.5", bref("studEdgeDistanceM"), "Stud edge distance", "Bolzenrandabstand").ndps(DETAIL_NDPS);
    if beam.stud_edge_distance_m <= 0.0 {
        edge = if studs.rows.is_empty() {
            edge.not_applicable(lc("No studs on the beam.", "Keine Bolzen am Träger."))
        } else {
            edge.evidence_only(CheckStatus::UnverifiedBasis).explanation(lc("Stud edge distance not entered, but the beam has studs.", "Bolzenrandabstand nicht eingegeben, der Träger hat aber Bolzen."))
        };
    } else {
        edge = edge.minimum(length(beam.stud_edge_distance_m), length(edge_min)).explanation(lc(
            format!("Edge distance {:.0} mm ≥ {:.0} mm (unverified: ndp.en1994.2.stud-edge-distance).", beam.stud_edge_distance_m * 1e3, edge_min * 1e3),
            format!("Randabstand {:.0} mm ≥ {:.0} mm (ungeprüft: ndp.en1994.2.stud-edge-distance).", beam.stud_edge_distance_m * 1e3, edge_min * 1e3),
        ));
        if beam.stud_edge_distance_m < edge_min {
            edge = edge.remedy(Remedy::at_least(bref("studEdgeDistanceM"), length(beam.stud_edge_distance_m), length(edge_min), lc(format!("Keep the studs ≥ {:.0} mm from the flange edge.", edge_min * 1e3), format!("Bolzen ≥ {:.0} mm vom Flanschrand anordnen.", edge_min * 1e3))));
        }
    }
    report.push(edge.build());

    let cross_min = cat::bridge::stud_cross_spacing_min_m(d);
    let mut cross = head(a, format!("en1994.2.6.6.5.cross-spacing.{}", beam.id), "1994-2", "6.6.5", bref("studTransverseSpacingM"), "Stud transverse spacing", "Bolzenquerabstand").ndps(DETAIL_NDPS);
    if beam.stud_transverse_spacing_m <= 0.0 {
        cross = if studs.rows.is_empty() {
            cross.not_applicable(lc("No studs on the beam.", "Keine Bolzen am Träger."))
        } else {
            cross.evidence_only(CheckStatus::UnverifiedBasis).explanation(lc("Stud transverse spacing not entered, but the beam has studs.", "Bolzenquerabstand nicht eingegeben, der Träger hat aber Bolzen."))
        };
    } else {
        cross = cross.minimum(length(beam.stud_transverse_spacing_m), length(cross_min)).explanation(lc(
            format!("Transverse spacing {:.0} mm ≥ 4 d = {:.0} mm, the larger of the two values of the clause (unverified: ndp.en1994.2.stud-cross-spacing).", beam.stud_transverse_spacing_m * 1e3, cross_min * 1e3),
            format!("Querabstand {:.0} mm ≥ 4 d = {:.0} mm, der größere der beiden Werte des Abschnitts (ungeprüft: ndp.en1994.2.stud-cross-spacing).", beam.stud_transverse_spacing_m * 1e3, cross_min * 1e3),
        ));
        if beam.stud_transverse_spacing_m < cross_min {
            cross = cross.remedy(Remedy::at_least(bref("studTransverseSpacingM"), length(beam.stud_transverse_spacing_m), length(cross_min), lc(format!("Space the stud rows ≥ {:.0} mm apart.", cross_min * 1e3), format!("Bolzenreihen ≥ {:.0} mm auseinander anordnen.", cross_min * 1e3))));
        }
    }
    report.push(cross.build());

    let as_min = cat::bridge::min_transverse_reinforcement_m2_per_m(hc);
    let as_total = beam.transverse_as_m2_per_m + beam.transverse_as_top_m2_per_m;
    let mut minr = head(a, format!("en1994.2.6.6.6.transverse-min.{}", beam.id), "1994-2", "6.6.6.3", bref("transverseAsTopM2PerM"), "Minimum transverse reinforcement of the deck", "Mindestquerbewehrung der Fahrbahnplatte")
        .minimum(area(as_total), area(as_min))
        .explanation(lc(
            format!("A_s = {:.0} mm²/m (bottom {:.0} + top {:.0}) ≥ 0.002·h_c = {:.0} mm²/m (unverified: ndp.en1994.2.min-transverse-reinforcement).", as_total * 1e6, beam.transverse_as_m2_per_m * 1e6, beam.transverse_as_top_m2_per_m * 1e6, as_min * 1e6),
            format!("A_s = {:.0} mm²/m (unten {:.0} + oben {:.0}) ≥ 0,002·h_c = {:.0} mm²/m (ungeprüft: ndp.en1994.2.min-transverse-reinforcement).", as_total * 1e6, beam.transverse_as_m2_per_m * 1e6, beam.transverse_as_top_m2_per_m * 1e6, as_min * 1e6),
        ))
        .ndps(DETAIL_NDPS);
    if as_total < as_min {
        minr = minr.remedy(Remedy::at_least(bref("transverseAsTopM2PerM"), area(beam.transverse_as_top_m2_per_m), area(beam.transverse_as_top_m2_per_m + as_min - as_total), lc(format!("Add top transverse reinforcement to reach {:.0} mm²/m.", as_min * 1e6), format!("Obere Querbewehrung ergänzen, um {:.0} mm²/m zu erreichen.", as_min * 1e6))));
    }
    report.push(minr.build());

    let (w, h) = (beam.end_plate_width_m, beam.end_plate_height_m);
    let mut plate = head(a, format!("en1994.2.6.6.5.end-plate.{}", beam.id), "1994-2", "6.6.5", bref("endPlateWidthM"), "End plate bearing on the concrete", "Pressung der Endplatte auf dem Beton").ndps(DETAIL_NDPS);
    let plate_gaps = inputs::partly_entered(&[
        ("endPlateWidthM", w, "end plate width", "Endplattenbreite"),
        ("endPlateHeightM", h, "end plate height", "Endplattenhöhe"),
        ("endZoneLengthM", beam.end_zone_length_m, "end zone length of the stud group", "Endbereichslänge der Bolzengruppe"),
    ]);
    if !plate_gaps.is_empty() {
        plate = plate.evidence_only(CheckStatus::UnverifiedBasis).explanation(lc("The end plate has only some of its values (width, height, end zone length), the others are 0, so its bearing cannot be checked. Enter all three, or 0 for all three without an end plate.", "Zur Endplatte sind nur einige Werte eingegeben (Breite, Höhe, Endbereichslänge), die übrigen sind 0; die Pressung ist so nicht nachweisbar. Alle drei eingeben, oder ohne Endplatte alle drei auf 0 setzen."));
        plate = inputs::open(plate, true, bref, &plate_gaps);
    } else if w <= 0.0 || h <= 0.0 {
        plate = plate.not_applicable(lc("No end plate declared.", "Keine Endplatte angegeben."));
    } else {
        let zone = beam.end_zone_length_m + 1e-9;
        let group = |near: &dyn Fn(f64) -> bool| studs.in_span().filter(|s| near(s.x_m)).fold((0, 0.0), |(count, force), s| (count + 1, force + s.p_rd_n));
        let (first, last) = (group(&|x| x - studs.origin_m <= zone), group(&|x| studs.end_m() - x <= zone));
        let (n_end, f_ed): (usize, f64) = if last.1 > first.1 { last } else { first };
        let fcd = cat::fcc_beam_pa(beam.concrete_f_ck_pa, p.gamma_c) / cat::constants::CONCRETE_BEAM_FACTOR;
        let slab_b = (beam.spacing_m).max(w);
        let f_rd = cat::bridge::end_plate_bearing_n(fcd, w, h, slab_b, beam.slab_thickness_m);
        plate = plate.utilization(force(f_ed), force(f_rd)).explanation(lc(
            format!("{n_end} studs in the {:.2} m end zone of the end with the larger force transfer F_Ed = {:.0} kN onto the {:.0} × {:.0} mm plate; F_Rdu = A_c0·f_cd·√(A_c1/A_c0) ≤ 3·f_cd·A_c0 = {:.0} kN (EN 1992-1-1 6.7; unverified: ndp.en1994.2.end-plate-bearing).", beam.end_zone_length_m, f_ed / 1e3, w * 1e3, h * 1e3, f_rd / 1e3),
            format!("{n_end} Bolzen im {} m langen Endbereich des stärker beanspruchten Endes übertragen F_Ed = {:.0} kN auf die Platte {:.0} × {:.0} mm; F_Rdu = A_c0·f_cd·√(A_c1/A_c0) ≤ 3·f_cd·A_c0 = {:.0} kN (EN 1992-1-1 6.7; ungeprüft: ndp.en1994.2.end-plate-bearing).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", beam.end_zone_length_m)), f_ed / 1e3, w * 1e3, h * 1e3, f_rd / 1e3),
        ));
        if f_ed > f_rd {
            plate = plate.remedy(Remedy::at_least(bref("endPlateHeightM"), length(h), length(h * f_ed / f_rd.max(1.0) * 1.05), lc("Enlarge the end plate.", "Endplatte vergrößern.")));
        }
    }
    report.push(plate.build());
}

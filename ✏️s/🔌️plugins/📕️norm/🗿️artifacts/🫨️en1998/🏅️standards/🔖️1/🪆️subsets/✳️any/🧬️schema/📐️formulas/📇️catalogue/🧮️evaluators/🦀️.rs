//! 🧮️ Evaluators of the EN 1998 design-case catalogue: each entry calls the existing pure kernel functions (SI: kg, m, s, N, Pa) and returns demand and capacity rows. See [`super`] and [EN 1998](https://eurocodes.jrc.ec.europa.eu/).

use crate::horizontal::diaphragm;
use crate::{part_1, part_5};
use semio_s_artifact_norm_en1998_schema_formulas::tank_shell as tank_shell_buckling;
use semio_s_artifact_norm_en1998_schema_formulas_catalogue_pipe::{pipe_dynamic_model_review, pipe_joint_tightness, pipe_lateral_force_acceleration, pipe_minimum_operating_level, pipe_orthogonal_response, pipe_seismic_analysis, pipe_support_differential_movement, pipe_support_layout_limits, pipe_support_seismic_factor, pipe_system_classification};
use semio_s_artifact_norm_en1998_schema_formulas_catalogue_tank::{silo_anchor_connection, tank_attachment, tank_base_plate_membrane, tank_base_plate_rotation, tank_bunding, tank_corner_integrity, tank_freeboard};
use semio_s_plugin_norm_compliance::{CheckStatus, LocalizedCopy, QuantityKind, Refusal};
use semio_s_plugin_norm_compliance::design_case::DesignCase;

#[path = "🧱️retrofit/🦀️.rs"]
pub mod retrofit;

#[path = "buried-pipe-site-screening.rs"]
mod buried_pipe_site_screening;

#[path = "buried-pipe-fault-orientation.rs"]
pub mod buried_pipe_fault_orientation;

#[path = "buried-pipe-ground-wave.rs"]
pub mod buried_pipe_ground_wave;

#[path = "buried-pipe-fault-displacement.rs"]
pub mod buried_pipe_fault_displacement;

#[path = "buried-pipe-limit-states.rs"]
pub mod buried_pipe_limit_states;

#[path = "buried-pipe-fault-design-decision.rs"]
pub mod buried_pipe_fault_design_decision;

#[path = "buried-pipe-system-classification.rs"]
pub mod buried_pipe_system_classification;

#[path = "pipe-ultimate-action-risk.rs"]
pub mod pipe_ultimate_action_risk;

#[path = "buried-pipe-axial-wave-transfer.rs"]
pub mod buried_pipe_axial_wave_transfer;

#[path = "buried-pipe-transverse-wave-transfer.rs"]
pub mod buried_pipe_transverse_wave_transfer;

#[path = "buried-pipe-combined-harmonic-strain.rs"]
pub mod buried_pipe_combined_harmonic_strain;

/// 📏️ One verification row: what is demanded, what is available and the worked steps.
pub struct Row {
    pub key: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub values: Option<(QuantityKind, f64, f64)>,
    pub steps: LocalizedCopy,
    pub status: Option<CheckStatus>,
}

impl Row {
    pub fn new(key: &'static str, en: &'static str, de: &'static str, kind: QuantityKind, demand: f64, capacity: f64, steps: String) -> Self {
        Self { key, en, de, values: Some((kind, demand, capacity)), steps: LocalizedCopy::new(&steps, german_steps(&steps)), status: None }
    }
    /// 🇩🇪️ The worked steps in German where they are more than symbols and numbers.
    pub fn german(mut self, steps: &str) -> Self {
        self.steps.de = german_steps(steps);
        self
    }
    /// 📎️ Appends the source the user entered, word for word in both languages.
    pub fn cited(mut self, source: &str) -> Self {
        self.steps = LocalizedCopy::new(format!("{}; source: {source}.", self.steps.en), format!("{}; Quelle: {source}.", self.steps.de));
        self
    }
    pub fn evidence(key: &'static str, en: &'static str, de: &'static str, status: CheckStatus, steps: LocalizedCopy) -> Self {
        Self { key, en, de, values: None, steps, status: Some(status) }
    }
    pub fn status(mut self, status: CheckStatus) -> Self {
        self.status = Some(status);
        self
    }
}

/// 🇩🇪️ Worked steps with the decimal comma: a number with one point between digits. Clause and formula numbers stay (`(8.1)`, `§8.2`, `A.4.4`, `4.3.3`).
pub fn german_steps(steps: &str) -> String {
    let part = |c: char| c.is_ascii_digit() || c == '.';
    let (mut out, mut rest, mut before) = (String::with_capacity(steps.len()), steps, None);
    while let Some(start) = rest.find(part) {
        let (head, tail) = rest.split_at(start);
        let (run, after) = tail.split_at(tail.find(|c: char| !part(c)).unwrap_or(tail.len()));
        before = head.chars().next_back().or(before);
        let clause = before.is_some_and(|c| c.is_alphabetic() || c == '§') || before == Some('(') && after.starts_with(')');
        let decimal = !clause && run.trim_end_matches('.').matches('.').count() == 1 && !run.starts_with('.');
        out.push_str(head);
        if decimal { out.push_str(&run.replacen('.', ",", 1)) } else { out.push_str(run) }
        before = run.chars().next_back();
        rest = after;
    }
    out + rest
}

/// 🧾 Rows of one evaluation, or the refusal that names the inputs to complete or correct.
pub type Outcome = Result<Vec<Row>, Refusal>;

/// 🔢️ The typed numbers and texts of one design case.
pub struct Inputs<'a>(pub &'a DesignCase);

impl Inputs<'_> {
    pub fn n(&self, key: &str) -> Result<f64, Refusal> {
        self.0.values.numbers.get(key).copied().ok_or_else(|| Refusal::missing(key))
    }

    pub fn t(&self, key: &str) -> Result<&str, Refusal> {
        self.0.values.texts.get(key).map(String::as_str).ok_or_else(|| Refusal::missing(key))
    }

    /// 🔎️ The refusal of numbers a model does not take. It names those that are wrong on their own: of `above_zero` the ones not above zero, of `from_zero` the negative ones; when each is valid alone, all entered ones.
    fn refuse(&self, code: &'static str, above_zero: &[&str], from_zero: &[&str], en: &str, de: &str) -> Refusal {
        let entered = |keys: &[&str], valid: fn(f64) -> bool| -> (Vec<String>, Vec<String>) {
            keys.iter().filter_map(|key| self.0.values.numbers.get(*key).map(|value| (key.to_string(), *value))).fold((Vec::new(), Vec::new()), |(mut wrong, mut all), (key, value)| {
                if !(value.is_finite() && valid(value)) {
                    wrong.push(key.clone());
                }
                all.push(key);
                (wrong, all)
            })
        };
        let ((mut wrong, mut all), (negative, others)) = (entered(above_zero, |value| value > 0.0), entered(from_zero, |value| value >= 0.0));
        wrong.extend(negative);
        all.extend(others);
        Refusal { fields: if wrong.is_empty() { all } else { wrong }, ..Refusal::new(code, &[], en, de) }
    }
}

fn base_shear_row(key: &'static str, en: &'static str, de: &'static str, force: f64, q: &Inputs<'_>) -> Outcome {
    let v_rd = q.n("v_rd")?;
    Ok(vec![Row::new(key, en, de, QuantityKind::Force, force, v_rd, format!("Fb = {force:.0} N; VRd = {v_rd:.0} N"))])
}

/// 📐️ The corner periods T_B ≤ T_C ≤ T_D of a horizontal spectrum, refused in any other order.
fn corner_periods(q: &Inputs<'_>) -> Result<[f64; 3], Refusal> {
    let corners = [q.n("t_b")?, q.n("t_c")?, q.n("t_d")?];
    if corners.windows(2).all(|pair| pair[0] <= pair[1]) { Ok(corners) } else { Err(Refusal::new("en1998.spectrum.corners", &["t_b", "t_c", "t_d"], "Enter the corner periods in the order T_B ≤ T_C ≤ T_D", "Die Eckperioden in der Reihenfolge T_B ≤ T_C ≤ T_D angeben")) }
}

/// 📉 EN 1998-1 §3.2.2.5 and §4.3.3.2.2: base shear Fb = Sd(T1) m λ against the base shear resistance, with λ = 1 above 2 T_C and only within the range T1 ≤ min(4 T_C; 2 s) of the lateral force method.
pub fn base_shear_design(q: &Inputs<'_>) -> Outcome {
    let ([t_b, t_c, t_d], t_1, lambda) = (corner_periods(q)?, q.n("t_1")?, q.n("lambda_c")?);
    if t_1 > 2.0 * t_c && lambda < 1.0 {
        return Err(Refusal::new("en1998.base-shear.lambda", &["lambda_c"], "Enter λ = 1.0: a smaller correction factor holds only for T1 of at most 2 T_C", "λ = 1,0 angeben: ein kleinerer Korrekturbeiwert gilt nur für T1 bis höchstens 2 T_C"));
    }
    if !part_1::lateral_force_method_applicable(t_1, t_c, true) {
        return Err(Refusal::new("en1998.base-shear.period", &["t_1"], "Use the modal response spectrum analysis: the lateral force method ends at 4 T_C and at 2.0 s", "Das modale Antwortspektrenverfahren verwenden: das vereinfachte Verfahren endet bei 4 T_C und bei 2,0 s"));
    }
    let sd = part_1::design_spectrum_horizontal(q.n("a_g")?, q.n("s_soil")?, t_b, t_c, t_d, q.n("q_factor")?, t_1);
    base_shear_row("base-shear", "Fb = Sd(T1) m λ ≤ VRd", "Fb = Sd(T1) m λ ≤ VRd", sd * q.n("mass")? * lambda, q)
}

/// 📈 EN 1998-1 §3.2.2.2: elastic response force Se(T1, η) m against the base shear resistance.
pub fn elastic_force(q: &Inputs<'_>) -> Outcome {
    let eta = part_1::damping_correction(q.n("xi_percent")?);
    let [t_b, t_c, t_d] = corner_periods(q)?;
    let se = part_1::elastic_response_spectrum_eta(q.n("a_g")?, q.n("s_soil")?, t_b, t_c, t_d, q.n("t_1")?, eta);
    base_shear_row("elastic", "Fel = Se(T1, η) m ≤ VRd", "Fel = Se(T1, η) m ≤ VRd", se * q.n("mass")?, q)
}

/// ↕️ EN 1998-1 §3.2.2.3: vertical seismic force Fv = Sve(Tv) m against the vertical resistance.
pub fn vertical_force(q: &Inputs<'_>) -> Outcome {
    let sve = part_1::vertical_elastic_spectrum(q.n("a_g")?, q.n("avg_ratio")?, q.n("t_v")?);
    let force = sve * q.n("mass")?;
    let f_rd = q.n("f_rd_v")?;
    Ok(vec![Row::new("vertical", "Fv = Sve(Tv) m ≤ FRd,v", "Fv = Sve(Tv) m ≤ FRd,v", QuantityKind::Force, force, f_rd, format!("Sve = {sve:.3} m/s²; Fv = {force:.0} N; FRd,v = {f_rd:.0} N"))])
}

/// 🎼 EN 1998-1 §4.3.3.1(3) and §4.3.3.3: effective modal masses of a three-storey shear building (at least 90 % of the mass) and the base shear by SRSS, or by CQC when two periods are closer than 10 %.
pub fn modal_analysis(q: &Inputs<'_>) -> Outcome {
    let masses = [q.n("m_1")?, q.n("m_2")?, q.n("m_3")?];
    let stiffness = [q.n("k_1")?, q.n("k_2")?, q.n("k_3")?];
    let (periods, shapes) = part_1::shear_building_modes(&masses, &stiffness);
    let effective = part_1::effective_modal_masses(&masses, &shapes);
    let (total, covered) = (masses.iter().sum::<f64>(), effective.iter().sum::<f64>());
    let ([t_b, t_c, t_d], a_g, s_soil, q_factor) = (corner_periods(q)?, q.n("a_g")?, q.n("s_soil")?, q.n("q_factor")?);
    let modal: Vec<f64> = periods.iter().zip(&effective).map(|(t, m)| m * part_1::design_spectrum_horizontal(a_g, s_soil, t_b, t_c, t_d, q_factor, *t)).collect();
    let separated = periods.iter().enumerate().all(|(i, a)| periods.iter().skip(i + 1).all(|b| (*a).min(*b) <= 0.9 * (*a).max(*b)));
    let (method, v_b) = if separated { ("SRSS", part_1::srss_combine(&modal)) } else { ("CQC", part_1::cqc_combine(&modal, &periods, q.n("xi_percent")? / 100.0)) };
    let v_rd = q.n("v_rd")?;
    Ok(vec![
        Row::new("modal-mass", "Σ Meff,n ≥ 0.9 m", "Σ Meff,n ≥ 0,9 m", QuantityKind::Mass, 0.9 * total, covered, format!("T = {periods:.3?} s; Meff = {effective:.0?} kg; Σ Meff = {covered:.0} kg of {total:.0} kg"))
            .german(&format!("T = {} s; Meff = {} kg; Σ Meff = {covered:.0} kg von {total:.0} kg", format!("{periods:.3?}").replace(", ", "; "), format!("{effective:.0?}").replace(", ", "; "))),
        Row::new("modal-shear", "Vb ≤ VRd (modal combination)", "Vb ≤ VRd (modale Überlagerung)", QuantityKind::Force, v_b, v_rd, format!("{method} combination of {modal:.0?} N gives Vb = {v_b:.0} N; VRd = {v_rd:.0} N"))
            .german(&format!("{method}-Überlagerung von {} N ergibt Vb = {v_b:.0} N; VRd = {v_rd:.0} N", format!("{modal:.0?}").replace(", ", "; "))),
    ])
}

/// 🌍️ EN 1998-1 §3.1.2 Eq. 3.1: vs,30 = 30/Σ(hi/vi) over the top 30 m of three layers against the lower bound of the assumed ground type; layers below 30 m do not count, and a shallower profile is refused.
pub fn ground_velocity(q: &Inputs<'_>) -> Outcome {
    let layers = [(q.n("h_1")?, q.n("vs_1")?), (q.n("h_2")?, q.n("vs_2")?), (q.n("h_3")?, q.n("vs_3")?)];
    if layers.iter().map(|layer| layer.0).sum::<f64>() < 30.0 - 1e-9 {
        return Err(Refusal::new("en1998.ground.depth", &["h_1", "h_2", "h_3"], "Enter layers down to a depth of 30 m, the depth of vs,30", "Schichten bis in 30 m Tiefe angeben, der Tiefe von vs,30"));
    }
    let vs30 = part_1::time_averaged_over_depth(&layers, 30.0);
    let class = part_1::ground_class_from_vs30(vs30).map_or("-".to_string(), |c| c.to_string());
    let v_min = q.n("vs_min")?;
    Ok(vec![Row::new("vs30", "vs,30 ≥ lower bound", "vs,30 ≥ Untergrenze", QuantityKind::Dimensionless, v_min, vs30, format!("vs,30 = {vs30:.1} m/s (ground type {class}); lower bound {v_min:.0} m/s")).german(&format!("vs,30 = {vs30:.1} m/s (Baugrundtyp {class}); Untergrenze {v_min:.0} m/s"))])
}

/// 🌊️ EN 1998-5 §4.1.4 and Annex B: factor of safety against liquefaction FL = CRR7.5 MSF/CSR against the required value, with CSR = 0.65 (amax/g)(σv/σ′v) and no depth reduction; the factor of Youd et al. (2001) with r_d stands beside it.
pub fn liquefaction(q: &Inputs<'_>) -> Outcome {
    let (n1_60, fines, a_max, sigma_v, sigma_v_eff, z, magnitude, required) = (q.n("n1_60")?, q.n("fines_percent")?, q.n("a_max")?, q.n("sigma_v")?, q.n("sigma_v_eff")?, q.n("z_depth")?, q.n("magnitude")?, q.n("f_l_min")?);
    if sigma_v_eff > sigma_v {
        return Err(Refusal::new("en1998.liquefaction.stresses", &["sigma_v", "sigma_v_eff"], "Enter an effective stress σ′v of at most the total stress σv", "Eine effektive Spannung σ′v von höchstens der totalen Spannung σv angeben"));
    }
    let resistance = part_5::liquefaction_crr75(part_5::liquefaction_n1_60cs(n1_60, fines)) * part_5::liquefaction_msf(magnitude);
    if resistance.is_infinite() {
        return Ok(vec![Row::evidence("liquefaction", "FL ≥ FL,min", "FL ≥ FL,min", CheckStatus::NotApplicable, LocalizedCopy::new("Sand with a clean-sand blow count (N1)60cs of 30 or more does not liquefy.", "Sand mit einer Reinsand-Schlagzahl (N1)60cs ab 30 verflüssigt sich nicht."))]);
    }
    let f_l = resistance / part_5::liquefaction_csr_annex_b(semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en5.liquefaction.annex-b.csr-factor"), a_max, sigma_v, sigma_v_eff);
    let youd = part_5::liquefaction_safety_factor(n1_60, fines, a_max, sigma_v, sigma_v_eff, z, magnitude);
    Ok(vec![Row::new("liquefaction", "FL ≥ FL,min", "FL ≥ FL,min", QuantityKind::Dimensionless, required, f_l, format!("FL = {f_l:.3}; required {required:.2}; with r_d after Youd et al. {youd:.3}")).german(&format!("FL = {f_l:.3}; erforderlich {required:.2}; mit r_d nach Youd et al. {youd:.3}"))])
}

/// 🏗️ EN 1998-5 §5.4.2: bending moment of a long pile under the inertial head shear against the moment resistance, at the depth z of the section and at the depth of its largest value; the closed form holds for β L ≥ π only.
pub fn pile_inertial(q: &Inputs<'_>) -> Outcome {
    let fixed = q.t("head_fixity")? == "fixed";
    let shear = q.n("head_shear")?;
    let (length, z) = (q.n("l_pile")?, q.n("z_check")?);
    if z > length {
        return Err(Refusal::new("en1998.pile.section-depth", &["z_check"], "Enter a section within the length of the pile", "Einen Schnitt innerhalb der Pfahllänge angeben"));
    }
    let response = part_5::pile_inertial(q.n("e_pile")?, q.n("d_pile")?, length, q.n("k_h")?, shear, fixed);
    if !response.long {
        return Err(Refusal::new("en1998.pile.short", &["l_pile"], "Analyse a pile with β L below π with its real length and toe condition: the closed form of the long pile does not hold", "Einen Pfahl mit β L unter π mit seiner wirklichen Länge und Fußbedingung berechnen: die geschlossene Lösung des langen Pfahls gilt nicht"));
    }
    let moment = part_5::pile_inertial_moment_at(&response, shear, fixed, z).abs();
    let m_rd = q.n("m_rd")?;
    let largest = response.max_moment_nm;
    Ok(vec![Row::new("pile-moment-max", "max |M| ≤ MRd", "max |M| ≤ MRd", QuantityKind::Moment, largest, m_rd, format!("max |M| = {largest:.0} N·m; MRd = {m_rd:.0} N·m")), Row::new("pile-moment", "|M(z)| ≤ MRd", "|M(z)| ≤ MRd", QuantityKind::Moment, moment, m_rd, format!("β = {:.3} 1/m; |M(z)| = {moment:.0} N·m; maximum {:.0} N·m; MRd = {m_rd:.0} N·m", response.beta, response.max_moment_nm)).german(&format!("β = {} 1/m; |M(z)| = {moment:.0} N·m; größter Wert {:.0} N·m; MRd = {m_rd:.0} N·m", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", response.beta)), response.max_moment_nm))])
}

/// 🔗 EN 1998-1 §4.4.2.5: chord force N(x) = Fd x (L − x)/(2 L D) of a diaphragm under the storey force against the chord resistance A fd, at the section x and at mid span, where it is largest.
pub fn diaphragm_chord(q: &Inputs<'_>) -> Outcome {
    let f_d = diaphragm::design_force_n(q.n("f_storey")?, q.n("gamma_d")?);
    let (span, depth, x) = (q.n("span_dia")?, q.n("depth_dia")?, q.n("x_pos")?);
    if x > span {
        return Err(Refusal::new("en1998.diaphragm.section", &["x_pos"], "Enter a section within the span of the diaphragm", "Einen Schnitt innerhalb der Spannweite der Scheibe angeben"));
    }
    let (n_ed, largest) = (diaphragm::chord_force_at_n(f_d, span, depth, x), diaphragm::chord_force_n(f_d, span, depth));
    let n_rd = diaphragm::chord_resistance_n(q.n("chord_area")?, q.n("chord_fd")?);
    Ok(vec![Row::new("chord-max", "max NEd ≤ NRd", "max NEd ≤ NRd", QuantityKind::Force, largest, n_rd, format!("Fd = {f_d:.0} N; max NEd = Fd L/(8 D) = {largest:.0} N; NRd = {n_rd:.0} N")), Row::new("chord", "NEd(x) ≤ NRd", "NEd(x) ≤ NRd", QuantityKind::Force, n_ed, n_rd, format!("Fd = {f_d:.0} N; NEd(x) = {n_ed:.0} N; NRd = {n_rd:.0} N"))])
}

/// 🗼 EN 1998-6 Annex B: component-energy modal damping and its elastic horizontal spectrum.
pub fn tower_modal_damping(q: &Inputs<'_>) -> Outcome {
    use crate::part_6::{energy_weighted_modal_damping, MODAL_DAMPING_RATIOS};

    let source = q.t("tw_damping_source")?;
    let experimental = source == "experimental";
    let damping = if experimental {
        let ratio = q.n("xi_percent")? / 100.0;
        if !(0.0..=1.0).contains(&ratio) { return Err(Refusal::new("en1998.tower.damping-range", &["xi_percent"], "Enter the measured damping between 0 and 100 percent", "Die gemessene Dämpfung zwischen 0 und 100 Prozent angeben")); }
        ratio
    } else if source == "energy" {
        let damage_limit = match q.t("tw_action")? {
            "damage" => true,
            "design" => false,
            _ => return Err(Refusal::new("en1998.tower.action", &["tw_action"], "Select the seismic action: damage limitation or design", "Die Erdbebeneinwirkung wählen: Schadensbegrenzung oder Bemessung")),
        };
        let energies = [
            q.n("tw_welded_energy")?, q.n("tw_bolted_energy")?, q.n("tw_reinforced_energy")?, q.n("tw_prestressed_energy")?,
            q.n("tw_ceramic_energy")?, q.n("tw_masonry_energy")?, q.n("tw_liner_steel_energy")?, q.n("tw_frp_energy")?,
            q.n("tw_sway_energy")?, q.n("tw_rocking_energy")?, q.n("tw_vertical_energy")?,
        ];
        let mut damping_ratios = MODAL_DAMPING_RATIOS.map(|(_, lower, upper)| if damage_limit { lower } else { upper });
        for (index, key) in [(8, "tw_sway_xi"), (9, "tw_rocking_xi"), (10, "tw_vertical_xi")] {
            if energies[index] == 0.0 { continue; }
            let (_, lower, upper) = MODAL_DAMPING_RATIOS[index];
            let ratio = q.n(key)? / 100.0;
            if !(lower..=upper).contains(&ratio) {
                return Err(Refusal::new("en1998.tower.foundation-damping", &[key], "Enter a foundation damping within the range of EN 1998-6, Annex B", "Eine Gründungsdämpfung im Bereich von EN 1998-6, Anhang B, angeben"));
            }
            damping_ratios[index] = ratio;
        }
        energy_weighted_modal_damping(&energies, &damping_ratios).ok_or_else(|| q.refuse("en1998.tower.energies", &[], &["tw_welded_energy", "tw_bolted_energy", "tw_reinforced_energy", "tw_prestressed_energy", "tw_ceramic_energy", "tw_masonry_energy", "tw_liner_steel_energy", "tw_frp_energy", "tw_sway_energy", "tw_rocking_energy", "tw_vertical_energy"], "Enter strain energies that are not negative; at least one must be above zero", "Formänderungsenergien angeben, die nicht negativ sind; mindestens eine muss über null liegen"))?
    } else {
        return Err(Refusal::new("en1998.tower.damping-source", &["tw_damping_source"], "Select where the modal damping comes from: calculated or measured", "Die Herkunft der modalen Dämpfung wählen: berechnet oder gemessen"));
    };
    let (ag, soil, tb, tc, td, period, mass, resistance) = (q.n("a_g")?, q.n("s_soil")?, q.n("t_b")?, q.n("t_c")?,
        q.n("t_d")?, q.n("t_1")?, q.n("mass")?, q.n("v_rd")?);
    if ![ag, soil, tb, tc, td, period, mass, resistance].iter().all(|value| value.is_finite())
        || ag <= 0.0 || soil <= 0.0 || tb <= 0.0 || tc < tb || td < tc || period < 0.0 || mass <= 0.0 || resistance <= 0.0 {
        return Err(q.refuse("en1998.tower.spectrum", &["a_g", "s_soil", "t_b", "t_c", "t_d", "mass", "v_rd"], &["t_1"], "Enter positive values and corner periods in the order T_B ≤ T_C ≤ T_D", "Positive Werte und Eckperioden in der Reihenfolge T_B ≤ T_C ≤ T_D angeben"));
    }
    let eta = part_1::damping_correction(100.0 * if experimental { damping } else { damping.min(0.15) });
    let se = part_1::elastic_response_spectrum_eta(ag, soil, tb, tc, td, period, eta);
    let (limit, explanation) = if experimental {
        (1.0, format!("ξ = {:.2} % · η = {eta:.4}.", 100.0 * damping))
    } else {
        (0.15, format!("ξ = {:.2} % ≤ 15 % · η = {eta:.4} · EN 1998-6 B(9).", 100.0 * damping))
    };
    Ok(vec![
        Row::new("modal-damping", "Equivalent modal damping ratio", "Äquivalentes modales Dämpfungsverhältnis", QuantityKind::Dimensionless,
            damping, limit, explanation),
        Row::new("modal-force", "Elastic force from the mode", "Elastische Erdbebenkraft der Eigenform", QuantityKind::Force,
            mass * se, resistance, format!("T = {period:.3} s · S_e = {se:.4} m/s² · m_eff = {mass:.0} kg.")),
    ])
}

/// 🏗 EN 1998-6 §8.2: one assessed guy cable of a steel mast.
pub fn guyed_mast_cable(q: &Inputs<'_>) -> Outcome {
    use crate::part_6::guy_cable_stiffness_n_m;

    if q.t("guy_mass_model")? != "included" {
        return Err(Refusal::new("en1998.guy.mass-model", &["guy_mass_model"], "Confirm that the mast model contains the full cable and ice mass and any impulsive cable response", "Bestätigen, dass das Mastmodell die gesamte Seil- und Eismasse und eine mögliche stoßartige Seilantwort enthält"));
    }
    let h = q.n("guy_mast_height")?;
    if !h.is_finite() || h <= 0.0 { return Err(Refusal::new("en1998.guy.mast-height", &["guy_mast_height"], "Enter a mast height above zero", "Eine Masthöhe über null angeben")); }
    let weight = match q.t("guy_sag_model")? {
        "short" if h < 40.0 => 0.0,
        "negligible" => 0.0,
        "sag" => {
            let weight = q.n("guy_unit_weight")?;
            if weight <= 0.0 { return Err(Refusal::new("en1998.guy.unit-weight", &["guy_unit_weight"], "Enter the weight of cable and ice per volume, above zero", "Das Gewicht von Seil und Eis je Volumen angeben, größer als null")); }
            weight
        },
        _ => return Err(Refusal::new("en1998.guy.sag-model", &["guy_sag_model", "guy_mast_height"], "Select the model with cable sag for a mast of this height, or justify that the sag is negligible", "Für einen Mast dieser Höhe das Modell mit Seildurchhang wählen oder begründen, dass der Durchhang vernachlässigbar ist")),
    };
    let wrap = match q.t("guy_modulus_basis")? {
        "cable" => 0.0,
        "strand" => q.n("guy_wrap_angle")?,
        _ => return Err(Refusal::new("en1998.guy.modulus-basis", &["guy_modulus_basis"], "Select whether the modulus applies to the tested cable or to the strand", "Wählen, ob der Elastizitätsmodul für das geprüfte Seil oder für die Litze gilt")),
    };
    let length = q.n("guy_length")?;
    let area = q.n("guy_area")?;
    let preload = q.n("guy_preload_stress")?;
    let seismic = q.n("guy_seismic_stress")?;
    if !preload.is_finite() || !seismic.is_finite() || preload <= 0.0 || seismic < 0.0 {
        return Err(q.refuse("en1998.guy.stresses", &["guy_preload_stress"], &["guy_seismic_stress"], "Enter a cable preload above zero and a seismic stress variation that is not negative", "Eine Seilvorspannung über null und eine seismische Spannungsänderung angeben, die nicht negativ ist"));
    }
    let Some(stiffness) = guy_cable_stiffness_n_m(length, area, q.n("guy_inclination")?,
        q.n("guy_modulus")?, wrap, weight, q.n("guy_equilibrium_stress")?) else {
        let mut from_zero = vec!["guy_inclination"];
        from_zero.extend((wrap != 0.0).then_some("guy_wrap_angle"));
        from_zero.extend((weight != 0.0).then_some("guy_unit_weight"));
        return Err(q.refuse("en1998.guy.geometry", &["guy_length", "guy_area", "guy_modulus", "guy_equilibrium_stress"], &from_zero, "Enter a valid cable geometry, a positive modulus and a tensile stress above zero", "Eine gültige Seilgeometrie, einen positiven Elastizitätsmodul und eine Zugspannung über null angeben"));
    };
    let behaviour = q.n("q_factor")?;
    if !behaviour.is_finite() || behaviour < 1.0 { return Err(Refusal::new("en1998.guy.behaviour-factor", &["q_factor"], "Enter a behaviour factor of at least 1", "Einen Verhaltensbeiwert von mindestens 1 angeben")); }
    let stress_status = if seismic < preload { CheckStatus::Pass } else { CheckStatus::Fail };
    Ok(vec![
        Row::new("stress", "Seismic stress variation below the cable preload", "Seismische Spannungsänderung unter Seilvorspannung", QuantityKind::Stress,
            seismic, preload, "EN 1998-6 §8.2(2): Δσ_Ed < σ_pre.".into()).status(stress_status),
        Row::new("behaviour", "Low-dissipative mast behaviour factor", "Verhaltensbeiwert für gering dissipativen Mast", QuantityKind::Dimensionless,
            behaviour, 1.5, "EN 1998-6 §8.2(1): q ≤ 1.5.".into()),
        Row::new("horizontal-stiffness", "Horizontal guy-cable stiffness", "Horizontale Abspannseilsteifigkeit", QuantityKind::Force,
            stiffness, 0.0, format!("EN 1998-6 (8.1): K_eff,h = cos²(α)·A_c·E_eq/ℓ = {stiffness:.3} N/m. F = K_eff,h × 1 m.")).status(CheckStatus::Info),
    ])
}

/// 🌊️ EN 1998-4:2006 Annex B wave passage and §6.5.2 welded-steel strain verification.
pub fn pipe_wave(q: &Inputs<'_>) -> Outcome {
    use crate::part_4::{PipeWaveInput, bonded_pipe_wave_response};
    if q.t("pipe_wave_basis")? != "stable-welded" {
        return Err(Refusal::new("en1998.pipe-wave.basis", &["pipe_wave_basis"], "Confirm stable, uniform ground, a welded steel pipe and the wave model of EN 1998-4, Annex B", "Stabilen, gleichmäßigen Baugrund, ein geschweißtes Stahlrohr und das Wellenmodell nach EN 1998-4, Anhang B, bestätigen"));
    }
    let inputs = PipeWaveInput {
        peak_longitudinal_velocity_m_s: q.n("pipe_peak_velocity")?,
        peak_longitudinal_acceleration_m_s2: q.n("pipe_peak_a_long")?,
        longitudinal_wave_speed_m_s: q.n("pipe_speed_long")?,
        peak_transverse_acceleration_m_s2: q.n("pipe_peak_a_trans")?,
        transverse_wave_speed_m_s: q.n("pipe_speed_trans")?,
        pipe_radius_m: q.n("pipe_radius")?,
        wall_thickness_m: q.n("pipe_thickness")?,
        elastic_modulus_pa: q.n("pipe_modulus")?,
        available_bond_shear_pa: q.n("pipe_available_shear")?,
    };
    let response = bonded_pipe_wave_response(inputs).ok_or_else(|| q.refuse("en1998.pipe-wave.values", &["pipe_speed_long", "pipe_speed_trans", "pipe_radius", "pipe_thickness", "pipe_modulus"], &["pipe_peak_velocity", "pipe_peak_a_long", "pipe_peak_a_trans", "pipe_available_shear"], "Enter wave speeds above zero and a valid pipe geometry and material", "Wellengeschwindigkeiten über null sowie gültige Rohrgeometrie und Werkstoffwerte angeben"))?;
    let bond = Row::new("bond", "Perfect bond under (B.6)", "Vollständiger Verbund nach (B.6)", QuantityKind::Stress,
        response.required_bond_shear_pa, inputs.available_bond_shear_pa,
        format!("τₑ = t E a∥ / c∥² = {:.3} Pa, τavailable = {:.3} Pa", response.required_bond_shear_pa, inputs.available_bond_shear_pa))
        .german(&format!("τₑ = t E a∥ / c∥² = {:.3} Pa, τvorhanden = {:.3} Pa", response.required_bond_shear_pa, inputs.available_bond_shear_pa));
    let bond = if response.required_bond_shear_pa == 0.0 { bond.status(CheckStatus::Info) } else { bond };
    if !response.bond_sufficient {
        return Ok(vec![bond]);
    }
    let steps = format!("εax = v/c∥ = {:.7}, χ = a⊥/c⊥² = {:.7} m⁻¹, |ε| ≤ εax + χr = {:.7}",
        response.axial_strain, response.curvature_per_m, response.envelope_strain);
    Ok(vec![
        bond,
        Row::new("tension", "Upper bound on tensile strain", "Obere Grenze der Zugdehnung", QuantityKind::Dimensionless,
            response.envelope_strain, response.tensile_strain_limit, steps.clone()),
        Row::new("compression", "Upper bound on compressive strain", "Obere Grenze der Druckdehnung", QuantityKind::Dimensionless,
            response.envelope_strain, response.compressive_strain_limit, steps),
    ])
}

fn pipe_basis(en: &'static str, de: &'static str) -> Row {
    Row::evidence("basis", en, de, CheckStatus::UnverifiedBasis, LocalizedCopy::new("", ""))
}

/// 🌍️ Verify the project response of an affected welded pipeline segment under §6.5.3(1)P.
pub fn pipe_deformation(q: &Inputs<'_>) -> Outcome {
    use crate::part_4::welded_pipe_strain_limits;
    let evidence = || {
        if q.t("pipe_deformation_basis").ok()? != "confirmed" {
            return None;
        }
        let limits = welded_pipe_strain_limits(
            q.n("pipe_deformation_radius").ok()?,
            q.n("pipe_deformation_thickness").ok()?,
        )?;
        let tension = q.n("pipe_deformation_tension").ok()?;
        let compression = q.n("pipe_deformation_compression").ok()?;
        let global = q.n("pipe_deformation_global").ok()?;
        [tension, compression, global].into_iter().all(|value| value.is_finite() && value >= 0.0)
            .then_some((tension, compression, global, limits))
    };
    let Some((tension, compression, global, limits)) = evidence() else {
        return Ok(vec![pipe_basis("Document the affected segment, ground movement analysis and global stability evidence",
            "Betroffenen Abschnitt, Bodenbewegungsberechnung und Nachweis der globalen Stabilität dokumentieren")]);
    };
    Ok(vec![
        Row::new("tension", "Maximum combined tensile strain", "Größte kombinierte Zugdehnung",
            QuantityKind::Dimensionless, tension, limits.tensile,
            format!("εt = {tension:.6}, εt,lim = {:.6}", limits.tensile)),
        Row::new("local-buckling", "Local buckling under compression", "Lokales Knicken bei Druck",
            QuantityKind::Dimensionless, compression, limits.compressive,
            format!("|εc| = {compression:.6}, εc,lim = min(0.01, 0.20 t/r) = {:.6}", limits.compressive)),
        Row::new("global-buckling", "Global buckling from the project analysis", "Globales Knicken nach Projektberechnung",
            QuantityKind::Dimensionless, global, 1.0, format!("Ed/Rd = {global:.6}")),
    ])
}

/// 🧱️ Verify combined seismic strain limits and the project leak-tightness criterion under §6.5.2(3)P–(4)P.
pub fn pipe_concrete(q: &Inputs<'_>) -> Outcome {
    let missing = || vec![pipe_basis("Document the applicable EN 1992 strain limits and the leak-tightness evidence",
        "Anwendbare Dehnungsgrenzen nach EN 1992 und Dichtheitsnachweis dokumentieren")];
    if q.t("pipe_concrete_basis").ok() != Some("confirmed") {
        return Ok(missing());
    }
    let mut rows = Vec::with_capacity(4);
    for (key, en, de, action, limit) in [
        ("concrete-compression", "Concrete compression", "Betondruckdehnung", "pipe_concrete_compression", "pipe_concrete_compression_limit"),
        ("steel-tension", "Reinforcement tension", "Bewehrungszugdehnung", "pipe_steel_tension", "pipe_steel_tension_limit"),
        ("steel-compression", "Reinforcement compression", "Bewehrungsdruckdehnung", "pipe_steel_compression", "pipe_steel_compression_limit"),
        ("leak-tightness", "Reinforcement tension under damage limitation", "Bewehrungszugdehnung unter Schadensbegrenzung", "pipe_dls_steel_tension", "pipe_dls_steel_limit"),
    ] {
        let (Ok(demand), Ok(capacity)) = (q.n(action), q.n(limit)) else { return Ok(missing()); };
        if !demand.is_finite() || demand < 0.0 || !capacity.is_finite() || capacity <= 0.0 {
            return Ok(missing());
        }
        rows.push(Row::new(key, en, de, QuantityKind::Dimensionless, demand, capacity,
            format!("|εEd| = {demand:.6}, |εlim| = {capacity:.6}")));
    }
    Ok(rows)
}

/// 🔗️ Verify the documented damage tolerance for a coincident axial and rotational joint demand under §6.5.2(5)P.
pub fn pipe_joint(q: &Inputs<'_>) -> Outcome {
    let missing = || vec![pipe_basis("Document the joint rotation limit for the coincident axial displacement and applicable damage criterion",
        "Verdrehungsgrenze der Rohrverbindung für die gleichzeitig auftretende Axialverschiebung und das geltende Schadenskriterium dokumentieren")];
    if q.t("pipe_joint_basis").ok() != Some("confirmed") {
        return Ok(missing());
    }
    let (Ok(displacement), Ok(rotation), Ok(capacity)) =
        (q.n("pipe_joint_displacement"), q.n("pipe_joint_rotation"), q.n("pipe_joint_rotation_limit"))
        else { return Ok(missing()); };
    if !displacement.is_finite() || !rotation.is_finite() || rotation < 0.0 || !capacity.is_finite() || capacity <= 0.0 {
        return Ok(missing());
    }
    Ok(vec![Row::new("combined-demand", "Rotation at the governing axial displacement", "Verdrehung bei maßgebender Axialverschiebung",
        QuantityKind::Dimensionless, rotation, capacity,
        format!("ΔEd = {displacement:.6} m, |θEd| = {rotation:.6} rad, θlim(ΔEd) = {capacity:.6} rad"))])
}

/// 🛤️ Review documented pipe protection extents against the design measures in EN 1998-4:2006 §6.6(6) and (8).
pub fn pipe_fault_crossing(q: &Inputs<'_>) -> Outcome {
    if q.t("pipe_fault_basis").ok() != Some("confirmed") {
        return Ok(vec![pipe_basis("Identify the fault crossing and document the design measures",
            "Verwerfungsquerung bestimmen und die konstruktiven Maßnahmen dokumentieren")]);
    }

    let assess = |key, en, de, input, distance, informational| {
        let mut row = match q.n(input) {
            Ok(length) if length.is_finite() && length >= 0.0 => {
                if informational {
                    Row::new(key, en, de, QuantityKind::Length, length, distance,
                        format!("L = {length:.2} m, Lref ≈ {distance:.0} m")).status(CheckStatus::Info)
                } else {
                    Row::new(key, en, de, QuantityKind::Length, distance, length,
                        format!("Lref = {distance:.0} m, L = {length:.2} m"))
                }
            }
            _ => pipe_basis(en, de),
        };
        row.key = key;
        row
    };
    let mut rows = vec![
        assess("wall-a", "Thick-walled pipe on side A", "Dickwandiges Rohr auf Seite A", "pipe_fault_wall_a", 50.0, false),
        assess("wall-b", "Thick-walled pipe on side B", "Dickwandiges Rohr auf Seite B", "pipe_fault_wall_b", 50.0, false),
        assess("backfill-a", "Controlled backfill on side A", "Kontrollierte Verfüllung auf Seite A", "pipe_fault_backfill_a", 50.0, false),
        assess("backfill-b", "Controlled backfill on side B", "Kontrollierte Verfüllung auf Seite B", "pipe_fault_backfill_b", 50.0, false),
    ];
    match q.t("pipe_fault_soil").ok() {
        Some("different") => rows.extend([
            assess("trench-a", "Widened trench on side A", "Verbreiterter Graben auf Seite A", "pipe_fault_trench_a", 15.0, true),
            assess("trench-b", "Widened trench on side B", "Verbreiterter Graben auf Seite B", "pipe_fault_trench_b", 15.0, true),
        ]),
        Some("suitable") => {}
        _ => {
            let mut row = pipe_basis("Document the existing soil and whether the widened-trench recommendation applies",
                "Vorhandenen Boden und Anwendbarkeit der Empfehlung zur Grabenverbreiterung dokumentieren");
            row.key = "soil";
            rows.push(row);
        }
    }
    Ok(rows)
}

/// 🛤️ Review documented pipeline alignment in a potential ground rupture area under EN 1998-4:2006 §6.6(10).
pub fn pipe_rupture_alignment(q: &Inputs<'_>) -> Outcome {
    if q.t("pipe_alignment_basis").ok() != Some("confirmed") {
        return Ok(vec![pipe_basis("Identify the pipeline and potential ground rupture area", "Rohrleitung und möglichen Bodenbruchbereich bestimmen")]);
    }
    let assess = |key, en, de, input, good| {
        let status = match q.t(input).ok() {
            Some(value) if value == good => CheckStatus::Info,
            Some("concern") => CheckStatus::Warning,
            _ => CheckStatus::UnverifiedBasis,
        };
        Row::new(key, en, de, QuantityKind::Dimensionless, 1.0, 1.0,
            "Project evidence only; ground response and pipe capacity require separate assessment.".into())
            .german("Nur Projektnachweis; Bodenverhalten und Rohrtragfähigkeit sind gesondert nachzuweisen.").status(status)
    };
    Ok(vec![
        assess("route", "Relatively straight alignment without sharp direction or elevation changes", "Relativ geradlinige Führung ohne scharfe Richtungs- oder Höhenänderungen", "pipe_alignment_route", "aligned"),
        assess("fittings", "Avoid potentially anchoring field bends, elbows and flanges where possible", "Möglicherweise verankernde Feldbögen, Krümmer und Flansche soweit möglich vermeiden", "pipe_alignment_fittings", "avoided"),
    ])
}

/// 🛤️ Compare project burial evidence and report qualitative interface friction at a fault crossing.
pub fn pipe_fault_burial(q: &Inputs<'_>) -> Outcome {
    if q.t("pipe_burial_basis").ok() != Some("confirmed") {
        return Ok(vec![pipe_basis("Identify the buried pipeline and fault crossing", "Erdverlegte Rohrleitung und Verwerfungsquerung bestimmen")]);
    }
    let depth = match (q.n("pipe_burial_selected"), q.n("pipe_burial_practical")) {
        (Ok(selected), Ok(practical)) if selected.is_finite() && practical.is_finite() && selected >= 0.0 && practical >= 0.0 && selected >= practical => {
            let status = if selected == practical { CheckStatus::Info } else { CheckStatus::Warning };
            Row::new("burial", "Selected and lowest practical project burial depths", "Gewählte und niedrigste praktisch mögliche Verlegetiefe", QuantityKind::Length, selected, practical, format!("selected = {selected:.3} m; project minimum = {practical:.3} m")).german(&format!("gewählt = {} m; Projektminimum = {} m", semio_s_plugin_norm_compliance::german_number(format_args!("{selected:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{practical:.3}")))).status(status)
        }
        _ => { let mut row = pipe_basis("Document consistent burial depths", "Plausible Verlegetiefen dokumentieren"); row.key = "burial"; row }
    };
    let status = match q.t("pipe_burial_friction").ok() { Some("reduced") => CheckStatus::Info, Some("concern") => CheckStatus::Warning, _ => CheckStatus::UnverifiedBasis };
    let friction = Row::new("friction", "Pipe-soil interface friction evidence", "Nachweis der Rohr-Boden-Grenzflächenreibung", QuantityKind::Dimensionless, 1.0, 1.0, "Project evidence only; no universal friction limit is specified.".into())
        .german("Nur Projektnachweis; ein allgemeiner Grenzwert der Reibung ist nicht festgelegt.").status(status);
    Ok(vec![depth, friction])
}

/// 🧭️ Reviews the project-selected crossing angle and signed strike-slip projection.
pub fn pipe_fault_orientation(q: &Inputs<'_>) -> Outcome {
    if q.t("pipe_orientation_basis").ok() != Some("confirmed")
        || q.t("pipe_orientation_source").ok().is_none_or(|value| value.trim().is_empty()) {
        return Ok(vec![pipe_basis("Document the fault crossing and displacement basis", "Verwerfungsquerung und Verschiebungsgrundlage dokumentieren")]);
    }
    let fault = q.t("pipe_orientation_fault").unwrap_or("");
    if !matches!(fault, "strike-slip" | "reverse" | "reverse-strike") {
        return Ok(vec![pipe_basis("Document the fault movement classification", "Klassifikation der Verwerfungsbewegung dokumentieren")]);
    }
    let selected = match q.n("pipe_orientation_angle") {
        Ok(value) if value.is_finite() && value > 0.0 && value <= 90.0 => value,
        _ => return Ok(vec![pipe_basis("Document an acute crossing angle to the fault trace", "Spitzen Querungswinkel zur Verwerfungsspur dokumentieren")]),
    };
    let mut rows = Vec::new();
    if matches!(fault, "reverse" | "reverse-strike") {
        let angle = match q.n("pipe_orientation_practical") {
            Ok(minimum) if minimum.is_finite() && minimum > 0.0 && minimum <= selected => {
                let status = if selected == minimum { CheckStatus::Info } else { CheckStatus::Warning };
                Row::new("angle", "Selected and smallest practical acute crossing angle", "Gewählter und kleinster praktisch möglicher spitzer Querungswinkel", QuantityKind::Dimensionless, selected, minimum,
                    format!("α = {selected:.3}°; project minimum = {minimum:.3}°")).german(&format!("α = {selected:.3}°; Projektminimum = {minimum:.3}°")).status(status)
            }
            _ => { let mut row = pipe_basis("Document a consistent project minimum crossing angle", "Plausiblen kleinsten Querungswinkel des Projekts dokumentieren"); row.key = "angle"; row }
        };
        rows.push(angle);
    }
    if matches!(fault, "strike-slip" | "reverse-strike") {
        let projection = match q.n("pipe_orientation_strike_projection") {
            Ok(value) if value.is_finite() => {
                let status = if value > 0.0 { CheckStatus::Info } else { CheckStatus::Warning };
                Row::new("strike", "Strike-slip projection promotes tensile elongation", "Blattverschiebungsprojektion begünstigt Zugdehnung", QuantityKind::Length, value, 0.0,
                    format!("Δu · t = {value:.3} m; positive = elongation. Project kinematics only; pipe capacity is not assessed."))
                    .german(&format!("Δu · t = {} m; positiv = Dehnung. Nur Projektkinematik, kein Rohrtragfähigkeitsnachweis.", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.3}")))).status(status)
            }
            _ => { let mut row = pipe_basis("Document the signed strike-slip projection", "Vorzeichenbehaftete Projektion der Blattverschiebung dokumentieren"); row.key = "strike"; row }
        };
        rows.push(projection);
    }
    Ok(rows)
}

/// 🌾️ Apply the horizontal particulate pressure model to a documented silo wall plane.
pub fn silo_wall_pressure(q: &Inputs<'_>) -> Outcome {
    use crate::part_4::{SiloPressure, SiloPressureInput, SiloWall, SiloWallSection, granular_silo_pressure};

    let pressure = || {
        if q.t("silo_pressure_basis").ok()? != "confirmed" {
            return None;
        }
        let wall = match q.t("silo_pressure_wall").ok()? {
            "circular" => SiloWall::Circular { azimuth_deg: q.n("silo_pressure_azimuth").ok()? },
            "leeward" => SiloWall::Leeward,
            "windward" => SiloWall::Windward,
            "parallel" => SiloWall::Parallel,
            _ => return None,
        };
        let section = match q.t("silo_pressure_section").ok()? {
            "flat-bottom" => SiloWallSection::VerticalFlatBottom,
            "hopper" => SiloWallSection::Hopper { inclination_deg: q.n("silo_pressure_slope").ok()? },
            _ => return None,
        };
        granular_silo_pressure(SiloPressureInput {
            fill_height_m: q.n("silo_pressure_fill").ok()?,
            width_m: q.n("silo_pressure_width").ok()?,
            height_m: q.n("silo_pressure_height").ok()?,
            acceleration_ratio: q.n("silo_pressure_acceleration").ok()?,
            bulk_weight_n_m3: q.n("silo_pressure_weight").ok()?,
            static_pressure_pa: q.n("silo_pressure_static").ok()?,
            wall,
            section,
        })
    };
    let info = |key, en, de, value, steps| Row::new(key, en, de, QuantityKind::Pressure, value, 0.0, steps).status(CheckStatus::Info);
    let unresolved = |key, en, de, steps: String| Row::evidence(key, en, de, CheckStatus::UnverifiedBasis, LocalizedCopy::new(&steps, german_steps(&steps)));
    let rows = match pressure() {
        Some(SiloPressure::Applicable { reference_pa, additional_pa, total_pa }) => vec![
            info("reference", "Horizontal reference pressure", "Horizontaldruck-Bezugswert", reference_pa,
                format!("Δp₀ = {reference_pa:.2} Pa")),
            info("increment", "Signed seismic pressure increment", "Vorzeichenbehafteter seismischer Druckanteil", additional_pa,
                format!("Δp = {additional_pa:.2} Pa")),
            info("total", "Combined static and seismic pressure", "Kombinierter statischer und seismischer Druck", total_pa,
                format!("p = pₛₜₐₜ + Δp = {total_pa:.2} Pa")),
        ],
        Some(SiloPressure::Redistribution { reference_pa }) => vec![
            unresolved("redistribution", "Redistribute pressure to avoid suction and preserve the horizontal resultant",
                "Druck zur Vermeidung von Sog bei unveränderter horizontaler Resultierenden umlagern",
                format!("Δp₀ = {reference_pa:.2} Pa")),
        ],
        None => vec![
            unresolved("basis", "Document geometry, uniform static pressure and response acceleration for the wall plane",
                "Geometrie, gleichmäßigen statischen Druck und Antwortbeschleunigung in der Wandebene dokumentieren", String::new()),
        ],
    };
    Ok(rows)
}

/// 🌉️ EN 1998-2:2005+A2:2011 §3.3 Set A per support in one direction.
pub fn bridge_spatial_set_a(q: &Inputs<'_>) -> Outcome {
    use crate::part_2::{spatial_set_a, spatial_variability_required};
    let length = q.n("spatial_deck_length")?;
    let limit = q.n("spatial_length_limit")?;
    let ground = q.t("spatial_ground_types")?;
    if !matches!(ground, "uniform" | "variable") {
        return Err(Refusal::not_offered("spatial_ground_types", ground));
    }
    let required = spatial_variability_required(length, limit, ground == "variable")
        .ok_or_else(|| q.refuse("en1998.spatial.lengths", &["spatial_deck_length", "spatial_length_limit"], &[], "Enter a deck length and a limiting length above zero", "Eine Überbaulänge und eine Grenzlänge über null angeben"))?;
    if !required {
        return Err(Refusal::not_applicable("en1998.spatial.not-needed", &["spatial_ground_types", "spatial_deck_length", "spatial_length_limit"], "The ground is uniform and the deck is not longer than the limiting length, so this check is not needed", "Der Baugrund ist einheitlich und der Überbau nicht länger als die Grenzlänge, deshalb ist dieser Nachweis nicht nötig"));
    }
    let (strain, displacement) = spatial_set_a(q.n("spatial_ground_displacement")?, q.n("spatial_reference_distance")?, q.n("spatial_decorrelation")?)
        .ok_or_else(|| q.refuse("en1998.spatial.set-a", &["spatial_decorrelation"], &["spatial_ground_displacement", "spatial_reference_distance"], "Enter a ground displacement and a reference distance that are not negative and a decorrelation distance above zero", "Eine Bodenverschiebung und einen Bezugsabstand, die nicht negativ sind, sowie einen Dekorrelationsabstand über null angeben"))?;
    Ok(vec![
        Row::new("set-a", "Same-sign Set A support displacement", "Gleichgerichtete Auflagerverschiebung nach Satz A", QuantityKind::Length,
            displacement, 0.0, format!("dri = min(εr Li, √2 dg) = {displacement:.6} m")).status(CheckStatus::Info),
        Row::new("strain", "Set A ground strain", "Bodendehnung nach Satz A", QuantityKind::Dimensionless,
            strain, 0.0, format!("εr = √2 dg / Lg = {strain:.8}")).status(CheckStatus::Info),
    ])
}

/// ↔️ EN 1998-2:2005+A2:2011 §3.3 Set B gives magnitudes to apply with opposite signs at adjacent supports.
pub fn bridge_spatial_set_b(q: &Inputs<'_>) -> Outcome {
    use crate::part_2::spatial_set_b;
    let displacement = spatial_set_b(q.n("spatial_left_spacing")?, q.n("spatial_right_spacing")?,
        q.n("spatial_governing_strain")?, q.n("spatial_opposite_factor")?)
        .ok_or_else(|| q.refuse("en1998.spatial.set-b", &[], &["spatial_left_spacing", "spatial_right_spacing", "spatial_governing_strain", "spatial_opposite_factor"], "Enter the distances to the adjacent supports, and a strain and a factor β_r that are not negative", "Die Abstände zu den Nachbarstützen sowie eine Dehnung und einen Faktor β_r angeben, die nicht negativ sind"))?;
    Ok(vec![Row::new("set-b", "Absolute displacement magnitude at this support", "Betrag der absoluten Verschiebung an diesem Auflager",
        QuantityKind::Length, displacement, 0.0, format!("|di| = βr εr Lav / 2 = {displacement:.6} m")).status(CheckStatus::Info)])
}

/// 📊️ EN 1998-2:2005+A2:2011 §3.3(7) SRSS with the governing pseudo-static effect.
pub fn bridge_spatial_effect(q: &Inputs<'_>) -> Outcome {
    use crate::part_2::spatial_combined_effect;
    let kind = match q.t("spatial_effect_kind")? {
        "force" => QuantityKind::Force,
        "moment" => QuantityKind::Moment,
        "movement" => QuantityKind::Length,
        _ => return Err(Refusal::new("en1998.spatial.effect-kind", &["spatial_effect_kind", "spatial_inertia", "spatial_effect_a", "spatial_effect_b"], "Select the kind of effect and use the same unit for all three values", "Die Art der Schnittgröße wählen und für alle drei Werte dieselbe Einheit verwenden")),
    };
    let values = [q.n("spatial_inertia")?, q.n("spatial_effect_a")?, q.n("spatial_effect_b")?];
    let effect = spatial_combined_effect(values[0], values[1], values[2]).ok_or_else(|| Refusal::new("en1998.spatial.effects", &["spatial_effect_kind", "spatial_inertia", "spatial_effect_a", "spatial_effect_b"], "Enter the three effects as numbers in the same unit", "Die drei Schnittgrößen als Zahlen in derselben Einheit angeben"))?;
    Ok(vec![Row::new("srss", "Combined structural effect", "Überlagerte Auswirkung", kind, effect, 0.0,
        format!("√(EI² + max(|EA|, |EB|)²) = {effect:.6}")).status(CheckStatus::Info)])
}

/// ⚓ Compare each documented silo connection resistance with 1.25 times the matched anchor resistance.
pub fn silo_anchor_connections(q: &Inputs<'_>) -> Outcome {
    let source = q.t("silo_anchor_source").unwrap_or("");
    let values = silo_anchor_connection::connection_resistances(q.t("silo_anchor_basis").ok() == Some("confirmed"), source, q.n("silo_anchor_resistance").ok(), q.n("silo_anchor_structure").ok(), q.n("silo_anchor_foundation").ok());
    let row = |key, en, de, value: Option<(f64, f64)>| match value {
        Some((demand, capacity)) => Row::new(key, en, de, QuantityKind::Force, demand, capacity, format!("1.25 × R_anchor = {demand:.3} N; R_connection = {capacity:.3} N")).cited(source),
        None => Row::evidence(key, en, de, CheckStatus::UnverifiedBasis, LocalizedCopy::new("Document the same anchor group, force mode, resistance basis and valid connection resistance.", "Gleiche Ankergruppe, Kraftrichtung, Widerstandsgrundlage und gültigen Anschlusswiderstand dokumentieren.")),
    };
    Ok(vec![
        row("structure", "Connection to structure", "Anschluss an das Tragwerk", values[0]),
        row("foundation", "Connection to foundation", "Anschluss an die Gründung", values[1]),
        Row::evidence("ductility", "Elasticity and ductility of anchorage", "Elastizität und Duktilität der Verankerung", CheckStatus::UnverifiedBasis, LocalizedCopy::new("Elastic seismic response, ductility and dissipative anchorage are not established by the resistance comparison.", "Elastisches Verhalten, Duktilität und dissipative Verankerung sind durch den Widerstandsvergleich nicht nachgewiesen.")),
    ])
}

/// 🛢️ Compare the matched tank elastic force limit with amplified pipe action.
pub fn tank_pipe_attachment(q: &Inputs<'_>) -> Outcome {
    let source = q.t("tank_attachment_source").unwrap_or("");
    let Some((demand, limit)) = tank_attachment::elastic_limit(q.t("tank_attachment_basis").ok() == Some("confirmed"), source, q.n("tank_attachment_factor").ok(), q.n("tank_attachment_action").ok(), q.n("tank_attachment_elastic").ok()) else {
        return Ok(vec![Row::evidence("basis", "Document the matched force, elastic limit and selected national factor", "Zugeordnete Kraft, elastischen Grenzwert und gewählten nationalen Beiwert dokumentieren", CheckStatus::UnverifiedBasis, LocalizedCopy::new("", ""))]);
    };
    Ok(vec![Row::new("elastic", "Amplified pipe force against elastic tank limit", "Überhöhte Rohrleitungskraft gegen elastischen Tankgrenzwert", QuantityKind::Force, demand, limit, format!("γp1 × F = {demand:.3} N; elastic limit = {limit:.3} N")).german(&format!("γp1 × F = {demand:.3} N; elastischer Grenzwert = {limit:.3} N")).cited(source)])
}

/// 🔧 Assesses documented tank piping displacement and yielding under EN 1998-4:2006 §4.5.2.3(1)–(2)P.
pub fn tank_piping_uls(q: &Inputs<'_>) -> Outcome {
    let unresolved = || Row::evidence("evidence", "Document the assessed displacement, selected factor and matched resistances", "Berücksichtigte Verschiebung, gewählten Beiwert und zugeordnete Widerstände dokumentieren", CheckStatus::UnverifiedBasis, LocalizedCopy::new("", ""));
    let source = q.t("tank_uls_source").unwrap_or("").trim();
    if source.is_empty() {
        return Ok(vec![unresolved()]);
    }
    let mut rows = Vec::with_capacity(2);
    let minimum = match q.t("tank_uls_basis").as_deref() {
        Ok("simplified") => {
            let Some(minimum) = q.n("tank_uls_anchor_distance").ok().zip(q.n("tank_uls_ground_displacement").ok())
                .and_then(|(distance, ground)| tank_attachment::minimum_pipe_displacement(distance, ground)) else {
                return Ok(vec![unresolved()]);
            };
            rows.push(Row::new("minimum-displacement", "Minimum imposed relative displacement", "Mindestens anzusetzende Relativverschiebung", QuantityKind::Length, minimum, 0.0,
                format!("Δ = (x / 500 m) × d_g = {minimum:.6} m")).cited(source).status(CheckStatus::Info));
            Some(minimum)
        }
        Ok("project") => None,
        _ => return Ok(vec![unresolved()]),
    };
    let applied = q.n("tank_uls_applied_displacement").ok();
    let result = tank_attachment::piping_connection_uls(source, applied, minimum, q.n("tank_uls_overstrength").ok(), q.n("tank_uls_pipe_resistance").ok(), q.n("tank_uls_connection_resistance").ok());
    rows.push(match result {
        Some((demand, limit)) => Row::new("connection-yielding", "Piping overstrength against tank connection yield limit", "Überfestigkeit der Rohrleitung gegen Fließgrenze des Tankanschlusses", QuantityKind::Force, demand, limit,
            format!("γp2 × R_pipe = {demand:.3} N; R_connection = {limit:.3} N; Δ = {:.6} m", applied.unwrap_or_default())).cited(source),
        None => unresolved(),
    });
    Ok(rows)
}

/// ⚗️ Reports separately the secondary containment layout and documented leak-tightness under the enclosed system ULS action.
pub fn tank_bunding(q: &Inputs<'_>) -> Outcome {
    use tank_bunding::{Arrangement, Integrity};

    let text = |key| q.t(key).unwrap_or("").trim();
    let layout_source = text("tank_bund_layout_source");
    let integrity_source = text("tank_bund_integrity_source");
    let (arrangement, integrity) = tank_bunding::assess(text("tank_bund_scope"), layout_source, text("tank_bund_layout"),
        text("tank_bund_consequence"), text("tank_bund_integrity"), integrity_source);
    let (layout_status, layout_en, layout_de) = match arrangement {
        Arrangement::Individual => (CheckStatus::Pass, "Individual containment is recorded for every tank in scope.", "Für jeden betroffenen Tank ist eine eigene Sekundärumschließung dokumentiert."),
        Arrangement::Shared => (CheckStatus::Pass, "The project assessment supports shared containment for this group.", "Die Projektbewertung stützt die gemeinsame Sekundärumschließung dieser Tankgruppe."),
        Arrangement::Missing => (CheckStatus::Fail, "The documented layout has no containment for the tanks in scope.", "Die dokumentierte Anordnung hat keine Sekundärumschließung für die betroffenen Tanks."),
        Arrangement::SharedSingle => (CheckStatus::Fail, "The recorded group arrangement does not cover this single tank.", "Die dokumentierte Gruppenanordnung deckt diesen Einzeltank nicht ab."),
        Arrangement::SharedSevere => (CheckStatus::Fail, "Severe failure consequences require individual containment.", "Bei schwerwiegenden Versagensfolgen ist eine eigene Sekundärumschließung für jeden Tank erforderlich."),
        Arrangement::Unverified => (CheckStatus::UnverifiedBasis, "Document the tank scope, containment layout and, for shared containment, the consequences of failure.", "Tankumfang, Anordnung der Sekundärumschließung und bei gemeinsamer Umschließung die Versagensfolgen dokumentieren."),
    };
    let (integrity_status, integrity_en, integrity_de) = match integrity {
        Integrity::LeakTight => (CheckStatus::Pass, "The referenced assessment confirms leak-tightness under the enclosed system’s design earthquake at ULS.", "Der angegebene Nachweis bestätigt die Dichtheit beim Bemessungserdbeben des umschlossenen Systems im Grenzzustand der Tragfähigkeit."),
        Integrity::Leakage => (CheckStatus::Fail, "The referenced ULS assessment reports leakage or loss of integrity.", "Der angegebene Nachweis im Grenzzustand der Tragfähigkeit ergibt Leckage oder Verlust der Integrität."),
        Integrity::Unverified => (CheckStatus::UnverifiedBasis, "Document a leak-tightness assessment under the enclosed system’s ULS seismic action.", "Dichtheitsnachweis unter der seismischen Einwirkung des umschlossenen Systems im Grenzzustand der Tragfähigkeit dokumentieren."),
    };
    let evidence = |en, de, source: &str| if source.is_empty() { LocalizedCopy::new(en, de) }
        else { LocalizedCopy::new(format!("{en} Source: {source}."), format!("{de} Quelle: {source}.")) };
    Ok(vec![
        Row::evidence("arrangement", "Secondary containment arrangement", "Anordnung der Sekundärumschließung", layout_status, evidence(layout_en, layout_de, layout_source)),
        Row::evidence("integrity", "Seismic leak-tightness", "Dichtheit beim Bemessungserdbeben", integrity_status, evidence(integrity_en, integrity_de, integrity_source)),
    ])
}

/// 🧯 Reports tank freeboard against calculated wave height, or the documented eligible protection assessment.
pub fn tank_freeboard(q: &Inputs<'_>) -> Outcome {
    use tank_freeboard::Assessment;

    let source = q.t("tank_slosh_source").unwrap_or("").trim();
    let protection_source = q.t("tank_slosh_protection_source").unwrap_or("").trim();
    let assessment = tank_freeboard::assess(q.t("tank_slosh_scope").unwrap_or(""), source,
        q.n("tank_slosh_wave").ok().zip(q.n("tank_slosh_freeboard").ok()),
        q.t("tank_slosh_protection").unwrap_or(""), protection_source);
    let row = match assessment {
        Assessment::Freeboard { wave, available } => {
            let comparison = Row::new("freeboard", "Wave height against available freeboard", "Wellenhöhe gegen vorhandenes Freibord",
                QuantityKind::Length, wave, available, format!("d = {wave:.3} m; h = {available:.3} m")).cited(source);
            if wave == 0.0 { comparison.status(CheckStatus::Info) } else { comparison }
        }
        Assessment::Roof => Row::evidence("roof", "Roof uplift protection", "Dachwiderstand gegen Aufwärtsdruck", CheckStatus::Pass,
            LocalizedCopy::new(format!("The referenced project assessment verifies the roof for the associated uplift pressure. Source: {protection_source}."),
                format!("Der angegebene Projektnachweis bestätigt den Dachwiderstand gegen den zugehörigen Aufwärtsdruck. Quelle: {protection_source}."))),
        Assessment::Spillway => Row::evidence("spillway", "Controlled overflow", "Kontrollierter Überlauf", CheckStatus::Pass,
            LocalizedCopy::new(format!("The referenced project assessment verifies controlled spilling through the overflow. Source: {protection_source}."),
                format!("Der angegebene Projektnachweis bestätigt die kontrollierte Ableitung über den Überlauf. Quelle: {protection_source}."))),
        Assessment::Inadequate => Row::evidence("protection", "Reduced-freeboard protection", "Schutz bei reduziertem Freibord", CheckStatus::Fail,
            LocalizedCopy::new(format!("The assessment reports inadequate protection for the reduced freeboard. Source: {protection_source}."),
                format!("Der Nachweis ergibt unzureichenden Schutz bei reduziertem Freibord. Quelle: {protection_source}."))),
        Assessment::Unverified => Row::evidence("basis", "Sloshing assessment evidence", "Nachweisgrundlage zum Schwappen", CheckStatus::UnverifiedBasis,
            LocalizedCopy::new("Document the spillage consequences, assessed wave height, available freeboard and any permitted alternative design.",
                "Überlauffolgen, berechnete Wellenhöhe, vorhandenes Freibord und gegebenenfalls die zulässige alternative Konstruktion dokumentieren.")),
    };
    Ok(vec![row])
}

/// 🛡️ Compares panel stresses with the steel tank shell limits for each design pressure extreme.
pub fn tank_shell_buckling(q: &Inputs<'_>) -> Outcome {
    let source = q.t("tank_shell_source").unwrap_or("").trim();
    let number = |key| q.n(key).ok().filter(|value| value.is_finite() && *value >= 0.0);
    let minimum = number("tank_shell_min_pressure");
    let maximum = number("tank_shell_max_pressure");
    let shell = (|| {
        if source.is_empty() || minimum.zip(maximum).is_some_and(|(min, max)| min > max) {
            return None;
        }
        tank_shell_buckling::Shell::new(number("tank_shell_radius")?, number("tank_shell_thickness")?,
            number("tank_shell_modulus")?, number("tank_shell_yield_stress")?)
    })();
    let elastic = shell.as_ref().and_then(|shell| shell.elastic_limit(minimum?, q.t("tank_shell_quality").ok()?));
    let plastic = shell.as_ref().and_then(|shell| shell.plastic_limit(maximum?));
    let comparison = |key, en, de, values: Option<(f64, f64)>, formula: &str, missing: LocalizedCopy| {
        let Some((stress, limit)) = values else {
            return Row::evidence(key, en, de, CheckStatus::UnverifiedBasis, missing);
        };
        let details = format!("{formula}: σm = {:.3} MPa; σlim = {:.3} MPa", stress / 1e6, limit / 1e6);
        if limit == 0.0 {
            return Row::evidence(key, en, de, CheckStatus::Fail, LocalizedCopy::new(format!("{details}. Source: {source}."),
                format!("{}. Quelle: {source}.", german_steps(&details))));
        }
        Row::new(key, en, de, QuantityKind::Stress, stress, limit, details).cited(source)
    };
    Ok(vec![
        comparison("elastic-buckling", "Elastic shell buckling", "Elastisches Schalenbeulen",
            number("tank_shell_elastic_demand").filter(|stress| *stress > 0.0).zip(elastic), "A.62–A.68",
            LocalizedCopy::new("Document the cylindrical section, fabrication quality and compressive demand at the minimum seismic pressure. The normalized pressure must be below 5.",
                "Zylindrischen Schnitt, Ausführungsqualität und Druckbeanspruchung beim kleinsten seismischen Innendruck dokumentieren. Der normierte Innendruck muss unter 5 liegen.")),
        comparison("elastic-plastic-collapse", "Elastic-plastic shell collapse", "Elastisch-plastisches Schalenversagen",
            number("tank_shell_plastic_demand").filter(|stress| *stress > 0.0).zip(plastic), "A.69",
            LocalizedCopy::new("Document the cylindrical section and compressive demand at the maximum seismic pressure. The corresponding hoop stress must be within the yield limit.",
                "Zylindrischen Schnitt und Druckbeanspruchung beim größten seismischen Innendruck dokumentieren. Die resultierende Umfangsspannung darf die Streckgrenze nicht überschreiten.")),
    ])
}

/// 🪚️ Compares base-plate hinge rotation with the documented deformation capacity.
pub fn tank_base_plate_rotation(q: &Inputs<'_>) -> Outcome {
    use tank_base_plate_rotation::{Assessment, Geometry};

    let basis = q.t("tank_base_plate_basis").unwrap_or("");
    let source = q.t("tank_base_plate_source").unwrap_or("").trim();
    let capacity_source = q.t("tank_base_plate_capacity_source").unwrap_or("").trim();
    let geometry = Geometry {
        radius: q.n("tank_base_plate_radius").ok(),
        separation: q.n("tank_base_plate_separation").ok(),
        uplift: q.n("tank_base_plate_uplift").ok(),
    };
    let row = match tank_base_plate_rotation::assess(basis, source, geometry, q.n("tank_base_plate_capacity").ok(), capacity_source) {
        Assessment::Rotation { demand, capacity, passes } => {
            let rule = format!("A.61: θ = 2w/L − w/(2R) = {demand:.6} rad; θlim = {capacity:.6} rad.");
            let details = if basis == "annex-020" {
                LocalizedCopy::new(format!("{rule} The documented 0.05 steel strain and 2s plastic hinge give 0.20 rad. Source: {source}."),
                    format!("{} Die dokumentierte Stahldehnung 0,05 und Gelenklänge 2s ergeben 0,20 rad. Quelle: {source}.", german_steps(&rule)))
            } else {
                LocalizedCopy::new(format!("{rule} Uplift assessment: {source}. Rotation capacity: {capacity_source}."),
                    format!("{} Nachweis zum Abheben: {source}. Rotationskapazität: {capacity_source}.", german_steps(&rule)))
            };
            let mut row = Row::new("hinge-rotation", "Plastic hinge rotation (rad)", "Plastische Gelenkrotation (rad)",
                QuantityKind::Dimensionless, demand, capacity, String::new())
                .status(if passes { CheckStatus::Pass } else { CheckStatus::Fail });
            row.steps = details;
            row
        }
        Assessment::NoUplift => Row::evidence("no-uplift", "No uplift at the assessed tank base", "Kein Abheben am untersuchten Tankboden",
            CheckStatus::NotApplicable, LocalizedCopy::new(format!("The referenced seismic assessment reports no uplift. Source: {source}."),
                format!("Der angegebene Erdbebennachweis ergibt kein Abheben. Quelle: {source}."))),
        Assessment::Unverified => Row::evidence("basis", "Base plate rotation assessment evidence", "Nachweisgrundlage zur Bodenplattenrotation",
            CheckStatus::UnverifiedBasis, LocalizedCopy::new("Document the unanchored cylindrical steel tank and the partial separation and uplift, or verify absence of uplift. Document the applicable hinge capacity.",
                "Unverankerten zylindrischen Stahltank und teilweises Abheben dokumentieren oder fehlendes Abheben nachweisen. Maßgebende Gelenkkapazität belegen.")),
    };
    Ok(vec![row])
}

/// 🧱️ Records the seismic stress and strain findings for the tank wall-to-bottom corner.
pub fn tank_corner_integrity(q: &Inputs<'_>) -> Outcome {
    use tank_corner_integrity::Assessment;

    let read = |key| q.t(key).unwrap_or("").trim();
    let (anchorage, location, analysis, criteria) = (read("tank_corner_anchorage"), read("tank_corner_location"), read("tank_corner_analysis"), read("tank_corner_criteria"));
    let (stress, strain) = (read("tank_corner_stress"), read("tank_corner_strain"));
    let disposition = |finding| match finding {
        "acceptable" => ("meets the criteria", "erfüllt die Kriterien"),
        "deficient" => ("does not meet the criteria", "erfüllt die Kriterien nicht"),
        _ => ("unverified", "ungeprüft"),
    };
    let (status, basis_complete) = match tank_corner_integrity::assess(anchorage, location, analysis, criteria, stress, strain) {
        Assessment::Verified => (CheckStatus::Pass, true),
        Assessment::Deficient => (CheckStatus::Fail, true),
        Assessment::Incomplete => (CheckStatus::UnverifiedBasis, true),
        Assessment::UnverifiedBasis => (CheckStatus::UnverifiedBasis, false),
    };
    let (stress_en, stress_de) = disposition(stress);
    let (strain_en, strain_de) = disposition(strain);
    let explanation = if basis_complete {
        LocalizedCopy::new(format!("{location}. Stress assessment: {stress_en}. Strain assessment: {strain_en}. Seismic analysis: {analysis}. Acceptance criteria: {criteria}."),
            format!("{location}. Spannungsbewertung: {stress_de}. Dehnungsbewertung: {strain_de}. Erdbebenberechnung: {analysis}. Beurteilungskriterien: {criteria}."))
    } else {
        LocalizedCopy::new("Identify the tank anchorage and corner. Link the seismic analysis and acceptance criteria for both stress and strain at the same connection.",
            "Tankverankerung und Anschluss angeben. Erdbebenberechnung und Beurteilungskriterien für Spannungen und Dehnungen am selben Anschluss hinterlegen.")
    };
    Ok(vec![Row::evidence("corner-integrity", "Seismic corner integrity", "Integrität des Anschlusses beim Erdbeben", status, explanation)])
}

/// 🛡️ Reports the A.60 membrane estimate or the need for external bending analysis.
pub fn tank_base_plate_membrane(q: &Inputs<'_>) -> Outcome {
    use tank_base_plate_membrane::{Assessment, Plate};

    let basis = q.t("tank_plate_membrane_basis").unwrap_or("");
    let source = q.t("tank_plate_membrane_source").unwrap_or("").trim();
    let plate = (|| Some(Plate {
        radius: q.n("tank_plate_membrane_radius").ok()?,
        separation: q.n("tank_plate_membrane_separation").ok()?,
        thickness: q.n("tank_plate_membrane_thickness").ok()?,
        modulus: q.n("tank_plate_membrane_modulus").ok()?,
        poisson: q.n("tank_plate_membrane_poisson").ok()?,
        pressure: q.n("tank_plate_membrane_pressure").ok()?,
    }))();
    let row = match tank_base_plate_membrane::assess(basis, source, plate) {
        Assessment::Estimate(stress) => {
            let rule = format!("A.60: σrb = {:.6} MPa.", stress / 1e6);
            let mut row = Row::new("radial-membrane", "Radial membrane stress estimate", "Geschätzte radiale Membranspannung",
                QuantityKind::Stress, stress, 0.0, String::new()).status(CheckStatus::Info);
            row.steps = LocalizedCopy::new(format!("{rule} Source: {source}."), format!("{} Quelle: {source}.", german_steps(&rule)));
            row
        }
        Assessment::AnalysisRequired => Row::evidence("bending-model", "Plate bending governs", "Plattenbiegung ist maßgebend", CheckStatus::UnverifiedBasis,
            LocalizedCopy::new(format!("Use finite-element analysis of the uplifted base plate to evaluate stresses. Source: {source}."),
                format!("Spannungen der abgehobenen Bodenplatte mit der Finite-Elemente-Methode ermitteln. Quelle: {source}."))),
        Assessment::Unverified => Row::evidence("basis", "Membrane stress assessment evidence", "Nachweisgrundlage zur Membranspannung", CheckStatus::UnverifiedBasis,
            LocalizedCopy::new("Document an unanchored cylindrical steel tank, the partial base uplift and the applicable stress model. For A.60, enter the base pressure and plate properties.",
                "Unverankerten zylindrischen Stahltank, teilweises Abheben des Bodens und maßgebendes Spannungsmodell dokumentieren. Für A.60 Bodendruck und Plattenkennwerte eingeben.")),
    };
    Ok(vec![row])
}

/// 🏗️ Checks the pipeline analysis factor and the corresponding amplified support resistance.
pub fn pipe_support_seismic_factor(q: &Inputs<'_>) -> Outcome {
    let source = q.t("pipe_seismic_support_source").unwrap_or("").trim();
    let number = |key| q.n(key).ok();
    let assessment = pipe_support_seismic_factor::assess(q.t("pipe_seismic_support_scope").unwrap_or(""), source,
        number("pipe_seismic_support_radius").zip(number("pipe_seismic_support_thickness")),
        number("pipe_seismic_support_q"), number("pipe_seismic_support_force"), number("pipe_seismic_support_resistance"));
    let Some(assessment) = assessment else {
        return Ok(vec![Row::evidence("basis", "Pipeline and support assessment evidence", "Nachweisgrundlage für Rohrleitung und Auflager",
            CheckStatus::UnverifiedBasis, LocalizedCopy::new("Document an above-ground non-isolated welded steel pipeline, its radius and wall thickness, and the identified support analysis.",
                "Oberirdische geschweißte Stahlrohrleitung ohne seismische Isolierung, Radius und Wanddicke sowie die zugehörige Auflagerberechnung dokumentieren."))]);
    };
    let maximum = assessment.maximum_q;
    let pipe = if let Some(selected) = assessment.selected_q {
        let status = if selected <= maximum { CheckStatus::Pass } else { CheckStatus::Fail };
        Row::new("pipe-q", "Selected pipeline behaviour factor", "Gewählter Verhaltensbeiwert der Rohrleitung",
            QuantityKind::Dimensionless, selected, maximum, format!("q = {selected:.3}; qmax = {maximum:.1}")).cited(source).status(status)
    } else {
        Row::evidence("pipe-q", "Selected pipeline behaviour factor", "Gewählter Verhaltensbeiwert der Rohrleitung",
            CheckStatus::UnverifiedBasis, LocalizedCopy::new(format!("Record the q used in the analysis. The section allows up to {maximum:.1}."),
                format!("Den in der Berechnung verwendeten Wert q erfassen. Der Querschnitt erlaubt bis zu {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{maximum:.1}")))))
    };
    let mut rows = vec![pipe];
    if let Some(factor) = assessment.amplification {
        rows.push(Row::new("support-amplification", "Amplification of the analysed support effect", "Überhöhung der berechneten Auflagerbeanspruchung",
            QuantityKind::Dimensionless, factor, 0.0, format!("(1 + q)/2 = {factor:.3}")).cited(source).status(CheckStatus::Info));
    }
    let support = if let Some((force, resistance)) = assessment.support {
        let details = format!("FEd = {:.3} kN; FRd = {:.3} kN", force / 1000.0, resistance / 1000.0);
        if resistance == 0.0 {
            let status = if force == 0.0 { CheckStatus::Pass } else { CheckStatus::Fail };
            Row::evidence("support-resistance", "Amplified support force against design resistance", "Überhöhte Auflagerkraft gegen Bemessungswiderstand",
                status, LocalizedCopy::new(&details, german_steps(&details))).cited(source)
        } else {
            Row::new("support-resistance", "Amplified support force against design resistance", "Überhöhte Auflagerkraft gegen Bemessungswiderstand",
                QuantityKind::Force, force, resistance, details).cited(source)
        }
    } else {
        Row::evidence("support-resistance", "Amplified support force against design resistance", "Überhöhte Auflagerkraft gegen Bemessungswiderstand",
            CheckStatus::UnverifiedBasis, LocalizedCopy::new("Use an admissible q and enter the seismic support force and design resistance for the same effect.",
                "Einen zulässigen Wert q verwenden und die seismische Auflagerkraft und den Bemessungswiderstand für dieselbe Beanspruchung angeben."))
    };
    rows.push(support);
    Ok(rows)
}

/// 🧭️ EN 1998-4 §5.4.2(4)P–(5)P requires direction combination and conditionally requires spatially varying ground motion.
pub fn pipe_seismic_analysis(q: &Inputs<'_>) -> Outcome {
    use pipe_seismic_analysis::Finding;

    let read = |key| q.t(key).unwrap_or("");
    let reference = read("pipe_seismic_analysis_reference").trim();
    let (directions, variability) = pipe_seismic_analysis::assess(
        read("pipe_seismic_analysis_scope"), reference, q.n("pipe_seismic_analysis_length").ok(),
        read("pipe_seismic_analysis_geology"), read("pipe_seismic_analysis_topography"),
        read("pipe_seismic_analysis_directions"), read("pipe_seismic_analysis_variability"),
    );
    let row = |key, en, de, finding, rule_en, rule_de| {
        let (status, evidence_en, evidence_de) = match finding {
            Finding::Included => (CheckStatus::Pass, "Documented in the referenced analysis.", "In der angegebenen Berechnung dokumentiert."),
            Finding::Omitted => (CheckStatus::Fail, "The referenced analysis omits the required assessment.", "Die vorgeschriebene Untersuchung fehlt in der angegebenen Berechnung."),
            Finding::Unreviewed => (CheckStatus::UnverifiedBasis, "The required assessment has not been reviewed.", "Die vorgeschriebene Untersuchung wurde noch nicht bewertet."),
            Finding::UnconfirmedRoute => (CheckStatus::UnverifiedBasis, "Confirm pipeline length and both route conditions.", "Rohrleitungslänge und beide Trassenmerkmale bestätigen."),
            Finding::MissingBasis => (CheckStatus::UnverifiedBasis, "Identify the above-ground pipeline and its analysis and route evidence.", "Die oberirdische Rohrleitung und ihre Berechnungs- und Trassennachweise bezeichnen."),
            Finding::OutsideScope => (CheckStatus::NotApplicable, "The pipeline is outside the above-ground scope.", "Die Rohrleitung liegt außerhalb des Anwendungsbereichs für oberirdische Rohrleitungen."),
            Finding::NoTrigger => (CheckStatus::NotApplicable, "Length is at most 600 m and both route triggers are absent.", "Die Länge beträgt höchstens 600 m, und beide Trassenmerkmale liegen nicht vor."),
        };
        let source = if reference.is_empty() { String::new() } else { format!(" ({reference})") };
        Row::evidence(key, en, de, status, LocalizedCopy::new(
            format!("{rule_en} {evidence_en}{source}"),
            format!("{rule_de} {evidence_de}{source}"),
        ))
    };
    Ok(vec![
        row("directions", "Orthogonal directions and combined response", "Orthogonale Richtungen und kombinierte Antwort", directions,
            "Apply the seismic action separately in two orthogonal directions and combine the maximum response according to EN 1998-1 §4.3.3.5.1(2)–(3).",
            "Die Erdbebeneinwirkung getrennt in zwei orthogonalen Richtungen ansetzen und die maximale Antwort nach EN 1998-1 §4.3.3.5.1(2)–(3) kombinieren."),
        row("variability", "Spatial variability of ground motion", "Räumliche Veränderlichkeit der Bodenbewegung", variability,
            "Consider spatial variation when the pipeline exceeds 600 m, crosses a geological discontinuity or encounters marked topographical changes.",
            "Räumliche Veränderungen berücksichtigen, wenn die Rohrleitung länger als 600 m ist, geologische Diskontinuitäten kreuzt oder ausgeprägte Geländeänderungen aufweist."),
    ])
}

/// 🧷️ Reports the differential seismic movement of an identified above-ground pipeline support pair.
pub fn pipe_support_differential_movement(q: &Inputs<'_>) -> Outcome {
    use pipe_support_differential_movement::Assessment;

    let read = |key| q.t(key).unwrap_or("");
    let reference = read("pipe_differential_reference").trim();
    let number = |key| q.n(key).ok();
    let assessment = pipe_support_differential_movement::assess(
        read("pipe_differential_support"), read("pipe_differential_ground"), reference, read("pipe_differential_method"),
        number("pipe_differential_relative"), number("pipe_differential_first_peak").zip(number("pipe_differential_second_peak")),
    );
    let (status, values, steps) = match assessment {
        Assessment::OutsideScope => (CheckStatus::NotApplicable, None, LocalizedCopy::new(
            "The pair is outside the support scope of this assessment.", "Das Auflagerpaar liegt außerhalb des Anwendungsbereichs dieses Nachweises.")),
        Assessment::NoGroundTrigger => (CheckStatus::NotApplicable, None, LocalizedCopy::new(
            format!("The supports bear directly on the ground. Ground failure and permanent deformation are documented as unlikely ({reference})."),
            format!("Die Auflager liegen unmittelbar auf dem Baugrund. Bodenversagen und bleibende Verformungen wurden als unwahrscheinlich bewertet ({reference})."))),
        Assessment::Unverified => (CheckStatus::UnverifiedBasis, None, LocalizedCopy::new(
            "Identify the supports, assessed direction and reference. For ground supports, assess ground failure and permanent deformation. For separate structures, give the relative response or both absolute peaks in the same direction.",
            "Auflager, bewertete Richtung und Nachweisquelle angeben. Bei Auflagern auf dem Baugrund Bodenversagen und bleibende Verformungen bewerten. Bei unterschiedlichen Tragwerken die Relativantwort oder beide absoluten Höchstwerte derselben Richtung angeben.")),
        Assessment::GroundMovement(value) => (CheckStatus::Info, Some(value), LocalizedCopy::new(
            format!("Differential movement from the ground displacement assessment ({reference})."),
            format!("Relativbewegung aus der Bewertung der Baugrundverschiebung ({reference})."))),
        Assessment::SeismicResponse(value) => (CheckStatus::Info, Some(value), LocalizedCopy::new(
            format!("Differential movement from the matched seismic response analysis ({reference})."),
            format!("Relativbewegung aus der zugehörigen Erdbebenberechnung ({reference})."))),
        Assessment::AbsoluteEnvelope(value) => (CheckStatus::Info, Some(value), LocalizedCopy::new(
            format!("Upper bound for the relative component from the sum of the two absolute displacement peaks in the same direction ({reference})."),
            format!("Obere Schranke der Relativkomponente aus der Summe der beiden absoluten Verschiebungshöchstwerte derselben Richtung ({reference})."))),
    };
    Ok(vec![Row {
        key: "movement", en: "Relative support movement", de: "Relativbewegung der Auflager",
        values: values.map(|value| (QuantityKind::Length, value, value)), steps, status: Some(status),
    }])
}

/// 💧️ Records joint tightness at the governing combined deformation of the minimum operating seismic case.
pub fn pipe_joint_tightness(q: &Inputs<'_>) -> Outcome {
    use pipe_joint_tightness::Assessment;

    let read = |key| q.t(key).unwrap_or("").trim();
    let references = [read("above_ground_joint_id"), read("above_ground_joint_analysis"), read("above_ground_joint_qualification")];
    let deformation = q.n("above_ground_joint_axial").ok().zip(q.n("above_ground_joint_rotation").ok());
    let assessment = pipe_joint_tightness::assess(read("above_ground_joint_scope"), read("above_ground_joint_basis"),
        references, deformation, read("above_ground_joint_finding"));
    let (status, evidence_en, evidence_de) = match assessment {
        Assessment::OutsideScope => (CheckStatus::NotApplicable, "The pipeline is outside the above-ground scope.", "Die Rohrleitung liegt außerhalb des Anwendungsbereichs für oberirdische Rohrleitungen."),
        Assessment::MissingCombinedBasis => (CheckStatus::UnverifiedBasis,
            "Identify the joint and document the governing signed axial displacement and simultaneous rotation, the minimum operating seismic analysis, and the matching tightness evidence.",
            "Rohrverbindung bezeichnen und die maßgebende vorzeichenbehaftete Axialverschiebung und gleichzeitige Verdrehung, die Erdbebenberechnung für das Mindestbetriebsniveau und den zugehörigen Dichtheitsnachweis dokumentieren."),
        Assessment::Unreviewed => (CheckStatus::UnverifiedBasis,
            "Review whether joint damage under the documented combined motion could lead to loss of tightness.",
            "Bewerten, ob Schäden bei der dokumentierten kombinierten Verformung zu Dichtheitsverlust führen können."),
        Assessment::Retained => (CheckStatus::Pass, "The referenced evidence confirms that joint tightness is retained.", "Der angegebene Nachweis bestätigt, dass die Rohrverbindung dicht bleibt."),
        Assessment::Damage => (CheckStatus::Fail, "The referenced evidence identifies damage that could cause loss of tightness.", "Der angegebene Nachweis weist Schäden aus, die zu Dichtheitsverlust führen können."),
    };
    let mut explanation = LocalizedCopy::new(evidence_en, evidence_de);
    if matches!(assessment, Assessment::Unreviewed | Assessment::Retained | Assessment::Damage) {
        if let Some((axial, rotation)) = deformation {
            let [joint, analysis, qualification] = references;
            explanation = LocalizedCopy::new(
                format!("{evidence_en} {joint} ({analysis}, {qualification}), Δ = {axial:.6} m, |θ| = {rotation:.6} rad."),
                format!("{evidence_de} {joint} ({analysis}, {qualification}), Δ = {} m, |θ| = {} rad.", semio_s_plugin_norm_compliance::german_number(format_args!("{axial:.6}")), semio_s_plugin_norm_compliance::german_number(format_args!("{rotation:.6}"))),
            );
        }
    }
    Ok(vec![Row::evidence("tightness", "Tightness under combined deformation", "Dichtheit bei kombinierter Verformung", status, explanation)])
}

/// 📈️ Reports the applied acceleration for the linear-elastic lateral-force method at a pipeline support.
pub fn pipe_lateral_force_acceleration(q: &Inputs<'_>) -> Outcome {
    use pipe_lateral_force_acceleration::Assessment;

    let read = |key| q.t(key).unwrap_or("").trim();
    let reference = read("pipe_lateral_force_reference");
    let justification = read("pipe_lateral_force_justification");
    let assessment = pipe_lateral_force_acceleration::assess(read("pipe_lateral_force_scope"), reference,
        read("pipe_lateral_force_method"), q.n("pipe_lateral_force_peak").ok(),
        q.n("pipe_lateral_force_justified").ok(), justification);
    let (status, values, steps) = match assessment {
        Assessment::OutsideScope => (CheckStatus::NotApplicable, None, LocalizedCopy::new(
            "The case uses a different pipeline scope or analysis method.", "Für den Fall gilt ein anderer Rohrleitungsbereich oder ein anderes Berechnungsverfahren.")),
        Assessment::Unverified => (CheckStatus::UnverifiedBasis, None, LocalizedCopy::new(
            "Identify the analyzed support and direction, then provide the governing support spectrum peak or the separately justified project acceleration and its basis.",
            "Untersuchtes Auflager und Richtung bezeichnen. Dann den maßgebenden Spektralhöchstwert am Auflager oder die gesondert begründete projektbezogene Beschleunigung mit ihrer Grundlage angeben.")),
        Assessment::SupportSpectrum { peak, applied } => (CheckStatus::Info, Some(applied), LocalizedCopy::new(
            format!("The accepted support-spectrum value is 1.5 × {peak:.3} m/s² = {applied:.3} m/s² ({reference})."),
            format!("Der zulässige Spektralwert am Auflager beträgt 1,5 × {} m/s² = {} m/s² ({reference}).", semio_s_plugin_norm_compliance::german_number(format_args!("{peak:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{applied:.3}"))))),
        Assessment::ProjectJustified(applied) => (CheckStatus::Info, Some(applied), LocalizedCopy::new(
            format!("Applied project acceleration from the separate justification ({reference}, {justification})."),
            format!("Angesetzte Projektbeschleunigung aus der gesonderten Begründung ({reference}, {justification})."))),
    };
    Ok(vec![Row {
        key: "applied-acceleration", en: "Applied lateral acceleration", de: "Angesetzte Horizontalbeschleunigung",
        values: values.map(|value| (QuantityKind::Acceleration, value, value)), steps, status: Some(status),
    }])
}

/// 🧮️ Calculates the envelope for each documented, matching horizontal response component.
pub fn pipe_orthogonal_response(q: &Inputs<'_>) -> Outcome {
    use pipe_orthogonal_response::Method;

    let basis = |status, steps| Row::evidence("basis", "Horizontal response basis", "Grundlage der horizontalen Antwort", status, steps);
    let unknown = || basis(CheckStatus::UnverifiedBasis, LocalizedCopy::new(
        "Identify the response location and component, the two orthogonal analysis directions, and a combination rule. Enter both effects for at least one component.",
        "Antwortort und -komponente, beide orthogonalen Berechnungsrichtungen und eine Kombinationsregel angeben. Für mindestens eine Komponente beide Effekte eingeben."));
    let reference = q.t("pipe_orthogonal_reference").unwrap_or("").trim();
    let method = match q.t("pipe_orthogonal_method").unwrap_or("") {
        "outside" => return Ok(vec![basis(CheckStatus::NotApplicable, LocalizedCopy::new(
            "The case is outside the scope of separate horizontal pipeline response combination.",
            "Der Fall liegt außerhalb des Anwendungsbereichs für die getrennte horizontale Antwortkombination der Rohrleitung."))]),
        "srss" if !reference.is_empty() => Method::Srss,
        "hundred-thirty" if !reference.is_empty() => Method::HundredThirty,
        _ => return Ok(vec![unknown()]),
    };
    let components = [
        ("force", "Combined force", "Kombinierte Kraft", QuantityKind::Force, "pipe_orthogonal_force_x", "pipe_orthogonal_force_y"),
        ("moment", "Combined moment", "Kombiniertes Moment", QuantityKind::Moment, "pipe_orthogonal_moment_x", "pipe_orthogonal_moment_y"),
        ("displacement", "Combined displacement", "Kombinierte Verschiebung", QuantityKind::Length, "pipe_orthogonal_displacement_x", "pipe_orthogonal_displacement_y"),
        ("stress", "Combined stress", "Kombinierte Spannung", QuantityKind::Stress, "pipe_orthogonal_stress_x", "pipe_orthogonal_stress_y"),
        ("strain", "Combined strain", "Kombinierte Dehnung", QuantityKind::Dimensionless, "pipe_orthogonal_strain_x", "pipe_orthogonal_strain_y"),
    ];
    let (method_en, method_de) = method.name();
    let mut rows: Vec<_> = components.into_iter().filter_map(|(key, en, de, kind, x_key, y_key)| {
        let (x, y) = (q.n(x_key).ok(), q.n(y_key).ok());
        if x.is_none() && y.is_none() {
            return None;
        }
        let values = x.zip(y).and_then(|(x, y)| method.combine(x, y));
        Some(match values {
            Some(value) => Row {
                key, en, de, values: Some((kind, value, value)), status: Some(CheckStatus::Info),
                steps: LocalizedCopy::new(format!("{method_en} ({reference})."), format!("{method_de} ({reference}).")),
            },
            None => Row::evidence(key, en, de, CheckStatus::UnverifiedBasis, LocalizedCopy::new(
                "Both finite, separate directional effects are needed for this response component.",
                "Für diese Antwortkomponente sind beide endlichen, getrennt ermittelten Richtungseffekte erforderlich.")),
        })
    }).collect();
    if rows.is_empty() {
        rows.push(unknown());
    }
    Ok(rows)
}

/// 🏗️ Reviews separately the dynamic model capabilities and the applicable pipeline modelling effects.
pub fn pipe_dynamic_model_review(q: &Inputs<'_>) -> Outcome {
    use pipe_dynamic_model_review::Assessment;

    let read = |key| q.t(key).unwrap_or("").trim();
    let scope = read("pipe_dynamic_model_scope");
    let reference = read("pipe_dynamic_model_reference");
    let basis = |status, steps| Row::evidence("basis", "Dynamic model basis", "Grundlage des dynamischen Modells", status, steps);
    if scope == "outside" {
        return Ok(vec![basis(CheckStatus::NotApplicable, LocalizedCopy::new(
            "The pipeline is outside the above-ground scope.", "Die Rohrleitung liegt außerhalb des Anwendungsbereichs für oberirdische Rohrleitungen."))]);
    }
    if scope != "above-ground" || reference.is_empty() {
        return Ok(vec![basis(CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the above-ground pipeline and the reviewed revision of its dynamic model.",
            "Oberirdische Rohrleitung und überprüften Stand des dynamischen Modells bezeichnen."))]);
    }
    let factors = [
        ("stiffness", "System stiffness", "Steifigkeit des Systems", "pipe_dynamic_model_stiffness", None),
        ("damping", "System damping", "Dämpfung des Systems", "pipe_dynamic_model_damping", None),
        ("mass", "System mass properties", "Masseneigenschaften des Systems", "pipe_dynamic_model_mass", None),
        ("degrees-of-freedom", "Dynamic degrees of freedom", "Dynamische Freiheitsgrade", "pipe_dynamic_model_degrees_of_freedom", None),
        ("foundation", "Foundation and ground flexibility", "Nachgiebigkeit von Gründung und Baugrund", "pipe_dynamic_model_foundation", Some("pipe_dynamic_model_foundation_reason")),
        ("fluid", "Mass of fluid in the pipe", "Masse des Fluids in der Rohrleitung", "pipe_dynamic_model_fluid", Some("pipe_dynamic_model_fluid_reason")),
        ("supports", "Dynamic properties of the supporting structures", "Dynamische Eigenschaften der Tragkonstruktionen", "pipe_dynamic_model_supports", Some("pipe_dynamic_model_supports_reason")),
        ("connections", "Pipe-to-support connection type", "Verbindungsart zwischen Rohrleitung und Tragkonstruktion", "pipe_dynamic_model_connections", Some("pipe_dynamic_model_connections_reason")),
        ("joints", "Joints in the pipe and between supports", "Rohrverbindungen und Verbindungen zwischen den Auflagern", "pipe_dynamic_model_joints", Some("pipe_dynamic_model_joints_reason")),
    ];
    Ok(factors.into_iter().map(|(key, en, de, finding_key, reason_key)| {
        let factor = pipe_dynamic_model_review::factor(read(finding_key), reason_key.map(read));
        let (status, evidence_en, evidence_de) = match factor {
            Assessment::Included => (CheckStatus::Pass, "Represented in the reviewed model.", "Im überprüften Modell berücksichtigt."),
            Assessment::Omitted => (CheckStatus::Fail, "The reviewed model omits this required aspect.", "Dieser erforderliche Aspekt fehlt im überprüften Modell."),
            Assessment::Unreviewed => (CheckStatus::UnverifiedBasis, "Confirm how the model represents this aspect.", "Bestätigen, wie das Modell diesen Aspekt berücksichtigt."),
            Assessment::MissingRationale => (CheckStatus::UnverifiedBasis, "Document why the aspect is inapplicable before excluding it.", "Vor dem Ausschluss begründen, warum dieser Aspekt nicht anwendbar ist."),
            Assessment::Inapplicable(_) => (CheckStatus::NotApplicable, "The reviewed assessment documents why this aspect is inapplicable.", "Der überprüfte Nachweis begründet, warum dieser Aspekt nicht anwendbar ist."),
        };
        let details = match factor {
            Assessment::Inapplicable(reason) => format!(" ({reference}, {reason})"),
            _ => format!(" ({reference})"),
        };
        Row::evidence(key, en, de, status, LocalizedCopy::new(
            format!("{evidence_en}{details}"), format!("{evidence_de}{details}"),
        ))
    }).collect())
}

/// 🏭️ Reports the global operating requirement and its separate local acceptance criteria.
pub fn pipe_minimum_operating_level(q: &Inputs<'_>) -> Outcome {
    let read = |key| q.t(key).unwrap_or("").trim();
    let scope = read("pipe_operating_level_scope");
    let reference = read("pipe_operating_level_reference");
    let basis = |status, steps| Row::evidence("basis", "Minimum operating assessment basis", "Nachweisgrundlage für das Mindestbetriebsniveau", status, steps);
    if scope == "outside" {
        return Ok(vec![basis(CheckStatus::NotApplicable, LocalizedCopy::new(
            "The pipeline is outside the above-ground scope.", "Die Rohrleitung liegt außerhalb des Anwendungsbereichs für oberirdische Rohrleitungen."))]);
    }
    if scope != "above-ground" || reference.is_empty() || read("pipe_operating_level_basis") != "confirmed" {
        return Ok(vec![basis(CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the pipeline, the minimum operating seismic action and the operating criteria applied in the assessment.",
            "Rohrleitung, seismische Einwirkung beim Mindestbetriebsniveau und im Nachweis verwendete Betriebskriterien bezeichnen."))]);
    }
    let echo = |en, de| LocalizedCopy::new(format!("{en} ({reference})."), format!("{de} ({reference})."));
    let deformation = q.n("pipe_operating_level_deformation").ok().zip(q.n("pipe_operating_level_yield").ok())
        .and_then(|(demand, yielding)| pipe_minimum_operating_level::deformation_limit(demand, yielding));
    let deformation_row = match deformation {
        Some((demand, limit)) => Row {
            key: "deformation", en: "Global deformation against 1.5 times yield", de: "Gesamtverformung gegenüber der 1,5-fachen Fließverformung",
            values: Some((QuantityKind::Length, demand, limit)), status: Some(if demand <= limit { CheckStatus::Pass } else { CheckStatus::Fail }),
            steps: echo("The global deformation criterion is conditional on buckling and equipment operating range", "Das Kriterium für die Gesamtverformung setzt ausreichende Stabilität und die Einhaltung der Betriebsbereiche voraus"),
        },
        None => Row::evidence("deformation", "Global deformation against 1.5 times yield", "Gesamtverformung gegenüber der 1,5-fachen Fließverformung",
            CheckStatus::UnverifiedBasis, echo("Provide corresponding global demand and positive yield deformation", "Zugehörige Gesamtbeanspruchung und positive Fließverformung angeben")),
    };
    let (b_status, b_en, b_de) = match read("pipe_operating_level_buckling") {
        "no-risk" => (CheckStatus::Pass, "The referenced assessment identifies no buckling risk", "Der angegebene Nachweis weist keine Gefahr eines Stabilitätsversagens aus"),
        "risk" => (CheckStatus::Fail, "The referenced assessment identifies buckling risk", "Der angegebene Nachweis weist eine Gefahr des Stabilitätsversagens aus"),
        _ => (CheckStatus::UnverifiedBasis, "Document the buckling assessment", "Stabilitätsnachweis dokumentieren"),
    };
    let (e_status, e_en, e_de) = match read("pipe_operating_level_equipment") {
        "within" => (CheckStatus::Pass, "The loads are within the equipment operating range", "Die Beanspruchungen liegen im Betriebsbereich der Betriebsmittel"),
        "outside-range" => (CheckStatus::Fail, "The loads exceed the equipment operating range", "Die Beanspruchungen überschreiten den Betriebsbereich der Betriebsmittel"),
        "no-equipment" => (CheckStatus::NotApplicable, "There is no active equipment in the documented scope", "Im dokumentierten Umfang sind keine aktiven Betriebsmittel vorhanden"),
        _ => (CheckStatus::UnverifiedBasis, "Document equipment loads and their operating ranges", "Beanspruchungen und Betriebsbereiche der Betriebsmittel dokumentieren"),
    };
    let (s_status, s_en, s_de) = match read("pipe_operating_level_supply") {
        "retained" => (CheckStatus::Pass, "The pipeline system maintains supply despite the assessed local damage", "Das Rohrleitungssystem hält die Versorgung trotz der bewerteten örtlichen Schäden aufrecht"),
        "lost" => (CheckStatus::Fail, "The pipeline system loses its supplying capability", "Das Rohrleitungssystem verliert seine Versorgungsfähigkeit"),
        _ => (CheckStatus::UnverifiedBasis, "Document supply at system level after the assessed seismic event", "Versorgung durch das Gesamtsystem nach dem bewerteten Erdbeben dokumentieren"),
    };
    Ok(vec![deformation_row,
        Row::evidence("buckling", "Buckling risk", "Gefahr eines Stabilitätsversagens", b_status, echo(b_en, b_de)),
        Row::evidence("equipment", "Operating range of active equipment", "Betriebsbereich aktiver Betriebsmittel", e_status, echo(e_en, e_de)),
        Row::evidence("supply", "Post-seismic system supply", "Versorgung durch das Gesamtsystem nach dem Erdbeben", s_status, echo(s_en, s_de)),
    ])
}

/// 📏️ Checks strain and individually selected equipment effects against their matching project limits.
pub fn pipe_support_layout_limits(q: &Inputs<'_>) -> Outcome {
    let read = |key| q.t(key).unwrap_or("").trim();
    let scope = read("pipe_layout_scope");
    let reference = read("pipe_layout_reference");
    let basis = |status, steps| Row::evidence("basis", "Support arrangement basis", "Grundlage der Auflageranordnung", status, steps);
    if scope == "outside" {
        return Ok(vec![basis(CheckStatus::NotApplicable, LocalizedCopy::new(
            "The pipeline is outside the above-ground scope.", "Die Rohrleitung liegt außerhalb des Anwendungsbereichs für oberirdische Rohrleitungen."))]);
    }
    if scope != "above-ground" || reference.is_empty() {
        return Ok(vec![basis(CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the above-ground pipeline, support arrangement, affected components and governing seismic analysis.",
            "Oberirdische Rohrleitung, Auflageranordnung, betroffene Bauteile und maßgebende Erdbebenberechnung bezeichnen."))]);
    }
    let pair = |demand, limit| q.n(demand).ok().zip(q.n(limit).ok());
    let row = |key, en, de, kind, authority, limit_reference, values| match pipe_support_layout_limits::verified_pair(authority, limit_reference, values) {
        Some((demand, limit)) => Row {
            key, en, de, values: Some((kind, demand, limit)),
            status: Some(if demand <= limit { CheckStatus::Pass } else { CheckStatus::Fail }),
            steps: LocalizedCopy::new(
                format!("Demand and allowable value for the same component ({reference}, {limit_reference})."),
                format!("Beanspruchung und zulässiger Wert für dieselbe Komponente ({reference}, {limit_reference})."),
            ),
        },
        None => Row::evidence(key, en, de, CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Provide the matched demand and allowable value with the facility-owner or manufacturer reference.",
            "Zugehörige Beanspruchung und zulässigen Wert mit Nachweisquelle des Anlagenbetreibers oder des Herstellers angeben.")),
    };
    let strain = row("strain", "Piping strain against allowable strain", "Rohrleitungsdehnung gegenüber zulässiger Dehnung", QuantityKind::Dimensionless,
        read("pipe_layout_strain_authority"), read("pipe_layout_strain_reference"),
        pair("pipe_layout_strain_demand", "pipe_layout_strain_limit"));
    let equipment_scope = read("pipe_layout_equipment_scope");
    let equipment_authority = read("pipe_layout_equipment_authority");
    let equipment_reference = read("pipe_layout_equipment_reference");
    let equipment = |key, en, de, kind, demand, limit| match equipment_scope {
        "none" => Row::evidence(key, en, de, CheckStatus::NotApplicable, LocalizedCopy::new(
            "The documented support arrangement has no attached equipment in the assessed scope.",
            "An die dokumentierte Auflageranordnung sind im bewerteten Umfang keine Betriebsmittel angeschlossen.")),
        "both" => row(key, en, de, kind, equipment_authority, equipment_reference, pair(demand, limit)),
        selected @ ("force" | "moment") if selected == key => row(key, en, de, kind, equipment_authority, equipment_reference, pair(demand, limit)),
        "force" | "moment" => Row::evidence(key, en, de, CheckStatus::NotApplicable, LocalizedCopy::new(
            "This component is outside the declared load assessment for this case.",
            "Diese Komponente liegt außerhalb des für diesen Fall festgelegten Belastungsnachweises.")),
        _ => Row::evidence(key, en, de, CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the attached equipment and load components being assessed.",
            "Angeschlossene Betriebsmittel und zu bewertende Belastungskomponenten angeben.")),
    };
    Ok(vec![strain,
        equipment("force", "Equipment force against allowable force", "Kraft am Betriebsmittel gegenüber zulässiger Kraft", QuantityKind::Force, "pipe_layout_force_demand", "pipe_layout_force_limit"),
        equipment("moment", "Equipment moment against allowable moment", "Moment am Betriebsmittel gegenüber zulässigem Moment", QuantityKind::Moment, "pipe_layout_moment_demand", "pipe_layout_moment_limit"),
    ])
}

/// 🗺️ Reports the single-line or redundant-network basis for further seismic assessments.
pub fn pipe_system_classification(q: &Inputs<'_>) -> Outcome {
    use pipe_system_classification::Assessment;

    let read = |key| q.t(key).unwrap_or("").trim();
    let reference = read("pipe_system_class_reference");
    let redundancy_reference = read("pipe_system_class_redundancy_reference");
    let assessment = pipe_system_classification::classify(read("pipe_system_class_scope"), reference,
        read("pipe_system_class_influence"), read("pipe_system_class_consequences"),
        read("pipe_system_class_redundancy"), redundancy_reference);
    let (key, status, steps) = match assessment {
        Assessment::OutsideScope => ("outside", CheckStatus::NotApplicable, LocalizedCopy::new(
            "The pipeline is outside the above-ground scope.", "Die Rohrleitung liegt außerhalb des Anwendungsbereichs für oberirdische Rohrleitungen.")),
        Assessment::Unconfirmed => ("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the system boundary and document both the seismic dependency on other lines and the functional consequences of failure.",
            "Systemgrenze bezeichnen und sowohl die seismische Abhängigkeit von anderen Leitungen als auch die funktionalen Folgen eines Ausfalls dokumentieren.")),
        Assessment::ConflictingEvidence => ("conflicting", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            format!("The recorded single-line conditions and redundant-network evidence describe conflicting classifications for the same boundary. Reconcile the references ({reference}, {redundancy_reference})."),
            format!("Die dokumentierten Voraussetzungen für eine Einzelleitung und der Redundanznachweis ergeben widersprüchliche Einordnungen für dieselbe Systemgrenze. Nachweise abgleichen ({reference}, {redundancy_reference})."))),
        Assessment::SingleLine => ("single", CheckStatus::Info, LocalizedCopy::new(
            format!("Single line. Its response is independent of other lines, and failure affects only the functions demanded from this line ({reference})."),
            format!("Einzelleitung. Ihr Verhalten ist unabhängig von anderen Leitungen, und ihr Ausfall betrifft nur die Funktionen dieser Leitung ({reference})."))),
        Assessment::RedundantNetwork => ("network", CheckStatus::Info, LocalizedCopy::new(
            format!("Redundant network. The alternate supply and the assessed failure are documented for the identified system ({reference}, {redundancy_reference})."),
            format!("Redundantes Netz. Alternative Versorgung und bewerteter Ausfall sind für das bezeichnete System dokumentiert ({reference}, {redundancy_reference})."))),
        Assessment::NetworkReview => ("network-review", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            format!("The documented dependencies or affected functions require network assessment. Establish the available alternative supply for the assessed failure ({reference})."),
            format!("Die dokumentierten Abhängigkeiten oder betroffenen Funktionen erfordern eine Netzbewertung. Alternative Versorgung für den bewerteten Ausfall nachweisen ({reference})."))),
    };
    Ok(vec![Row::evidence(key, "Seismic system classification", "Einordnung des Systems für den Erdbebenfall", status, steps)])
}

/// 🌎️ Selects the buried-pipe response route and records the model for each assessed ground hazard.
pub fn buried_pipe_site_screening(q: &Inputs<'_>) -> Outcome {
    use buried_pipe_site_screening::Route;

    let read = |key| q.t(key).unwrap_or("").trim();
    let scope = read("buried_site_screening_scope");
    let reference = read("buried_site_screening_reference");
    let route = |key, status, steps| Row::evidence(key, "Buried pipeline response route", "Nachweisweg für die erdverlegte Rohrleitung", status, steps);
    if scope == "outside" {
        return Ok(vec![route("outside", CheckStatus::NotApplicable, LocalizedCopy::new(
            "The pipeline is outside the buried scope.", "Die Rohrleitung liegt außerhalb des Anwendungsbereichs für erdverlegte Rohrleitungen."))]);
    }
    if scope != "buried" || reference.is_empty() {
        return Ok(vec![route("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Identify the buried segment and its site investigation.", "Erdverlegten Leitungsabschnitt und zugehörige Standortuntersuchung bezeichnen."))]);
    }
    let hazards = [
        ("fault", "Concentrated displacement at a fault", "Konzentrierte Verschiebung an einer Verwerfung", "buried_site_screening_fault", "buried_site_screening_fault_model"),
        ("liquefaction", "Liquefaction-induced displacement", "Verschiebung infolge Bodenverflüssigung", "buried_site_screening_liquefaction", "buried_site_screening_liquefaction_model"),
        ("landslide", "Earthquake-induced landslide", "Erdbebenbedingte Hangrutschung", "buried_site_screening_landslide", "buried_site_screening_landslide_model"),
        ("lateral", "Lateral spreading", "Seitliches Fließen des Bodens", "buried_site_screening_lateral", "buried_site_screening_lateral_model"),
        ("other", "Other concentrated or permanent soil deformation", "Weitere konzentrierte oder bleibende Bodenverformung", "buried_site_screening_other", "buried_site_screening_other_model"),
    ];
    let (key, status, en, de) = match buried_pipe_site_screening::select(read("buried_site_screening_ground"), hazards.map(|(_, _, _, field, _)| read(field))) {
        Route::WavePassage => ("wave", CheckStatus::Info, "The documented conditions permit a wave-passage-only assessment. Assess the demand and resistance for that route.", "Die dokumentierten Bedingungen erlauben einen Nachweis nur für den Wellendurchgang. Beanspruchungen und Widerstände für diesen Nachweisweg ermitteln."),
        Route::SiteAssessment => ("site", CheckStatus::Info, "The documented conditions require a site-specific seismic assessment. Assess credible ground movements and verify the affected segment.", "Die dokumentierten Bedingungen erfordern eine standortspezifische Erdbebenbewertung. Mögliche Bodenbewegungen untersuchen und den betroffenen Abschnitt nachweisen."),
        Route::Unconfirmed => ("unconfirmed", CheckStatus::UnverifiedBasis, "Confirm soil stability, homogeneity and the applicable ground movements before choosing a response route.", "Vor Wahl des Nachweiswegs Stabilität und Homogenität des Baugrunds sowie die einschlägigen Bodenbewegungen bestätigen."),
    };
    let mut rows = vec![route(key, status, LocalizedCopy::new(format!("{en} ({reference})"), format!("{de} ({reference})")))];
    rows.extend(hazards.map(|(key, en, de, finding_field, model_field)| {
        let model = read(model_field);
        let (status, evidence_en, evidence_de) = match read(finding_field) {
            "excluded" => (CheckStatus::NotApplicable, "Excluded by the site investigation.", "Durch die Standortuntersuchung ausgeschlossen."),
            "possible" if !model.is_empty() => (CheckStatus::Info, "A site model is identified. Verify the segment against its deformation demands.", "Ein Standortmodell ist bezeichnet. Den Abschnitt gegen die daraus ermittelten Verformungsanforderungen nachweisen."),
            "possible" => (CheckStatus::UnverifiedBasis, "Identify a site model for the possible movement.", "Standortmodell für die mögliche Bewegung angeben."),
            _ => (CheckStatus::UnverifiedBasis, "Establish whether the movement is possible at the segment.", "Ermitteln, ob die Bewegung am Leitungsabschnitt möglich ist."),
        };
        let details = if status == CheckStatus::Info { format!("{reference}, {model}") } else { reference.into() };
        Row::evidence(key, en, de, status, LocalizedCopy::new(
            format!("{evidence_en} ({details})"), format!("{evidence_de} ({details})"),
        ))
    }));
    Ok(rows)
}

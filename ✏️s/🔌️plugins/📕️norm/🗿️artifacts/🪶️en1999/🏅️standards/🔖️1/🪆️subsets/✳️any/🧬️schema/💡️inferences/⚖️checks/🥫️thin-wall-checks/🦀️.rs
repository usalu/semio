//! 🥫️ EN 1999 thin-wall checks: cold-formed sheeting (EN 1999-1-4) and shells (EN 1999-1-5).

use super::*;
use super::part_1_4_1_5 as thin;
use super::part_en1990::GoverningEffects;

/// 🗣️ The English phrases of the sheet and shell texts with their German ones, see [`in_both`].
const THIN_WALL_WORDS: [(&str, &str); 6] = [("limits", "Grenzen"), ("per rib p", "je Rippe p"), ("two webs of", "zwei Stege mit"), (" per b =", " je b ="), ("against", "gegen"), ("fabrication class", "Ausführungsklasse")];

//#region 🔖️ComplianceHelpers
fn sheet_checks(sheet: &ColdFormedSheet, material: &AluminiumMaterial, rib: Option<thin::Rib>, annex: AnnexChoice, params: &na_de::AnnexParams, alloy: &part_1_1::AlloyProps, g: &GoverningEffects) -> Vec<CheckResult> {
    let (fo, g1) = (alloy.f_o_pa, params.gamma_m1);
    let (b, t) = (sheet.width, sheet.thickness);
    let (eps, eps_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1_1::epsilon(fo));
    let class_a = alloy.buckling_class_a;
    let widest = rib.map_or(b, |r| r.top.max(r.bottom).max(r.web_length()));
    let beta_eps = widest / t.max(1e-12) / eps;
    let ((limits, rho), plate_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (part_1_1::class_limits(class_a, false, sheet.welded), part_1_1::rho_c(beta_eps, class_a, false, sheet.welded)));
    let rho_haz = if sheet.welded { alloy.rho_o_haz } else { 1.0 };
    let w_el = b * t * t / 6.0;
    let (flex, rib_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| rib.map(|r| thin::rib_sheet_flexure(&r, b, t, fo, class_a, sheet.welded, rho_haz, g1)));
    let strength_rows = [alloy.rows.yielding(), sheet.welded.then(|| alloy.rows.haz_yielding()).unwrap_or_default()].concat();
    let class_rows = [eps_rows, vec![alloy.rows.buckling_class], plate_rows].concat();
    let section_rows = [strength_rows.as_slice(), class_rows.as_slice(), rib_rows.as_slice()].concat();
    let bending_rows = [strength_rows.as_slice(), if rib.is_some() { &class_rows[..] } else { &[] }, rib_rows.as_slice()].concat();
    let inertia_rows = if rib.is_some() { bending_rows.clone() } else { Vec::new() };
    let shear_rows = alloy.rows.yielding();
    let (a_eff, n_rd) = flex.map_or_else(|| { let a = rho * b * t * rho_haz; (a, a * fo / g1) }, |f| (f.a_eff, f.n_rd));
    let m_rd = flex.map_or(rho_haz * w_el * fo / g1, |f| f.m_sag.min(f.m_hog));
    let inertia = flex.map_or(b * t.powi(3) / 12.0, |f| f.inertia);
    let (n, m, v) = (g.n_ed.abs(), g.m_y_ed.hypot(g.m_z_ed), g.v_y_ed.hypot(g.v_z_ed));
    let u_nm = n / n_rd.max(1e-12) + m / m_rd.max(1e-12);
    let label = loc(&format!("Sheet {}", sheet.id), &format!("Blech {}", sheet.id));
    let subject = |path: &str| SubjectRef::new(&sheet.id, format!("coldFormed[id={}].{path}", sheet.id), label.clone());
    let tag_en = format!("(ULS {}, lead {}); {}", g.label(), g.action_id, actions_digest(&sheet.actions).0);
    let tag_de = format!("(GZT {}, führend {}); {}", g.label(), g.action_id, actions_digest(&sheet.actions).1);
    let cl = |s: &str| ClauseId::new("EN 1999-1-4", format!("§{s}"), s);
    let part = "DIN EN 1999-1-4";
    let (w_signed, line_ndps) = super::part_en1990::characteristic_line_load(&sheet.actions);
    let mut out = Vec::new();
    let uncovered: Vec<&str> = sheet.actions.iter().filter(|a| a.kind != semio_s_artifact_norm_en1999_model::ActionKind::Fire && (a.m_y_k != 0.0 || a.m_z_k != 0.0)).map(|a| a.id.as_str()).collect();
    let mut mk = |suffix: &str, sec: &str, title: (&str, &str), computed: Quantity, limit: Quantity, expl: String, u: f64, extra: Vec<Remedy>, reads: &[(&str, f64)]| {
        let (loads, note): (&[&'static str], (&str, &str)) = if sec == "7.2" { (line_ndps.as_slice(), ASSUMED_LIMIT) } else { (g.ndps.as_slice(), ("", "")) };
        let rows: &[&'static str] = match suffix {
            "en1999.1-4.axial" | "en1999.1-4.nm" => &section_rows,
            "en1999.1-4.bend" => &bending_rows,
            "en1999.1-4.defl" => &inertia_rows,
            _ => &shear_rows,
        };
        let factors = [loads, rows].concat();
        let mut rem = extra;
        rem.extend(leaf_remedies("coldFormed", &sheet.id, &sheet.actions, u, &label, "Reduce the sheet load", "Blechlast senken", reads));
        let missing = if sec == "7.2" { uncovered.join(", ") } else { String::new() };
        let (gap_en, gap_de) = if missing.is_empty() { (String::new(), String::new()) } else {
            (format!(". Only the line loads are covered: the deflection from the entered moments of {missing} is not calculated."), format!(". Nur die Streckenlasten sind erfasst: die Durchbiegung aus den eingegebenen Momenten von {missing} wird nicht berechnet."))
        };
        let (expl, expl_de) = in_both(expl, &THIN_WALL_WORDS);
        let span = if g.n_ed < 0.0 && matches!(suffix, "en1999.1-4.axial" | "en1999.1-4.nm") { ("; only the cross-section is checked, the buckling of the compressed sheet over its span is not", "; nur der Querschnitt ist nachgewiesen, das Knicken des gedrückten Blechs über seine Stützweite nicht") } else { ("", "") };
        let check = utilization_builder(format!("{suffix}.{}", sheet.id), part, cl(sec), subject("thickness"), loc(title.0, title.1), computed, limit, annex, &factors,
            loc(&format!("{expl}{} {tag_en}{gap_en}{}", note.0, span.0), &format!("{expl_de}{} {tag_de}{gap_de}{}", note.1, span.1)), rem);
        out.push(if sec == "7.2" { assumed_limit(check) } else { partly_covered(check, u, span.0.is_empty()) }.build());
    };
    let thicker = |wanted: f64| part_1_1::thickness_with_strength(&material.designation, material.product_form, sheet.welded, t, wanted);
    let thick = |u: f64| -> Vec<Remedy> {
        if u <= 1.0 { return Vec::new(); }
        thicker(t * u * 1.05).map(|needed| Remedy::at_least(subject("thickness"), q_length(t), q_length(needed), loc("Increase the sheet thickness.", "Blechdicke erhöhen."))).into_iter().collect()
    };
    mk("en1999.1-4.axial", "5.5", if rib.is_some() { ("Axial resistance N_Rd of the profiled sheet (effective thickness, HAZ)", "Normalkraftwiderstand N_Rd des Profilblechs (wirksame Dicke, WEZ)") } else { ("Axial resistance N_Rd (effective width, HAZ)", "Normalkraftwiderstand N_Rd (wirksame Breite, WEZ)") }, q_force(n), q_force(n_rd),
        format!("β/ε = {beta_eps:.2} (limits {:.1}/{:.1}/{:.1}), ρ_c = {rho:.4}, ρ_o,haz = {rho_haz:.2}, A_eff = {:.1} mm², N_Rd = {:.1} kN", limits[0], limits[1], limits[2], a_eff * 1e6, n_rd / 1e3), n / n_rd.max(1e-12), thick(n / n_rd.max(1e-12)), &[("nK", g.n_ed)]);
    let bend_text = flex.map_or_else(|| format!("W_el = {:.1} mm³, ρ_o,haz = {rho_haz:.2}, M_Rd = {:.3} kNm", w_el * 1e9, m_rd / 1e3), |f| format!("per rib p = {:.0} mm: W_eff,sag = {:.0} mm³, W_eff,hog = {:.0} mm³; M_Rd,sag = {:.3} kNm, M_Rd,hog = {:.3} kNm per b = {:.0} mm, ρ_o,haz = {rho_haz:.2}", rib.map_or(0.0, |r| r.pitch) * 1e3, f.w_sag * 1e9, f.w_hog * 1e9, f.m_sag / 1e3, f.m_hog / 1e3, b * 1e3));
    mk("en1999.1-4.bend", "6.1", if rib.is_some() { ("Bending resistance M_Rd of the effective rib (sagging and hogging)", "Biegewiderstand M_Rd der wirksamen Rippe (Feld und Stütze)") } else { ("Bending resistance M_Rd (W_el = b·t²/6)", "Biegewiderstand M_Rd (W_el = b·t²/6)") }, q_moment(m), q_moment(m_rd),
        bend_text, m / m_rd.max(1e-12), thick(m / m_rd.max(1e-12)), &[("mYK", g.m_y_ed), ("mZK", g.m_z_ed)]);
    let (v_rd, shear_text) = rib.map_or_else(|| { let v_rd = b * t * fo / (3.0f64.sqrt() * g1); (v_rd, format!("A_v = {:.1} mm², V_Rd = {:.1} kN", b * t * 1e6, v_rd / 1e3)) }, |r| {
        let v_rd = thin::rib_sheet_shear(&r, b, t, fo, thin::sheet_web_shear_constants(), g1);
        (v_rd, format!("two webs of s_w = {:.1} mm (φ = {:.1}°), h = {:.1} mm: V_Rd = 2·h·t·ρ_v·f_o/(√3·γ_M1) = {:.1} kN per b = {:.0} mm", r.web_length() * 1e3, r.web_angle().to_degrees(), r.height * 1e3, v_rd / 1e3, b * 1e3))
    });
    mk("en1999.1-4.shear", "6.1.5", if rib.is_some() { ("Web shear resistance V_Rd of the profiled sheet", "Stegquerkraftwiderstand V_Rd des Profilblechs") } else { ("Shear resistance V_Rd (A_v = b·t)", "Querkraftwiderstand V_Rd (A_v = b·t)") }, q_force(v), q_force(v_rd),
        shear_text, v / v_rd.max(1e-12), thick(v / v_rd.max(1e-12)), &[("vYK", g.v_y_ed), ("vZK", g.v_z_ed)]);
    mk("en1999.1-4.nm", "6.1.4", ("Combined axial force and bending", "Interaktion Normalkraft und Biegung"), q_dim(u_nm), q_dim(1.0),
        format!("N/N_Rd + M/M_Rd = {u_nm:.3}"), u_nm, thick(u_nm), &[("nK", g.n_ed), ("mYK", g.m_y_ed), ("mZK", g.m_z_ed)]);
    let w_k = w_signed.abs();
    let delta = 5.0 * w_k * sheet.span.powi(4) / (384.0 * na_de::E_PA * inertia.max(1e-30));
    let delta_lim = sheet.span / params.deflection_ratio.max(1.0);
    let u_defl = delta / delta_lim.max(1e-12);
    let defl_remedies = if u_defl > 1.0 { thicker(t * u_defl.cbrt() * 1.05).map(|needed| Remedy::at_least(subject("thickness"), q_length(t), q_length(needed), loc("Increase the sheet thickness for the deflection limit.", "Blechdicke für die Durchbiegungsgrenze erhöhen."))).into_iter().chain([Remedy::at_most(subject("span"), q_length(sheet.span), q_length(sheet.span / u_defl.powf(0.25) * 0.99), loc("Shorten the span for the deflection limit.", "Spannweite für die Durchbiegungsgrenze verkürzen."))]).collect::<Vec<_>>() } else { Vec::new() };
    mk("en1999.1-4.defl", "7.2", (if rib.is_some() { "SLS deflection δ = 5·w·L⁴/(384·E·I_eff) of the effective rib" } else { "SLS deflection δ = 5·w·L⁴/(384·E·I) of the flat strip" }, if rib.is_some() { "GZG Durchbiegung δ = 5·w·L⁴/(384·E·I_eff) der wirksamen Rippe" } else { "GZG Durchbiegung δ = 5·w·L⁴/(384·E·I) des ebenen Streifens" }), q_length(delta), q_length(delta_lim),
        format!("w_k = {:.2} kN/m, I = {:.1} mm⁴, δ = {:.2} mm against L/{:.0} = {:.2} mm", w_k / 1e3, inertia * 1e12, delta * 1e3, params.deflection_ratio, delta_lim * 1e3), u_defl, defl_remedies, &[("gKLine", w_signed), ("qKLine", w_signed)]);
    let local = CheckResult::assess(format!("en1999.1-4.local.{}", sheet.id), part, cl("5.5"), subject("width"), loc("Local buckling of the flat element", "Lokales Beulen des ebenen Elements"))
        .utilization(q_dim(beta_eps), q_dim(limits[2]))
        .annex(annex)
        .explanation(loc(&format!("β/ε = {beta_eps:.2} against the class 3 limit {:.1}; ρ_c = {rho:.4} {tag_en}", limits[2]), &format!("β/ε = {} gegenüber der Klasse-3-Grenze {}; ρ_c = {} {tag_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{beta_eps:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limits[2])), semio_s_plugin_norm_compliance::german_number(format_args!("{rho:.4}")))));
    out.push(descriptive(local).ndps(&[na_de::AnnexParams::GAMMA_M1]).ndps(&alloy.rows.yielding()).ndps(&class_rows).ndp_reads().build());
    out
}

pub fn check_cold_formed(sheet: &ColdFormedSheet, material: &AluminiumMaterial, profile: Option<&semio_s_artifact_norm_en1999_model::SheetProfile>, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> Vec<CheckResult> {
    let params = na_de::AnnexParams::for_choice(annex);
    let Some(alloy) = part_1_1::resolve_alloy_for_thickness(&material.designation, material.product_form, sheet.thickness) else {
        return vec![alloy_unknown(format!("en1999.3.2.alloy.{}", sheet.id), &sheet.id, material, annex)];
    };
    let rib = profile.map(|p| thin::Rib { pitch: p.pitch, top: p.top_flange, bottom: p.bottom_flange, height: p.web_height }).filter(thin::Rib::is_valid);
    let proxy = part_en1990::sheet_proxy(sheet);
    let sets: Vec<Vec<CheckResult>> = part_en1990::uls_combinations(&proxy, &params, reliability_class).iter().map(|g| sheet_checks(sheet, material, rib, annex, &params, &alloy, g)).collect();
    worst_by_id(sets)
}

fn shell_checks(shell: &AluminiumShell, material: &AluminiumMaterial, rings: &[f64], annex: AnnexChoice, params: &na_de::AnnexParams, alloy: &part_1_1::AlloyProps, g: &GoverningEffects) -> Vec<CheckResult> {
    let g1 = params.gamma_m1;
    let fo = if shell.welded { alloy.f_o_pa * alloy.rho_o_haz } else { alloy.f_o_pa };
    let strength_rows = [alloy.rows.yielding(), shell.welded.then(|| alloy.rows.haz_yielding()).unwrap_or_default()].concat();
    let bays = thin::ring_bays(shell.length, rings);
    let (r, t, l) = (shell.radius, shell.thickness, bays.iter().copied().fold(0.0, f64::max));
    let (sx, st, tau) = (g.n_ed.abs(), g.m_y_ed.hypot(g.m_z_ed), g.v_y_ed.hypot(g.v_z_ed));
    let ((short, long), regime_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(thin::regime_limits);
    let ((q, alpha_x, s_x_cr, lam_x, chi_x), axial_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        let q = thin::shell_quality_q(shell.fabrication_class);
        let (alpha_x, s_x_cr) = (thin::alpha_x(r, t, q), thin::sigma_x_rcr(r, t, l));
        let lam_x = (fo / s_x_cr).sqrt();
        (q, alpha_x, s_x_cr, lam_x, thin::shell_chi_axial(lam_x, alpha_x))
    });
    let ((s_t_cr, lam_t, chi_t), hoop_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        let s_t_cr = thin::sigma_theta_rcr(r, t, l);
        let lam_t = (fo / s_t_cr).sqrt();
        (s_t_cr, lam_t, thin::shell_chi_hoop_shear(lam_t))
    });
    let ((tau_cr, lam_tau, chi_tau), shear_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        let tau_cr = thin::tau_rcr(r, t, l);
        let lam_tau = (fo / (3.0f64.sqrt() * tau_cr)).sqrt();
        (tau_cr, lam_tau, thin::shell_chi_hoop_shear(lam_tau))
    });
    let r_x = chi_x * fo / g1;
    let r_t = chi_t * fo / g1;
    let r_tau = chi_tau * fo / (3.0f64.sqrt() * g1);
    let (u_int, interaction_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| thin::shell_interaction(sx, st, tau, r_x, r_t, r_tau, chi_x, chi_t, chi_tau));
    let label = loc(&format!("Shell {}", shell.id), &format!("Schale {}", shell.id));
    let uncovered: Vec<&str> = shell.actions.iter().filter(|a| a.g_k_line != 0.0 || a.q_k_line != 0.0).map(|a| a.id.as_str()).collect();
    let (note_en, note_de) = if uncovered.is_empty() { (String::new(), String::new()) } else {
        let names = uncovered.join(", ");
        (format!(" The line loads of {names} are not covered: enter their membrane stresses."), format!(" Die Streckenlasten von {names} sind nicht erfasst: ihre Membranspannungen eingeben."))
    };
    let tag_en = format!("(ULS {}, lead {}); {}{note_en}", g.label(), g.action_id, actions_digest(&shell.actions).0);
    let tag_de = format!("(GZT {}, führend {}); {}{note_de}", g.label(), g.action_id, actions_digest(&shell.actions).1);
    let cl = ClauseId::new("EN 1999-1-5", "§5.3", "5.3");
    let omega = thin::omega(l, r, t);
    let (regime_en, regime_de, medium) = if omega < short {
        (format!("short cylinder (ω < {short}: the end-restraint branch of C_x applies)"), format!("kurzer Zylinder (ω < {}: Zweig der Endeinspannung von C_x)", short.to_string().replace('.', ",")), false)
    } else if omega > long * r / t {
        (format!("long cylinder (ω > {long}·r/t: C_x is reduced towards 0.6)"), format!("langer Zylinder (ω > {}·r/t: C_x sinkt auf 0,6)", long.to_string().replace('.', ",")), false)
    } else {
        ("medium-length cylinder (C_x = 1)".to_owned(), "Zylinder mittlerer Länge (C_x = 1)".to_owned(), true)
    };
    let mut out = Vec::new();
    let mut mk = |suffix: &str, title: (&str, &str), computed: Quantity, limit: Quantity, expl: String, u: f64, reads: &[(&str, f64)]| {
        let modelled = medium || suffix == "en1999.1-5.buckle";
        let (model_en, model_de) = if modelled { ("", "") } else { ("; σ_θ,Rcr and τ_Rcr are those of a medium-length cylinder, which this one is not", "; σ_θ,Rcr und τ_Rcr gelten für einen Zylinder mittlerer Länge, was dieser nicht ist") };
        let own = match suffix {
            "en1999.1-5.buckle" => axial_rows.clone(),
            "en1999.1-5.ring" => hoop_rows.clone(),
            "en1999.1-5.shear" => shear_rows.clone(),
            _ => [axial_rows.as_slice(), hoop_rows.as_slice(), shear_rows.as_slice(), interaction_rows.as_slice()].concat(),
        };
        let factors = [g.ndps.as_slice(), &strength_rows, regime_rows.as_slice(), own.as_slice()].concat();
        let mut rem = Vec::new();
        if let Some(needed) = (u > 1.0).then(|| t * (u * 1.05).powf(0.8).max(1.01)).and_then(|wanted| part_1_1::thickness_with_strength(&material.designation, material.product_form, shell.welded, t, wanted)) {
            rem.push(Remedy::at_least(SubjectRef::new(&shell.id, format!("shells[id={}].thickness", shell.id), label.clone()), q_length(t), q_length(needed), loc("Increase the shell thickness.", "Schalendicke erhöhen.")));
        }
        rem.extend(leaf_remedies("shells", &shell.id, &super::part_en1990::shell_proxy(shell).actions, u, &label, "Reduce the shell stress", "Schalenspannung senken", reads));
        let (expl, expl_de) = in_both(expl, &THIN_WALL_WORDS);
        let check = utilization_builder(format!("{suffix}.{}", shell.id), "DIN EN 1999-1-5", cl.clone(), SubjectRef::new(&shell.id, format!("shells[id={}].thickness", shell.id), label.clone()), loc(title.0, title.1), computed, limit, annex, &factors,
            loc(&format!("{expl}{model_en} {tag_en}"), &format!("{expl_de}{model_de} {tag_de}")), rem);
        out.push(partly_covered(check, u, uncovered.is_empty() && modelled).build());
    };
    mk("en1999.1-5.buckle", ("Axial shell buckling σ_x,Rd", "Axiales Schalenbeulen σ_x,Rd"), q_stress(sx), q_stress(r_x),
        format!("σ_x,Rcr = {:.1} MPa, λ̄_x = {lam_x:.3}, α_x = {alpha_x:.3} (fabrication class {:?}, Q = {q:.0}), f_o = {:.0} MPa, χ_x = {chi_x:.3}, σ_x,Rd = {:.1} MPa", s_x_cr / 1e6, shell.fabrication_class, fo / 1e6, r_x / 1e6), sx / r_x.max(1e-9), &[("nK", g.n_ed)]);
    mk("en1999.1-5.ring", ("Circumferential shell buckling σ_θ,Rd", "Umfangsbeulen der Schale σ_θ,Rd"), q_stress(st), q_stress(r_t),
        format!("σ_θ,Rcr = {:.1} MPa, λ̄_θ = {lam_t:.3}, χ_θ = {chi_t:.3}, σ_θ,Rd = {:.1} MPa", s_t_cr / 1e6, r_t / 1e6), st / r_t.max(1e-9), &[("mYK", g.m_y_ed), ("mZK", g.m_z_ed)]);
    mk("en1999.1-5.shear", ("Shear shell buckling τ_Rd", "Schubbeulen der Schale τ_Rd"), q_stress(tau), q_stress(r_tau),
        format!("τ_Rcr = {:.1} MPa, λ̄_τ = {lam_tau:.3}, χ_τ = {chi_tau:.3}, τ_Rd = {:.1} MPa", tau_cr / 1e6, r_tau / 1e6), tau / r_tau.max(1e-9), &[("vYK", g.v_y_ed), ("vZK", g.v_z_ed)]);
    let (rings_en, rings_de) = if bays.len() > 1 { (format!("The longest of {} bays between {} ring stiffeners ({:.3} m of {:.3} m) governs; the ring section has its own check and its required stiffness is an unverified registry row. Thickness steps are not modelled.", bays.len(), bays.len() - 1, l, shell.length), format!("Maßgebend ist das längste von {} Feldern zwischen {} Ringsteifen ({} m von {} m); der Ringquerschnitt hat einen eigenen Nachweis, die erforderliche Steifigkeit ist eine ungeprüfte Registerzeile. Dickensprünge sind nicht modelliert.", bays.len(), bays.len() - 1, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", l)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", shell.length)))) } else { ("No ring stiffeners or thickness steps are modelled.".to_owned(), "Ringsteifen und Dickensprünge sind nicht modelliert.".to_owned()) };
    let regime = CheckResult::assess(format!("en1999.1-5.regime.{}", shell.id), "DIN EN 1999-1-5", ClauseId::new("EN 1999-1-5", "§5.2", "5.2"), SubjectRef::new(&shell.id, format!("shells[id={}].length", shell.id), label.clone()), loc("Length regime of the shell and its geometry", "Längenbereich der Schale und ihre Geometrie"))
        .informative(q_dim(omega))
        .annex(annex)
        .explanation(loc(&format!("ω = L/√(r·t) = {omega:.2}, r/t = {:.0}: {regime_en}; the HAZ factor ρ_o,haz = {:.2} {} the axial and circumferential resistances ({}). {rings_en} {tag_en}", r / t, alloy.rho_o_haz, if shell.welded { "reduces" } else { "does not apply to" }, if shell.welded { "welded shell" } else { "unwelded shell" }), &format!("ω = L/√(r·t) = {}, r/t = {:.0}: {regime_de}; der WEZ-Faktor ρ_o,haz = {} {} die axialen und Umfangswiderstände ({}). {rings_de} {tag_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{omega:.2}")), r / t, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", alloy.rho_o_haz)), if shell.welded { "mindert" } else { "gilt nicht für" }, if shell.welded { "geschweißte Schale" } else { "ungeschweißte Schale" })));
    let regime_check = regime.ndps(&regime_rows).build();
    mk("en1999.1-5.int", ("Interaction of the membrane stresses", "Interaktion der Membranspannungen"), q_dim(u_int), q_dim(1.0),
        format!("(σ_x/σ_x,Rd)^k_x − k_i·… + (σ_θ/σ_θ,Rd)^k_θ + (τ/τ_Rd)^k_τ = {u_int:.3}"), u_int, &[("nK", g.n_ed), ("mYK", g.m_y_ed), ("mZK", g.m_z_ed), ("vYK", g.v_y_ed), ("vZK", g.v_z_ed)]);
    out.push(regime_check);
    out
}

pub fn check_shell(shell: &AluminiumShell, material: &AluminiumMaterial, rings: &[f64], annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> Vec<CheckResult> {
    let params = na_de::AnnexParams::for_choice(annex);
    let Some(alloy) = part_1_1::resolve_alloy_for_thickness(&material.designation, material.product_form, shell.thickness) else {
        return vec![alloy_unknown(format!("en1999.3.2.alloy.{}", shell.id), &shell.id, material, annex)];
    };
    let proxy = part_en1990::shell_proxy(shell);
    let sets: Vec<Vec<CheckResult>> = part_en1990::uls_combinations(&proxy, &params, reliability_class).iter().map(|g| shell_checks(shell, material, rings, annex, &params, &alloy, g)).collect();
    worst_by_id(sets)
}
//#endregion 🔖️ComplianceHelpers

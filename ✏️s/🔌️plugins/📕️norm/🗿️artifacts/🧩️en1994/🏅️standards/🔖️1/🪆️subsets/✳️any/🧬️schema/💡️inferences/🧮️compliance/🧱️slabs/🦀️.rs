//! 🧱️ Composite slab checks: EN 1994-1-1 §9.3, §9.7, §9.8 (C-33..C-39).

use super::*;

/// 🌊️ Ponding of the wet concrete (EN 1994-1-1, 9.3.2(2)), recalled, not compared with the printed standard: above a deflection of a tenth of the slab depth the concrete is thicker by 0.7 of it.
const PONDING_SHARE: f64 = 10.0;
const PONDING_DEPTH: f64 = 0.7;

/// 🔁️ Halvings of the search for a remedy.
const REMEDY_STEPS: usize = 40;
/// 🧱️ Largest share of the slab thickness a remedy proposes as bars (EN 1992-1-1, 9.2.1.1(3), recalled).
const MOST_BARS: f64 = 0.04;
/// 📏️ Largest multiple of the entered thickness a remedy proposes.
const MOST_THICKNESS: f64 = 4.0;

/// 🧰️ The smallest value between `from` and `to` that holds, with 1 % in hand, or none when `to` does not hold either.
fn smallest_that_holds(from: f64, to: f64, holds: impl Fn(f64) -> bool) -> Option<f64> {
    if to <= from || !holds(to) {
        return None;
    }
    let (mut low, mut high) = (from, to);
    for _ in 0..REMEDY_STEPS {
        let middle = 0.5 * (low + high);
        if holds(middle) { high = middle } else { low = middle }
    }
    Some((high * 1.01).min(to))
}

fn spath(slab: &CompositeSlab, leaf: &str) -> String {
    format!("slabs[id={}].{leaf}", slab.id)
}

fn sref(slab: &CompositeSlab, leaf: &str) -> SubjectRef {
    SubjectRef::new(slab.id.clone(), spath(slab, leaf), lc(format!("Composite slab {}", names::short(&slab.id)), format!("Verbunddecke {}", names::short(&slab.id))))
}

fn slab_load_fix(slab: &CompositeSlab, factor: f64) -> Option<Remedy> {
    load_remedy(&slab.id, &format!("slabs[id={}]", slab.id), lc(format!("Composite slab {}", names::short(&slab.id)), format!("Verbunddecke {}", names::short(&slab.id))), &slab.statics_actions(), factor, "Reduce the imposed load.", "Nutzlast reduzieren.")
}

pub(crate) fn evaluate_slab(report: &mut CheckReport, doc: &En1994Snapshot, slab: &CompositeSlab) {
    let a = doc.annex;
    let p = AnnexParams::for_annex(a);
    let cantilever = slab.support == semio_s_artifact_norm_en1994_model::SupportCondition::Cantilever;
    let (top, cont) = (part_slab::reinforcement_on_top(slab), part_slab::reinforcement_on_top(slab) && !cantilever);
    let design = |vertical_shear: bool| part_en1990::uls_composite(&part_slab::actions_per_metre(slab, vertical_shear), slab.span_m, slab.span_m, slab.support, 1.0, a, doc.reliability_class);
    let ((uls, shear), combination) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (design(false), design(true).v_n));
    let v_ed = uls.v_n;
    let sec = part_slab::section(slab, a);
    let hp = slab.sheeting.height_m;
    let hc = (slab.concrete_thickness_m - hp).max(0.04);

    let wet = (cat::constants::CONCRETE_DENSITY_N_M3 * (hc + hp * part_slab::rib_fill_fraction(slab))).max(part_en1990::placed_weight_pa(slab, "wet_concrete"));
    let entered_sheet = part_en1990::placed_weight_pa(slab, "self_sheeting");
    let entered = entered_sheet > 0.0;
    let g_sheet = if entered { 0.0 } else { cat::constants::STEEL_WEIGHT_N_M3 * sec.ap };
    let (own_en, own_de) = if entered { (String::new(), String::new()) } else { (format!(" The own weight of the sheeting is not entered for the construction stage (category self_sheeting); {:.2} kN/m² are computed from its thickness and 78.5 kN/m³ (unverified) and included.", g_sheet / 1e3), format!(" Das Eigengewicht des Blechs ist für den Bauzustand nicht eingegeben (Kategorie self_sheeting); {} kN/m² sind aus der Dicke und 78,5 kN/m³ (ungeprüft) berechnet und enthalten.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", g_sheet / 1e3)))) };
    let m_sheet = part_1_1::sheeting_construction_mrd_nm_per_m(&slab.sheeting, cat::constants::SHEETING_FYP / cat::constants::gamma_ap());
    let sag = |weight: f64| cat::sheeting_formwork(sec.ap, hp, cat::constants::SHEETING_FYP, weight + g_sheet + entered_sheet, slab.span_m).1;
    let level = sag(wet);
    let ponds = level > slab.concrete_thickness_m / PONDING_SHARE;
    let poured = if ponds { wet + cat::constants::CONCRETE_DENSITY_N_M3 * PONDING_DEPTH * level } else { wet };
    let (pond_en, pond_de) = if ponds {
        (format!(" The sheeting sags {:.1} mm under the level concrete, more than a tenth of the slab depth, so {:.1} mm more concrete counts (9.3.2, recalled).", level * 1e3, PONDING_DEPTH * level * 1e3), format!(" Das Blech hängt unter dem ebenen Beton {} mm durch, mehr als ein Zehntel der Deckendicke, daher zählen {} mm Beton zusätzlich (9.3.2, nicht mit der gedruckten Norm verglichen).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", level * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", PONDING_DEPTH * level * 1e3))))
    } else {
        (String::new(), String::new())
    };
    let defl = sag(poured);
    let m_constr = part_en1990::sheeting_construction_moment_nm_per_m(slab, poured + g_sheet, a, doc.reliability_class);
    let loaded = part_en1990::has_construction_load(slab);
    let assumed = cat::constants::ASSUMED_CONSTRUCTION_LOAD_PA / 1e3;
    let (work_en, work_de) = if loaded { (String::new(), String::new()) } else { (format!(" No construction load is entered; {assumed:.2} kN/m² are an own assumption, source not yet found, and no proof."), format!(" Keine Einwirkung im Bauzustand eingegeben; {} kN/m² sind eine eigene Annahme, Quelle noch nicht gefunden, und kein Nachweis.", semio_s_plugin_norm_compliance::german_number(format_args!("{assumed:.2}")))) };
    let div_sheet = cat::registry_rows::number(cat::registry_rows::SHEETING_DEFLECTION);
    let u_sh = (m_constr / m_sheet.max(1.0)).max(defl / (slab.span_m / div_sheet));
    let mut sh = head(a, format!("en1994.9.3.sheeting.{}", slab.id), "1994-1-1", "9.3", sref(slab, "sheeting.thicknessM"), "Sheeting as formwork at construction stage", "Profilblech als Schalung im Bauzustand")
        .utilization(dim(u_sh), dim(1.0))
        .explanation(lc(format!("M_Ed = {:.2} kNm/m, M_Rd,sheeting = {:.2} kNm/m, wet-concrete deflection {:.1} mm ≤ L/{div_sheet:.0} = {:.1} mm.{pond_en}{own_en}{work_en}", m_constr / 1e3, m_sheet / 1e3, defl * 1e3, slab.span_m / div_sheet * 1e3), format!("M_Ed = {} kNm/m, M_Rd,Blech = {} kNm/m, Durchbiegung Frischbeton {} mm ≤ L/{div_sheet:.0} = {} mm.{pond_de}{own_de}{work_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", m_constr / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", m_sheet / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", defl * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", slab.span_m / div_sheet * 1e3)))));
    if u_sh > 1.0 {
        sh = sh.remedy(Remedy::at_least(sref(slab, "sheeting.thicknessM"), length(slab.sheeting.thickness_m), length(slab.sheeting.thickness_m * u_sh * 1.05), lc("Increase the sheeting thickness.", "Profilblechdicke erhöhen.")));
        sh = sh.remedy(Remedy::at_most(sref(slab, "spanM"), length(slab.span_m), length(slab.span_m / u_sh.sqrt() * 0.95), lc("Shorten the span or prop the sheeting.", "Spannweite verkürzen oder Profilblech unterstützen.")));
    }
    let gap = [inputs::Gap::new("actions", "variable area load on the sheeting while the concrete is placed", "veränderliche Flächenlast auf dem Profilblech beim Betonieren")];
    report.push(inputs::open(sh, !loaded && u_sh <= 1.0, |leaf| sref(slab, leaf), &gap).build());
    let unplaced = model_limits::unplaced_force(&slab.statics_actions());
    let shared = unplaced.as_ref().filter(|_| slab.actions.iter().filter(|x| x.f_k_n.abs() > 1.0 && x.kind != semio_s_artifact_norm_en1994_model::ActionKind::Fatigue).count() > 1);
    let supported = unplaced.as_ref().filter(|_| slab.support != semio_s_artifact_norm_en1994_model::SupportCondition::SimplySupported);

    let nc = part_slab::bond_force_n_per_m(slab, a, part_slab::bond_length_m(slab));
    let ncf = sec.ap * sec.fyp_d;
    let eta = (nc / ncf.max(1.0)).min(1.0);
    let (m_ed, m_rd, tension_on_top) = part_slab::governing_bending(slab, a, &uls);
    let (basis_en, basis_de) = if !tension_on_top { ("sagging, bond from m–k", "Feld, Verbund aus m–k") } else if top { ("over the support, top reinforcement A_s", "über der Stütze, obere Bewehrung A_s") } else { ("net uplift, sheeting alone", "abhebend, Blech allein") };
    let mut mb = head(a, format!("en1994.9.7.2.mrd.{}", slab.id), "1994-1-1", "9.7.2", sref(slab, "actions"), "Composite slab bending with partial connection", "Biegung Verbunddecke mit Teilverbund").ndps(&combination)
        .utilization(moment(m_ed), moment(m_rd))
        .explanation(lc(format!("{}: m_Ed = {:.2} kNm/m, m_Rd = {:.2} kNm/m (N_c/N_cf = {eta:.2}; {basis_en}).", uls.label_en, m_ed / 1e3, m_rd / 1e3), format!("{}: m_Ed = {} kNm/m, m_Rd = {} kNm/m (N_c/N_cf = {}; {basis_de}).", uls.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", m_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", m_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{eta:.2}")))));
    if m_ed > m_rd {
        let holds = |change: &dyn Fn(&mut CompositeSlab)| {
            let mut trial = slab.clone();
            change(&mut trial);
            let (m_ed, m_rd, _) = part_slab::governing_bending(&trial, a, &uls);
            m_ed <= m_rd
        };
        let bars = smallest_that_holds(slab.as_m2_per_m, slab.concrete_thickness_m * MOST_BARS, |value| holds(&|trial| trial.as_m2_per_m = value)).filter(|_| tension_on_top == top);
        let thickness = smallest_that_holds(slab.concrete_thickness_m, slab.concrete_thickness_m * MOST_THICKNESS, |value| holds(&|trial| trial.concrete_thickness_m = value));
        if let Some(as_need) = bars {
            mb = mb.remedy(Remedy::at_least(sref(slab, "asM2PerM"), area(slab.as_m2_per_m), area(as_need), lc(format!("Increase the slab reinforcement to ≥ {:.0} mm²/m.", as_need * 1e6), format!("Plattenbewehrung auf ≥ {:.0} mm²/m erhöhen.", as_need * 1e6))));
        }
        if let Some(thickness) = thickness {
            mb = mb.remedy(Remedy::at_least(sref(slab, "concreteThicknessM"), length(slab.concrete_thickness_m), length(thickness), lc("Increase the slab thickness.", "Plattendicke erhöhen.")));
        }
        if bars.is_none() && thickness.is_none() {
            if let Some(less) = slab_load_fix(slab, m_rd / m_ed) {
                mb = mb.remedy(less);
            }
        }
    }
    report.push(model_limits::opened(mb.build(), supported));

    let ls = part_slab::shear_span_m(slab);
    let v_l = part_slab::longitudinal_shear_mk_n_per_m(slab);
    let mut mk = head(a, format!("en1994.9.7.3.mk.{}", slab.id), "1994-1-1", "9.7.3", sref(slab, "mFactor"), "Composite slab longitudinal shear (m–k)", "Längsschub Verbunddecke (m–k)").ndps(&combination)
        .utilization(force(v_ed), force(v_l))
        .explanation(lc(format!("V_Ed = {:.1} kN/m, V_l,Rd = {:.1} kN/m (L_s = {:.2} m, γ_VS = 1.25).", v_ed / 1e3, v_l / 1e3, ls), format!("V_Ed = {} kN/m, V_l,Rd = {} kN/m (L_s = {} m, γ_VS = 1,25).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_l / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", ls)))));
    if v_ed > v_l {
        mk = mk.remedy(Remedy::at_least(sref(slab, "sheeting.thicknessM"), length(slab.sheeting.thickness_m), length(slab.sheeting.thickness_m * v_ed / v_l.max(1.0) * 1.05), lc("Increase the sheeting thickness (A_p).", "Profilblechdicke (A_p) erhöhen.")));
        if let Some(rem) = slab_load_fix(slab, v_l / v_ed.max(1.0) * 0.95) {
            mk = mk.remedy(rem);
        }
    }
    report.push(model_limits::opened(mk.build(), &unplaced));

    let v_ed = shear;
    let v_rd = part_slab::vertical_shear_resistance_n_per_m(slab, a);
    let mut vv = head(a, format!("en1994.9.7.5.vrd.{}", slab.id), "1994-1-1", "9.7.5", sref(slab, "concreteThicknessM"), "Composite slab vertical shear", "Querkraft Verbunddecke").ndps(&combination)
        .utilization(force(v_ed), force(v_rd))
        .explanation(lc(format!("V_Ed = {:.1} kN/m, V_v,Rd = {:.1} kN/m (b_o = {:.2} m/m).", v_ed / 1e3, v_rd / 1e3, part_slab::rib_width_sum_m_per_m(slab)), format!("V_Ed = {} kN/m, V_v,Rd = {} kN/m (b_o = {} m/m).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", part_slab::rib_width_sum_m_per_m(slab))))));
    if v_ed > v_rd {
        vv = vv.remedy(Remedy::at_least(sref(slab, "concreteThicknessM"), length(slab.concrete_thickness_m), length(slab.concrete_thickness_m * v_ed / v_rd.max(1.0) * 1.05), lc("Increase the slab thickness.", "Plattendicke erhöhen.")));
    }
    report.push(model_limits::opened(vv.build(), &unplaced));

    let f_ed = part_en1990::concentrated_force_n(slab, cat::constants::PUNCHING_FOOTPRINT_M, a, doc.reliability_class);
    if f_ed > 0.0 {
        let v_p = cat::slab_punching(cat::constants::PUNCHING_FOOTPRINT_M, hc, sec.dp(), sec.ap, part_slab::rib_width_sum_m_per_m(slab), slab.f_ck_pa, p.gamma_c);
        let mut pc = head(a, format!("en1994.9.7.6.punching.{}", slab.id), "1994-1-1", "9.7.6", sref(slab, "concreteThicknessM"), "Composite slab punching shear", "Durchstanzen Verbunddecke")
            .utilization(force(f_ed), force(v_p))
            .explanation(lc(format!("F_Ed = {:.1} kN on a {:.0} mm square footprint, V_p,Rd = {:.1} kN.", f_ed / 1e3, cat::constants::PUNCHING_FOOTPRINT_M * 1e3, v_p / 1e3), format!("F_Ed = {} kN auf {:.0} mm Quadrat-Lasteinleitung, V_p,Rd = {} kN.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", f_ed / 1e3)), cat::constants::PUNCHING_FOOTPRINT_M * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_p / 1e3)))));
        if f_ed > v_p {
            pc = pc.remedy(Remedy::at_least(sref(slab, "concreteThicknessM"), length(slab.concrete_thickness_m), length(slab.concrete_thickness_m * (f_ed / v_p.max(1.0)).sqrt() * 1.1), lc("Increase the slab thickness.", "Plattendicke erhöhen.")));
        }
        report.push(model_limits::opened(pc.build(), shared));
    } else {
        report.push(head(a, format!("en1994.9.7.6.punching.{}", slab.id), "1994-1-1", "9.7.6", sref(slab, "actions"), "Composite slab punching shear", "Durchstanzen Verbunddecke").not_applicable(lc("No concentrated force acts on the slab.", "Auf die Decke wirkt keine Einzellast.")).build());
    }

    let ecm = cat::ecm_pa(slab.f_ck_pa);
    let n = cat::modular_ratio(ecm, cat::constants::PSI_L_PERMANENT, cat::constants::CREEP_PHI);
    let i_eff = cat::slab_effective_i(slab.concrete_thickness_m, hc, sec.ap, sec.e, n);
    let ch = part_en1990::sls_characteristic(&part_slab::actions_per_metre(slab, false), slab.span_m, slab.span_m, slab.support, 1.0, a, doc.reliability_class);
    let q = if cantilever { 2.0 * ch.m_hog_nm / slab.span_m.powi(2) } else { m_to_q(ch.m_nm, slab.span_m, cont) };
    let delta = (if cantilever { 1.0 / 8.0 } else if cont { 0.0054 } else { 5.0 / 384.0 }) * q * slab.span_m.powi(4) / (cat::constants::E_A * i_eff.max(1e-18));
    let divisor = semio_s_plugin_norm_compliance::ndp_number("ndp.en1994.slab.deflection-divisor", a);
    let lim = slab.span_m / divisor;
    let [h_min, hc_min] = ["overall", "concrete"].map(|name| cat::registry_rows::value(cat::registry_rows::SLAB_THICKNESS, name) / 1000.0);
    let rho_min = cat::registry_rows::number(cat::registry_rows::SLAB_TOP_REINFORCEMENT);
    let (det_h, det_hc) = (slab.concrete_thickness_m / h_min, hc_min / hc);
    let as_floor = if top { rho_min * hc } else { 0.0 };
    let (floor_en, floor_de) = if top { (format!(", A_s ≥ {:.1} % h_c over supports", rho_min * 100.0), format!(", A_s ≥ {} % h_c über Auflagern", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", rho_min * 100.0)))) } else { (String::new(), String::new()) };
    let det = det_h.recip().max(det_hc).max(if as_floor > 0.0 { as_floor / slab.as_m2_per_m.max(1e-12) } else { 0.0 });
    let u_sls = (delta / lim).max(det);
    let mut sls = head(a, format!("en1994.9.8.sls.{}", slab.id), "1994-1-1", "9.8", sref(slab, "concreteThicknessM"), "Composite slab serviceability and detailing", "Verbunddecke Gebrauchstauglichkeit und Konstruktion").ndp("ndp.en1994.slab.deflection-divisor")
        .utilization(dim(u_sls), dim(1.0))
        .explanation(lc(format!("{}: δ = {:.1} mm ≤ L/{:.0} = {:.1} mm (I_eff mean of cracked and uncracked); h ≥ {:.0} mm, h_c ≥ {:.0} mm{floor_en}.", ch.label_en, delta * 1e3, divisor, lim * 1e3, h_min * 1e3, hc_min * 1e3), format!("{}: δ = {} mm ≤ L/{:.0} = {} mm (I_eff Mittel aus gerissen und ungerissen); h ≥ {:.0} mm, h_c ≥ {:.0} mm{floor_de}.", ch.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", delta * 1e3)), divisor, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lim * 1e3)), h_min * 1e3, hc_min * 1e3)));
    if u_sls > 1.0 {
        sls = sls.remedy(Remedy::at_least(sref(slab, "concreteThicknessM"), length(slab.concrete_thickness_m), length((slab.concrete_thickness_m * u_sls.cbrt() * 1.05).max(h_min).max(hp + hc_min)), lc("Increase the slab thickness.", "Plattendicke erhöhen.")));
        if top && as_floor > slab.as_m2_per_m {
            sls = sls.remedy(Remedy::at_least(sref(slab, "asM2PerM"), area(slab.as_m2_per_m), area(as_floor * 1.05), lc("Provide the minimum support reinforcement.", "Mindest-Stützbewehrung vorsehen.")));
        }
    }
    report.push(model_limits::opened(sls.build(), supported));
}

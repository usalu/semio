//! 🏗️ Composite beam checks: EN 1994-1-1 §3, §5, §6.2, §6.4, §6.6, §7 (C-01..C-23, C-40..C-43).

use super::*;

const STATIONS: usize = 16;

#[derive(Clone, Copy)]
enum Effect {
    Sagging,
    Hogging,
    Shear,
}

/// 📈️ Relative internal forces of a uniformly loaded beam along its whole length (`s` in `[0, 1]` of the total length of all spans of the layout): the sagging and hogging moment and the shear force of the all-spans-loaded statics of the span position (simple, end, interior, cantilever, unequal neighbours by the three-moment equation), each normalised to the governing value of the designed span.
fn relative(profile: &cat::continuous::Profile, effect: Effect, s: f64) -> f64 {
    match effect {
        Effect::Sagging => profile.sagging(s),
        Effect::Hogging => profile.hogging(s),
        Effect::Shear => profile.shear(s),
    }
}

fn ratio(demand: f64, capacity: f64) -> f64 {
    if capacity > 1e-12 { demand / capacity } else if demand > 0.0 { f64::INFINITY } else { 0.0 }
}

struct BeamCtx<'a> {
    annex: AnnexChoice,
    reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass,
    p: AnnexParams,
    f_y: f64,
    fyd: f64,
    fcc: f64,
    doc: &'a En1994Snapshot,
    beam: &'a CompositeBeam,
    studs: part_studs::BeamStuds,
    supports: part_studs::SupportForces,
    profile: cat::continuous::Profile,
    sec: cat::ISection,
    ys: f64,
    hc: f64,
    le: f64,
    beff: f64,
    beff_h: f64,
    uls: part_en1990::DesignEffects,
    uls_c: part_en1990::DesignEffects,
    sls_char: part_en1990::DesignEffects,
    sls_freq: part_en1990::DesignEffects,
    sls_qp: part_en1990::DesignEffects,
    combination: Vec<&'static str>,
}

impl BeamCtx<'_> {
    /// 🏗️ Largest design moment [N·m] on the bare doubly symmetric steel section at the construction stage, in the span or at a support, in either direction.
    fn construction_moment_nm(&self) -> f64 {
        [self.uls_c.m_nm, self.uls_c.m_hog_nm, self.uls_c.m_rev_nm, self.uls_c.m_hog_rev_nm].into_iter().fold(0.0, f64::max)
    }
}

fn bpath(beam: &CompositeBeam, leaf: &str) -> String {
    format!("beams[id={}].{leaf}", beam.id)
}

fn bref(beam: &CompositeBeam, leaf: &str) -> SubjectRef {
    SubjectRef::new(beam.id.clone(), bpath(beam, leaf), lc(format!("Composite beam {}", names::short(&beam.id)), format!("Verbundträger {}", names::short(&beam.id))))
}

fn heavier_clearing(beam: &CompositeBeam, ok: impl Fn(&CompositeBeam) -> bool) -> Vec<String> {
    beam.steel.heavier_options()
        .into_iter()
        .filter(|d| {
            let Some(sec) = SteelSection::from_catalogue(d) else { return false };
            let mut trial = beam.clone();
            trial.steel = sec;
            ok(&trial)
        })
        .collect()
}

fn load_fix(beam: &CompositeBeam, factor: f64, en: &str, de: &str) -> Option<Remedy> {
    load_remedy(&beam.id, &format!("beams[id={}]", beam.id), lc(format!("Composite beam {}", names::short(&beam.id)), format!("Verbundträger {}", names::short(&beam.id))), &beam.actions, factor, en, de)
}

pub(crate) fn evaluate_beam(report: &mut CheckReport, doc: &En1994Snapshot, beam_in: &CompositeBeam) {
    let annex = doc.annex;
    let p = AnnexParams::for_annex(annex);
    let mut beam = beam_in.clone();
    beam.steel = SteelSection::resolve(&beam.steel);
    let sec = part_1_1::isection(&beam.steel);
    let le = cat::equivalent_span_m(beam.support, beam.span_m, false);
    let le_h = if beam.has_hogging() { cat::le_over_support_m(beam.support, beam.span_m, beam.neighbour_span_m()) } else { beam.span_m };
    let half = beam.spacing_m / 2.0;
    let (span, support, spacing) = (beam.span_m, beam.support, beam.spacing_m);
    let ((uls, uls_c, sls_char, sls_freq, sls_qp), combination) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        (
            part_en1990::uls_composite(&beam.actions, span, beam.adjacent_span_m, support, spacing, annex, doc.reliability_class),
            part_en1990::uls_construction(&beam.actions, span, beam.adjacent_span_m, support, spacing, annex, doc.reliability_class),
            part_en1990::sls_characteristic(&beam.actions, span, beam.adjacent_span_m, support, spacing, annex, doc.reliability_class),
            part_en1990::sls_frequent(&beam.actions, span, beam.adjacent_span_m, support, spacing, annex, doc.reliability_class),
            part_en1990::sls_quasi_permanent(&beam.actions, span, beam.adjacent_span_m, support, spacing, annex, doc.reliability_class),
        )
    });
    let ctx = BeamCtx {
        annex,
        reliability_class: doc.reliability_class,
        p,
        f_y: doc.steel_f_y_pa,
        fyd: doc.steel_f_y_pa / p.gamma_m0,
        fcc: cat::fcc_beam_pa(beam.concrete_f_ck_pa, p.gamma_c),
        doc,
        studs: part_studs::of(&beam, &doc.studs, annex),
        supports: part_studs::support_forces(&beam, doc.steel_f_y_pa, annex),
        sec,
        profile: cat::continuous::Profile::of(cat::span_position(beam.support), span, beam.adjacent_span_m),
        ys: beam.slab_thickness_m,
        hc: part_1_1::concrete_height_m(&beam),
        le,
        beff: cat::effective_width_m(le, 0.0, half, half, false),
        beff_h: cat::effective_width_m(le_h, 0.0, half, half, false),
        uls,
        uls_c,
        sls_char,
        sls_freq,
        sls_qp,
        combination,
        beam: &beam,
    };
    geometry(report, &ctx, doc);
    flexure(report, &ctx);
    connection(report, &ctx);
    shear(report, &ctx);
    ltb(report, &ctx);
    sls_stress(report, &ctx);
    deflection(report, &ctx);
    crack(report, &ctx);
    tension_stiffening(report, &ctx);
}

/// 🏷️ C-02 classification of the steel section (cl. 5.5, Table 5.2), C-03/C-04 effective width and equivalent span, global analysis (cl. 5.4).
fn geometry(r: &mut CheckReport, c: &BeamCtx, doc: &En1994Snapshot) {
    let (b, a) = (c.beam, c.annex);
    let f_u_stud = c.studs.rows.iter().map(|s| s.f_u_pa).fold(0.0, f64::max);
    let grade = part_1_1::plate_yield_pa(&b.steel, 0.0, c.f_y);
    let sc = cat::material_scope(b.concrete_f_ck_pa, grade, f_u_stud);
    let u_max = cat::stud_strength_limit_pa();
    let ratio = (b.concrete_f_ck_pa / 60e6).max(grade / 460e6).max(f_u_stud / u_max);
    let mut m = head(a, format!("en1994.3.materials.{}", b.id), "1994-1-1", "3", bref(b, "concreteFCkPa"), "Material validity ranges", "Werkstoffgrenzen")
        .utilization(dim(ratio), dim(1.0))
        .explanation(lc(format!("f_ck = {:.0} MPa, f_y = {:.0} MPa, f_u,stud = {:.0} MPa inside C20/25..C60/75, S235..S460, {:.0} MPa.", b.concrete_f_ck_pa / 1e6, c.f_y / 1e6, f_u_stud / 1e6, u_max / 1e6), format!("f_ck = {:.0} MPa, f_y = {:.0} MPa, f_u,Bolzen = {:.0} MPa innerhalb C20/25..C60/75, S235..S460, {:.0} MPa.", b.concrete_f_ck_pa / 1e6, c.f_y / 1e6, f_u_stud / 1e6, u_max / 1e6)));
    if !sc.in_scope {
        m = m.status(CheckStatus::UnverifiedBasis).explanation(lc(
            format!("Outside the standard's scope: {}. The other checks of this beam are not covered by EN 1994-1-1.", sc.violation),
            format!("Außerhalb des Anwendungsbereichs der Norm: {}. Die übrigen Nachweise dieses Trägers sind durch EN 1994-1-1 nicht gedeckt.", sc.violation_de),
        ));
    }
    r.push(m.build());

    let capped = c.le / 4.0 > b.spacing_m;
    r.push(
        head(a, format!("en1994.5.4.1.2.beff.{}", b.id), "1994-1-1", "5.4.1.2", bref(b, "spacingM"), "Effective width b_eff", "Mitwirkende Breite b_eff")
            .informative(length(c.beff))
            .explanation(lc(
                format!("L_e = {:.2} m, b_ei = min(L_e/8, s/2) → b_eff = {:.3} m{} (hogging region {:.3} m), for a beam spacing of {:.2} m.", c.le, c.beff, if capped { ", capped by the beam spacing" } else { "" }, c.beff_h, b.spacing_m),
                format!("L_e = {} m, b_ei = min(L_e/8, s/2) → b_eff = {} m{} (Stützbereich {} m), bei einem Trägerabstand von {} m.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", c.le)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", c.beff)), if capped { ", durch den Trägerabstand begrenzt" } else { "" }, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", c.beff_h)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", b.spacing_m))),
            ))
            .build(),
    );

    let class = part_1_1::section_class(&b.steel, c.f_y);
    let mut cls = head(a, format!("en1994.5.5.class.{}", b.id), "1994-1-1", "5.5", bref(b, "steel.twM"), "Steel section classification", "Querschnittsklasse Stahlprofil")
        .informative(dim(class as f64))
        .explanation(lc(format!("Section class {class} from c/t_f and h_w/t_w (t_w={:.1} mm, t_f={:.1} mm).", b.steel.tw_m * 1000.0, b.steel.tf_m * 1000.0), format!("Querschnittsklasse {class} aus c/t_f und h_w/t_w (t_w={} mm, t_f={} mm).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", b.steel.tw_m * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", b.steel.tf_m * 1000.0)))));
    if class > 3 {
        cls = cls.status(CheckStatus::UnverifiedBasis).explanation(lc("Section class 4: the effective section after local buckling is not implemented, so the checks on the full section stay open.", "Querschnittsklasse 4: Der wirksame Querschnitt nach lokalem Beulen ist nicht umgesetzt, daher bleiben die Nachweise am vollen Querschnitt offen."));
        let clearing = heavier_clearing(b, |t| part_1_1::section_class(&t.steel, c.f_y) <= 3);
        if !clearing.is_empty() {
            cls = cls.remedy(Remedy::one_of(bref(b, "steel.designation"), clearing, lc("Select a catalogue section of class 1–3.", "Katalogquerschnitt der Klasse 1–3 wählen.")));
        } else {
            cls = cls.remedy(Remedy::at_least(bref(b, "steel.twM"), length(b.steel.tw_m), length(b.steel.tw_m * 1.2), lc("Increase web/flange thickness to improve the class.", "Steg-/Flanschdicke erhöhen, um die Klasse zu verbessern.")));
        }
    }
    r.push(cls.build());

    if b.is_continuous() || b.has_hogging() {
        let (l1, l2) = (b.span_m, b.neighbour_span_m());
        let ratio = l1.min(l2) / l1.max(l2);
        let mut an = head(a, format!("en1994.5.4.2.analysis.{}", b.id), "1994-1-1", "5.4.2", bref(b, "support"), "Global analysis: cracked regions", "Globale Berechnung: gerissene Bereiche")
            .minimum(dim(ratio), dim(model_limits::CRACKED_SPAN_RATIO))
            .explanation(lc(
                format!("Two spans of {l1:.2} m / {l2:.2} m: ratio {ratio:.2} (limit 0.6 for the 15 % cracked-length rule of cl. 5.4.2.3); internal forces use constant EI of the two-span statics, the model carries one span length."),
                format!("Zwei Felder {} m / {} m: Verhältnis {} (Grenze 0,6 für die 15-%-Regel der gerissenen Länge nach Abs. 5.4.2.3); Schnittgrößen mit konstantem EI der Zweifeldstatik, das Modell führt eine Stützweite.", semio_s_plugin_norm_compliance::german_number(format_args!("{l1:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{l2:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.2}"))),
            ));
        let rule = model_limits::cracked_rule(b);
        if l1 <= 1e-9 {
            an = inputs::open(an.evidence_only(CheckStatus::UnverifiedBasis).explanation(lc("The span is not above 0, so there is no ratio of spans.", "Die Stützweite ist nicht größer als 0, daher gibt es kein Stützweitenverhältnis.")), true, |leaf| bref(b, leaf), &[inputs::Gap::new("spanM", "span", "Stützweite")]);
        } else if let model_limits::CrackedRule::NotUsed = rule {
            an = an.not_applicable(lc("Uncracked global analysis selected (cracked length fraction 0): the 15 % rule is not used.", "Ungerissene globale Berechnung gewählt (gerissener Längenanteil 0): die 15-%-Regel wird nicht angewendet."));
        } else if let model_limits::CrackedRule::Broken(reason) = rule {
            an = an.status(CheckStatus::UnverifiedBasis).explanation(reason);
            if ratio < model_limits::CRACKED_SPAN_RATIO {
                an = an.remedy(Remedy::exactly(bref(b, "crackedLengthFraction"), dim(b.cracked_length_fraction), dim(0.0), lc("Use an uncracked analysis for unequal spans (cracked length fraction 0).", "Bei ungleichen Feldern ungerissene Berechnung verwenden (gerissener Längenanteil 0).")));
                an = an.remedy(if l2 < l1 {
                    Remedy::at_least(bref(b, "adjacentSpanM"), length(l2), length(0.6 * l1 * (1.0 + 1e-9)), lc(format!("Or lengthen the adjacent span from {l2:.2} m to at least {:.2} m (ratio 0.6).", 0.6 * l1), format!("Oder das Nachbarfeld von {} m auf mindestens {} m verlängern (Verhältnis 0,6).", semio_s_plugin_norm_compliance::german_number(format_args!("{l2:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", 0.6 * l1)))))
                } else {
                    Remedy::at_most(bref(b, "adjacentSpanM"), length(l2), length(l1 / 0.6 * (1.0 - 1e-9)), lc(format!("Or shorten the adjacent span from {l2:.2} m to at most {:.2} m (ratio 0.6).", l1 / 0.6), format!("Oder das Nachbarfeld von {} m auf höchstens {} m verkürzen (Verhältnis 0,6).", semio_s_plugin_norm_compliance::german_number(format_args!("{l2:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", l1 / 0.6)))))
                });
            }
        }
        r.push(an.build());
        cracked_analysis(r, c);
    }
    let _ = doc;
}

fn cracked_analysis(r: &mut CheckReport, c: &BeamCtx) {
    let (b, a) = (c.beam, c.annex);
    let position = cat::span_position(b.support);
    let fraction = b.cracked_length_fraction.clamp(0.0, 0.5);
    let id = format!("en1994.5.4.2.3.cracked.{}", b.id);
    let (en, de) = ("Global analysis with cracked stiffness EI₂", "Globale Berechnung mit gerissener Steifigkeit EI₂");
    if fraction <= 1e-9 {
        r.push(head(a, id, "1994-1-1", "5.4.2.3", bref(b, "crackedLengthFraction"), en, de).not_applicable(lc("Uncracked global analysis selected (cracked length fraction 0).", "Ungerissene globale Berechnung gewählt (gerissener Längenanteil 0).")).build());
        return;
    }
    let i_0 = cat::transformed(&c.sec, c.ys, c.beff, c.hc, cat::modular_ratio(b.concrete_e_cm_pa, 0.0, 0.0)).i;
    let (r_hog, r_sag) = cat::continuous::cracking_ratios(position, b.span_m, b.adjacent_span_m, stiffness(c, i_0), cat::continuous::Stiffness::uniform(cat::constants::E_A * i_0));
    let as_total = b.as_hogging_m2_per_m * c.beff_h;
    let (m_pl_hog, _) = cat::plastic_hogging(&c.sec, c.fyd, c.ys, as_total, cat::constants::REBAR_FSK / c.p.gamma_s, cat::constants::HOGGING_REBAR_DEPTH_M);
    let m_pl_sag = cat::plastic_full(&c.sec, c.fyd, c.ys, c.beff, c.hc, c.fcc).m_nm;
    let (m_sag, m_hog) = (c.uls.m_nm * r_sag, c.uls.m_hog_nm.abs() * r_hog);
    let util = ratio(m_sag, m_pl_sag).max(ratio(m_hog, m_pl_hog));
    let mut chk = head(a, id, "1994-1-1", "5.4.2.3", bref(b, "crackedLengthFraction"), en, de).ndps(&c.combination)
        .utilization(dim(util), dim(1.0))
        .explanation(lc(
            format!("EI₂ over {:.0} % of the span at each internal support (cl. 5.4.2.3(3)): support moment ×{r_hog:.3} and span moment ×{r_sag:.3} of the uncracked analysis, M_sag = {:.1} kNm ≤ M_pl,Rd = {:.1} kNm, M_hog = {:.1} kNm ≤ M_pl,Rd,hog = {:.1} kNm.", fraction * 100.0, m_sag / 1e3, m_pl_sag / 1e3, m_hog / 1e3, m_pl_hog / 1e3),
            format!("EI₂ auf {:.0} % der Stützweite an jeder Innenstütze (Abs. 5.4.2.3(3)): Stützmoment ×{} und Feldmoment ×{} der ungerissenen Berechnung, M_Feld = {} kNm ≤ M_pl,Rd = {} kNm, M_Stütz = {} kNm ≤ M_pl,Rd,Stütz = {} kNm.", fraction * 100.0, semio_s_plugin_norm_compliance::german_number(format_args!("{r_hog:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{r_sag:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_sag / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_pl_sag / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_hog / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_pl_hog / 1e3))),
        ));
    if util > 1.0 {
        chk = chk.remedy(Remedy::exactly(bref(b, "crackedLengthFraction"), dim(fraction), dim(0.0), lc("Use the uncracked global analysis.", "Ungerissene globale Berechnung verwenden.")));
        if let Some(rem) = load_fix(b, (1.0 / util).clamp(0.0, 1.0) * 0.95, "Reduce the imposed load.", "Nutzlast reduzieren.") {
            chk = chk.remedy(rem);
        }
    }
    r.push(chk.build());
}

/// 💪️ C-07..C-10 bending resistance of buildings and C-50 classification and resistance of bridge girders (EN 1994-2 6.2: plastic only for classes 1 and 2).
fn flexure(r: &mut CheckReport, c: &BeamCtx) {
    let (b, a) = (c.beam, c.annex);
    let m_ed = c.uls.m_nm;
    let capacity = c.studs.span_capacity_n(&c.supports);
    let ncf = cat::plastic_full(&c.sec, c.fyd, c.ys, c.beff, c.hc, c.fcc).nc_n.max(1.0);
    let nc = capacity.min(ncf);
    let eta = part_1_1::degree_from_capacity(capacity, part_1_1::n_cf_n(b, c.beff, c.f_y, c.annex).max(1.0));
    let sb = cat::plastic_sagging(&c.sec, c.fyd, c.ys, c.beff, c.hc, c.fcc, nc);
    let full = cat::plastic_full(&c.sec, c.fyd, c.ys, c.beff, c.hc, c.fcc);
    let m_pla = b.steel.w_pl_y_m3 * c.fyd;
    let class = part_1_1::section_class(&b.steel, c.f_y);
    let n0 = cat::modular_ratio(b.concrete_e_cm_pa, 0.0, 0.0);
    let m_a = if b.construction == semio_s_artifact_norm_en1994_model::ConstructionMethod::Unpropped { c.uls_c.m_nm.max(0.0) } else { 0.0 };
    let resistance = |t: &CompositeBeam| {
        let sec = part_1_1::isection(&t.steel);
        let block = cat::plastic_sagging(&sec, c.fyd, c.ys, c.beff, c.hc, c.fcc, c.studs.span_capacity_n(&part_studs::support_forces(t, c.f_y, a)));
        if part_1_1::section_class(&t.steel, c.f_y) <= 2 {
            return block.m_nm;
        }
        let el = cat::transformed(&sec, c.ys, c.beff, c.hc, n0);
        cat::elastic_resistance(m_a, &sec, &el, c.ys, n0, c.fyd, c.fcc, 1.0).1.min(block.m_nm)
    };
    let m_rd = resistance(b);
    let mut bending = head(a, format!("en1994.6.2.1.3.mrd.{}", b.id), "1994-1-1", "6.2.1.3", bref(b, "actions"), "Composite plastic bending resistance", "Plastische Verbund-Biegetragfähigkeit").ndps(&c.combination)
        .utilization(moment(m_ed), moment(m_rd))
        .explanation(lc(
            format!("{}: M_Ed = {:.1} kNm, M_Rd(η={eta:.2}, stress block, NA in {}) = {:.1} kNm (class {class}), M_pl,Rd = {:.1} kNm, b_eff = {:.3} m.", c.uls.label_en, m_ed / 1e3, sb.zone, m_rd / 1e3, full.m_nm / 1e3, c.beff),
            format!("{}: M_Ed = {} kNm, M_Rd(η={}, Spannungsblock, PNA: {}) = {} kNm (Klasse {class}), M_pl,Rd = {} kNm, b_eff = {} m.", c.uls.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{eta:.2}")), sb.zone_de(), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", full.m_nm / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", c.beff))),
        ))
        .sampled(STATIONS, |s| {
            let m = m_ed * relative(&c.profile, Effect::Sagging, s);
            (ratio(m, m_rd), vec![moment(m), moment(m_rd)])
        });
    if m_ed > m_rd {
        if let Some(rem) = load_fix(b, m_rd / m_ed.max(1.0) * 0.95, "Reduce the imposed floor load.", "Nutzlast reduzieren.") {
            bending = bending.remedy(rem);
        }
        bending = bending.remedy(Remedy::at_least(bref(b, "slabThicknessM"), length(b.slab_thickness_m), length((b.slab_thickness_m * m_ed / m_rd.max(1.0)).min(0.30)), lc("Increase slab thickness.", "Plattendicke erhöhen.")));
        bending = bending.remedy(section_choice(b, lc("Select a heavier steel section.", "Schwereren Stahlquerschnitt wählen."), |t| ratio(m_ed, resistance(t))));
    }
    r.push(bending.build());

    let m_lin = cat::plastic_linear(m_pla, full.m_nm, eta);
    let mut lin = head(a, format!("en1994.6.2.1.3.linear.{}", b.id), "1994-1-1", "6.2.1.3", bref(b, "actions"), "Partial connection, linear interpolation (conservative)", "Teilverbund, lineare Interpolation (konservativ)").ndps(&c.combination)
        .utilization(moment(m_ed), moment(m_lin))
        .explanation(lc(format!("M_a,pl,Rd + η·(M_pl,Rd − M_a,pl,Rd) = {:.1} kNm ≤ stress-block {:.1} kNm.", m_lin / 1e3, sb.m_nm / 1e3), format!("M_a,pl,Rd + η·(M_pl,Rd − M_a,pl,Rd) = {} kNm ≤ Spannungsblock {} kNm.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_lin / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sb.m_nm / 1e3)))));
    if m_ed > m_lin {
        lin = lin.status(CheckStatus::Warning);
    }
    r.push(lin.build());

    if b.has_hogging() {
        let as_total = b.as_hogging_m2_per_m * c.beff_h;
        let fsd = cat::constants::REBAR_FSK / c.p.gamma_s;
        let (m_hog_rd, _) = cat::plastic_hogging(&c.sec, c.fyd, c.ys, as_total, fsd, cat::constants::HOGGING_REBAR_DEPTH_M);
        let m_hog = c.uls.m_hog_nm.abs();
        let mut hog = head(a, format!("en1994.6.2.1.2.hogging.{}", b.id), "1994-1-1", "6.2.1.2", bref(b, "asHoggingM2PerM"), "Hogging plastic bending resistance", "Plastische Biegetragfähigkeit im Stützbereich").ndps(&c.combination)
            .utilization(moment(m_hog), moment(m_hog_rd))
            .explanation(lc(format!("M_Ed,hog = {:.1} kNm, M_pl,Rd,hog = {:.1} kNm (A_s = {:.0} mm² over b_eff = {:.2} m).", m_hog / 1e3, m_hog_rd / 1e3, as_total * 1e6, c.beff_h), format!("M_Ed,Stütz = {} kNm, M_pl,Rd,Stütz = {} kNm (A_s = {:.0} mm² auf b_eff = {} m).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_hog / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_hog_rd / 1e3)), as_total * 1e6, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", c.beff_h)))))
            .sampled(STATIONS, |s| {
                let m = m_hog * relative(&c.profile, Effect::Hogging, s);
                (ratio(m, m_hog_rd), vec![moment(m), moment(m_hog_rd)])
            });
        if m_hog > m_hog_rd {
            hog = hog.remedy(Remedy::at_least(bref(b, "asHoggingM2PerM"), area(b.as_hogging_m2_per_m), area(b.as_hogging_m2_per_m * (m_hog / m_hog_rd.max(1.0)).max(1.05) * 1.5), lc("Increase the hogging reinforcement.", "Stützbewehrung erhöhen.")));
            if let Some(rem) = load_fix(b, m_hog_rd / m_hog.max(1.0) * 0.95, "Reduce the imposed load.", "Nutzlast reduzieren.") {
                hog = hog.remedy(rem);
            }
        }
        r.push(hog.build());
    }

    let m_c = c.construction_moment_nm();
    let mut cst = head(a, format!("en1994.6.2.1.construction.{}", b.id), "1994-1-1", "6.2.1", bref(b, "actions"), "Construction-stage steel bending", "Biegung Stahl im Bauzustand").ndps(&c.combination)
        .utilization(moment(m_c), moment(m_pla))
        .explanation(lc(format!("Construction {}: M_Ed,c = {:.1} kNm ({}), M_pl,a,Rd = {:.1} kNm.", c.uls_c.label_en, m_c / 1e3, b.construction, m_pla / 1e3), format!("Herstellung {}: M_Ed,c = {} kNm ({}), M_pl,a,Rd = {} kNm.", c.uls_c.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_c / 1e3)), semio_s_artifact_norm_en1994_checks::german::construction(b.construction), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_pla / 1e3)))));
    if m_c <= 0.0 && b.construction == semio_s_artifact_norm_en1994_model::ConstructionMethod::Propped {
        cst = cst.not_applicable(lc("Propped construction without construction-stage actions: the props carry the fresh concrete and the steel section has no moment of its own.", "Herstellung mit Hilfsstützen ohne Einwirkungen im Bauzustand: Die Hilfsstützen tragen den Frischbeton, das Stahlprofil hat kein eigenes Moment."));
    }
    if m_c > m_pla {
        let cons: Vec<CharacteristicAction> = b.actions.iter().filter(|x| x.stage == semio_s_artifact_norm_en1994_model::ActionStage::Construction && x.kind == semio_s_artifact_norm_en1994_model::ActionKind::Construction).cloned().collect();
        let fix = load_remedy(&b.id, &format!("beams[id={}]", b.id), lc(format!("Composite beam {}", names::short(&b.id)), format!("Verbundträger {}", names::short(&b.id))), &cons, m_pla / m_c.max(1.0) * 0.9, "Reduce the construction load.", "Belastung im Bauzustand reduzieren.").or_else(|| load_fix(b, m_pla / m_c.max(1.0) * 0.9, "Reduce the load.", "Last reduzieren."));
        if let Some(rem) = fix {
            cst = cst.remedy(rem);
        }
        cst = cst.remedy(Remedy::at_most(bref(b, "spanM"), length(b.span_m), length(b.span_m * (m_pla / m_c.max(1.0)).sqrt() * 0.95), lc("Shorten the span or add temporary props.", "Spannweite verkürzen oder Hilfsstützen anordnen.")));
    }
    r.push(cst.build());

    let m_rev = c.uls.m_rev_nm.max(c.uls.m_hog_rev_nm);
    if m_rev > 1.0 {
        let m_rd = |t: &CompositeBeam| part_1_1::ltb_moment_resistance_nm(t, c.f_y, a).min(t.steel.w_pl_y_m3 * c.fyd);
        let limit = m_rd(b);
        let mut rev = head(a, format!("en1994.6.2.1.reversal.{}", b.id), "1994-1-1", "6.2.1", bref(b, "actions"), "Bending under net uplift", "Biegung bei abhebender Belastung").ndps(&c.combination)
            .utilization(moment(m_rev), moment(limit))
            .explanation(lc(
                format!("Net uplift reverses the moment: M_Ed = {:.1} kNm (permanent actions with γ_G,inf, downward variable actions left out). The slab is in tension, so the steel section alone resists with the compression flange free over {:.2} m: M_b,Rd = {:.1} kNm.", m_rev / 1e3, b.ltb_length_m, limit / 1e3),
                format!("Abhebende Lasten kehren das Moment um: M_Ed = {} kNm (ständige Einwirkungen mit γ_G,inf, abwärts gerichtete veränderliche Einwirkungen weggelassen). Die Platte wird gezogen, daher trägt das Stahlprofil allein mit freiem Druckgurt über {} m: M_b,Rd = {} kNm.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_rev / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", b.ltb_length_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limit / 1e3))),
            ));
        if m_rev > limit {
            rev = rev.remedy(section_choice(b, lc("Select a heavier steel section.", "Schwereren Stahlquerschnitt wählen."), |t| ratio(m_rev, m_rd(t))));
        }
        r.push(rev.build());
    }
}

fn studs_ref(beam: &CompositeBeam) -> SubjectRef {
    SubjectRef::new(beam.id.clone(), "studs", lc(format!("Shear studs of beam {}", names::short(&beam.id)), format!("Kopfbolzendübel von Träger {}", names::short(&beam.id))))
}

fn stud_ref(beam: &CompositeBeam, stud: &str, leaf: &str) -> SubjectRef {
    SubjectRef::new(beam.id.clone(), format!("studs[id={stud}].{leaf}"), lc(format!("Shear stud {} of beam {}", names::stud(stud), names::short(&beam.id)), format!("Kopfbolzendübel {} von Träger {}", names::stud(stud), names::short(&beam.id))))
}

/// 📈️ The uniform plastic shear flow [N/m] of each half: the concrete force `nc_req_n` and the bar force of its support; the bar force of a cantilever is spread over its whole length.
fn plastic_flow(c: &BeamCtx, nc_req_n: f64) -> impl Fn(f64) -> f64 {
    let (mid, span, supports) = (c.studs.mid_m(), c.beam.span_m, c.supports);
    move |x| if supports.cantilever { part_studs::plastic_flow_n_per_m(supports.largest_n(), 2.0 * span) } else { part_studs::plastic_flow_n_per_m(nc_req_n + supports.of(x < mid), span) }
}

/// 📈️ The elastic shear flow `v(x) ∝ |V(x)|` [N/m] that transfers the same forces as [`plastic_flow`].
fn elastic_flow<'a>(c: &'a BeamCtx, nc_req_n: f64) -> impl Fn(f64) -> f64 + 'a {
    let (lo, mid, hi) = (c.studs.origin_m, c.studs.mid_m(), c.studs.end_m());
    let shape = move |x: f64| relative(&c.profile, Effect::Shear, x / c.profile.total().max(1e-9));
    let integral = |a: f64, b: f64| (0..200).map(|k| shape(a + (b - a) * (k as f64 + 0.5) / 200.0)).sum::<f64>() * (b - a) / 200.0;
    let (left, right) = (integral(lo, mid).max(1e-9), integral(mid, hi).max(1e-9));
    move |x| if c.supports.cantilever { c.supports.largest_n() * shape(x) / (left + right) } else if x < mid { (nc_req_n + c.supports.left_n) * shape(x) / left } else { (nc_req_n + c.supports.right_n) * shape(x) / right }
}

impl BeamCtx<'_> {
    /// 🔩️ The stud a new stud copies: the last stud inside the span, or the typical stud when the beam has none.
    fn reference_stud(&self) -> Stud {
        let b = self.beam;
        self.studs.in_span().last().map_or_else(|| Stud::typical("", &b.id, 0.0), |r| Stud { id: String::new(), beam_id: b.id.clone(), x_m: r.x_m, diameter_m: r.diameter_m, height_m: r.height_m, f_u_pa: r.f_u_pa })
    }

    /// 🔩️ The resistance a new stud adds to a station of its own.
    fn reference_resistance_n(&self) -> f64 {
        part_studs::resistance_of(self.beam, &self.reference_stud(), 1, &self.p).3
    }

    /// 🆔️ The first free id `<beam>-stud-<n>`.
    fn fresh_stud_id(&self) -> String {
        (0..).map(|n| format!("{}-stud-{n}", self.beam.id)).find(|id| !self.doc.studs.iter().any(|s| &s.id == id)).unwrap_or_default()
    }

    /// ➕ The remedy that inserts one stud like the reference stud at the next position of the weaker half span.
    fn insert_remedy(&self, en: String, de: String) -> Remedy {
        self.insert_at(self.studs.next_position_beside(&self.supports), en, de)
    }

    /// ➕ The remedy that inserts one stud like the reference stud at `x_m`.
    fn insert_at(&self, x_m: f64, en: String, de: String) -> Remedy {
        let (b, s) = (self.beam, self.reference_stud());
        let row = format!(r#"{{"id":"{}","beamId":"{}","xM":"$required","diameterM":{},"heightM":{},"fUPa":{}}}"#, self.fresh_stud_id(), b.id, s.diameter_m, s.height_m, s.f_u_pa);
        Remedy::insert(studs_ref(b), row, length(x_m), lc(en, de))
    }
}

/// 📏️ Whether moving the stud that ends gap `g` into `[s_min, s_max]` lowers the worst spacing utilisation below `now`; the move lengthens or shortens the next gap by the same amount. A stud so thick that `s_min` exceeds `s_max` has no gap to move to.
fn spacing_move_helps(gaps: &[part_studs::Gap], g: &part_studs::Gap, hc: f64, s_min: f64, s_max: f64, now: f64) -> bool {
    let Some(index) = gaps.iter().position(|x| x.after == g.after).filter(|_| s_min <= s_max) else { return false };
    let moved = g.gap_m.clamp(s_min, s_max);
    let worst = gaps.iter().enumerate().map(|(i, x)| {
        let gap = if i == index { moved } else if i == index + 1 { x.gap_m + g.gap_m - moved } else { x.gap_m };
        cat::stud_spacing_rule(x.diameter_m, hc, gap).0
    }).fold(0.0, f64::max);
    worst < now - 1e-9
}

/// 📏️ The worst spacing utilisation once a stud of the diameter `d_m` stands in the middle of the gap `g`, or, without a diameter, once the stud that ends `g` is taken away.
fn spacing_after(gaps: &[part_studs::Gap], g: &part_studs::Gap, hc: f64, d_m: Option<f64>) -> f64 {
    let Some(index) = gaps.iter().position(|x| x.after == g.after) else { return f64::INFINITY };
    let changed = gaps.iter().enumerate().filter_map(|(i, x)| match d_m {
        Some(d_m) if i == index => Some((x.diameter_m.max(d_m), x.gap_m / 2.0)),
        None if i == index => None,
        None if i == index + 1 => Some((x.diameter_m.max(g.diameter_m), x.gap_m + g.gap_m)),
        _ => Some((x.diameter_m, x.gap_m)),
    });
    changed.map(|(d_m, gap_m)| cat::stud_spacing_rule(d_m, hc, gap_m).0).fold(0.0, f64::max)
}

/// 📏️ What brings the governing gap `g` into `[s_min, s_max]`: moving the stud behind it, one more stud in the middle of a gap that is too wide, or one stud less where they stand too close, whichever lowers the worst utilisation `now`; where several gaps are equally bad no single edit does, and the advice names all of them.
fn spacing_remedy(c: &BeamCtx, gaps: &[part_studs::Gap], g: &part_studs::Gap, s_min: f64, s_max: f64, now: f64) -> Option<Remedy> {
    let b = c.beam;
    if spacing_move_helps(gaps, g, c.hc, s_min, s_max, now) {
        return Some(Remedy::exactly(stud_ref(b, &g.after, "xM"), length(g.after_x_m), length(g.after_x_m - g.gap_m + g.gap_m.clamp(s_min, s_max)), lc(format!("Move stud {} to a gap within {:.0}–{:.0} mm.", names::stud(&g.after), s_min * 1000.0, s_max * 1000.0), format!("Bolzen {} auf einen Abstand von {:.0}–{:.0} mm verschieben.", names::stud(&g.after), s_min * 1000.0, s_max * 1000.0))));
    }
    if s_min > s_max {
        None
    } else if g.gap_m > s_max && spacing_after(gaps, g, c.hc, Some(c.reference_stud().diameter_m)) >= now - 1e-9 {
        let (wide, more) = gaps.iter().filter(|x| x.gap_m > s_max + 1e-9).fold((0, 0.0), |(wide, more), x| (wide + 1, more + (x.gap_m / s_max - 1e-9).ceil() - 1.0));
        Some(Remedy::advisory(studs_ref(b), lc(format!("Gaps wider than {:.0} mm: {wide}. Spread at least {more:.0} more studs evenly within them.", s_max * 1000.0), format!("Abstände über {:.0} mm: {wide}. Darin insgesamt mindestens {more:.0} weitere Bolzen gleichmäßig verteilen.", s_max * 1000.0))))
    } else if g.gap_m < s_min && (c.studs.in_span().filter(|row| (row.x_m - g.after_x_m).abs() <= part_studs::STATION_TOLERANCE_M).count() > 1 || spacing_after(gaps, g, c.hc, None) >= now - 1e-9) {
        let close = gaps.iter().filter(|x| x.gap_m < s_min - 1e-9).count();
        Some(Remedy::advisory(studs_ref(b), lc(format!("Gaps below {:.0} mm: {close}. Remove or move studs until all stations stand at least that far apart.", s_min * 1000.0), format!("Abstände unter {:.0} mm: {close}. Bolzen entfernen oder verschieben, bis alle Reihen mindestens so weit auseinander stehen.", s_min * 1000.0))))
    } else if g.gap_m > s_max {
        Some(c.insert_at(g.after_x_m - g.gap_m / 2.0, format!("Insert a stud between {} and {}; repeat this until no gap exceeds {:.0} mm.", names::stud(&g.before), names::stud(&g.after), s_max * 1000.0), format!("Einen Bolzen zwischen {} und {} einfügen; wiederholen, bis kein Abstand über {:.0} mm liegt.", names::stud(&g.before), names::stud(&g.after), s_max * 1000.0)))
    } else {
        let stud = SubjectRef::new(b.id.clone(), format!("studs[id={}]", g.after), stud_ref(b, &g.after, "xM").label);
        Some(Remedy::remove(stud, lc(format!("Remove stud {}; the studs stand closer than {:.0} mm.", names::stud(&g.after), s_min * 1000.0), format!("Bolzen {} entfernen; die Bolzen stehen enger als {:.0} mm.", names::stud(&g.after), s_min * 1000.0))))
    }
}

/// 🔩️ C-15..C-20 shear connection of one beam from its persisted studs: spacing and layout (6.6.5.5, 6.6.1.1), detailing (6.6.5), the resistance of the weaker half span (6.6.3.1, 6.6.4), the force of every stud (6.6.2) and the minimum degree of connection (6.6.1.2), then the longitudinal shear of the slab (6.6.6).
fn connection(r: &mut CheckReport, c: &BeamCtx) {
    let (b, a) = (c.beam, c.annex);
    let hp = b.sheeting.height_m;
    let origin = c.studs.origin_m;
    let (_, s_max) = part_1_1::stud_spacing_limits_m(b, 0.0);
    let gaps = c.studs.gaps();
    let worst_gap = gaps.iter().map(|g| (g, cat::stud_spacing_rule(g.diameter_m, c.hc, g.gap_m))).max_by(|x, y| x.1 .0.total_cmp(&y.1 .0));
    let mut ssp = head(a, format!("en1994.6.6.5.5.spacing.{}", b.id), "1994-1-1", "6.6.5.5", worst_gap.map_or_else(|| studs_ref(b), |(g, _)| stud_ref(b, &g.after, "xM")), "Stud longitudinal spacing limits", "Grenzwerte Bolzenlängsabstand");
    if let Some((g, (u, rule))) = worst_gap {
        let (s_min, _) = part_1_1::stud_spacing_limits_m(b, g.diameter_m);
        ssp = ssp.utilization(dim(u), dim(1.0)).explanation(lc(
            format!("{} gaps between stud stations, governing {:.0} mm between {} and {} within {:.0}–{:.0} mm required ({rule}); unverified: s_max = min(6·h_c, 800 mm) is the stricter reading, 6.6.5.5(3) may relate the limit to the total slab thickness (clause text not in the repo).", gaps.len(), g.gap_m * 1000.0, g.before, g.after, s_min * 1000.0, s_max * 1000.0),
            format!("{} Abstände zwischen den Bolzenstationen, maßgebend {:.0} mm zwischen {} und {} innerhalb {:.0}–{:.0} mm gefordert ({}); ungeprüft: s_max = min(6·h_c, 800 mm) ist die strengere Lesart, 6.6.5.5(3) kann den Grenzwert auf die gesamte Plattendicke beziehen (Klauseltext nicht im Repo).", gaps.len(), g.gap_m * 1000.0, g.before, g.after, s_min * 1000.0, s_max * 1000.0, semio_s_plugin_norm_compliance::german_number(rule)),
        ));
        if let Some(remedy) = (u > 1.0).then(|| spacing_remedy(c, &gaps, g, s_min, s_max, u)).flatten() {
            ssp = ssp.remedy(remedy);
        }
    } else {
        ssp = ssp.not_applicable(lc("Fewer than two stud stations inside the span.", "Weniger als zwei Bolzenstationen innerhalb der Stützweite."));
    }
    r.push(ssp.build());

    let total = c.studs.rows.len();
    let outside: Vec<&part_studs::StudResistance> = c.studs.outside_span().collect();
    let first = outside.first().map_or("–", |s| s.id.as_str());
    r.push(
        head(a, format!("en1994.6.6.1.1.layout.{}", b.id), "1994-1-1", "6.6.1.1", studs_ref(b), "Studs inside the designed span", "Bolzen innerhalb der bemessenen Stützweite")
            .informative(dim((total - outside.len()) as f64))
            .explanation(lc(
                format!("{} of {total} studs lie inside the span [{:.2}, {:.2}] m, {} outside (first: {first}). Studs outside carry nothing of this span; beside a support they count only for the slab bars over it.", total - outside.len(), origin, c.studs.end_m(), outside.len()),
                format!("{} von {total} Bolzen liegen innerhalb der Stützweite [{}; {}] m, {} außerhalb (erster: {first}). Bolzen außerhalb tragen nichts von diesem Feld; neben einer Stütze zählen sie nur für die Plattenbewehrung darüber.", total - outside.len(), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", origin)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", c.studs.end_m())), outside.len()),
            ))
            .build(),
    );

    let geometry = c.studs.rows.iter().map(|s| (s, cat::stud_detailing_geometry(s.diameter_m, s.height_m, hp, b.sheeting.thickness_m))).max_by(|x, y| x.1 .0.total_cmp(&y.1 .0));
    let (det, rule, governing) = match (geometry, worst_gap) {
        (Some((s, (gu, gr))), Some((g, (su, sr)))) => if su > gu { (su, sr, Some(g.after.clone())) } else { (gu, gr, Some(s.id.clone())) },
        (Some((s, (gu, gr))), None) => (gu, gr, Some(s.id.clone())),
        (None, _) => (0.0, "none", None),
    };
    let mut dt = head(a, format!("en1994.6.6.5.detailing.{}", b.id), "1994-1-1", "6.6.5", governing.as_ref().map_or_else(|| studs_ref(b), |id| stud_ref(b, id, "diameterM")), "Stud detailing rules", "Konstruktionsregeln Kopfbolzen")
        .utilization(dim(det), dim(1.0))
        .explanation(lc(format!("Governing rule: {rule} (utilisation {det:.2})."), format!("Maßgebende Regel: {} (Ausnutzung {}).", semio_s_plugin_norm_compliance::german_number(rule), semio_s_plugin_norm_compliance::german_number(format_args!("{det:.2}")))));
    if governing.is_none() {
        dt = dt.not_applicable(lc("No studs on the beam.", "Keine Bolzen am Träger."));
    }
    if let Some(id) = governing.as_ref().filter(|_| det > 1.0) {
        if let Some(stud) = c.studs.rows.iter().find(|s| &s.id == id) {
            dt = if rule.starts_with("hsc") {
                dt.remedy(Remedy::at_least(stud_ref(b, id, "heightM"), length(stud.height_m), length((hp + 2.0 * stud.diameter_m).max(3.0 * stud.diameter_m) + 0.005), lc("Use longer studs (h_sc ≥ h_p + 2d and ≥ 3d).", "Längere Bolzen verwenden (h_sc ≥ h_p + 2d und ≥ 3d).")))
            } else if rule.starts_with("d >=") {
                dt.remedy(Remedy::at_least(stud_ref(b, id, "diameterM"), length(stud.diameter_m), length(0.016), lc("Use studs of at least 16 mm.", "Bolzen von mindestens 16 mm verwenden.")))
            } else if rule.starts_with("d <=") {
                dt.remedy(Remedy::at_most(stud_ref(b, id, "diameterM"), length(stud.diameter_m), length(0.025), lc("Use studs of at most 25 mm.", "Bolzen von höchstens 25 mm verwenden.")))
            } else if rule.starts_with("t <=") {
                dt.remedy(Remedy::at_most(bref(b, "sheeting.thicknessM"), length(b.sheeting.thickness_m), length(0.00125), lc("Use sheeting of at most 1.25 mm.", "Profilblech von höchstens 1,25 mm verwenden.")))
            } else if let Some(remedy) = worst_gap.and_then(|(g, _)| spacing_remedy(c, &gaps, g, part_1_1::stud_spacing_limits_m(b, g.diameter_m).0, s_max, det)) {
                dt.remedy(remedy)
            } else {
                dt
            };
        }
    }
    r.push(dt.build());

    let p_rd = c.studs.mean_resistance_n();
    let (p1, p2) = c.studs.in_span().next().map_or((0.0, 0.0), |s| (s.p_rd1_n, s.p_rd2_n));
    let ncf = cat::plastic_full(&c.sec, c.fyd, c.ys, c.beff, c.hc, c.fcc).nc_n.max(1.0);
    let nc_req = cat::required_concrete_force(&c.sec, c.fyd, c.ys, c.beff, c.hc, c.fcc, c.uls.m_nm);
    let beyond = c.studs.beyond_supports_n(&c.supports);
    let short_side = beyond.iter().filter(|(_, _, held)| *held > 0.0).max_by(|p, q| ratio(p.1, p.2).total_cmp(&ratio(q.1, q.2)));
    let own = c.studs.governing_transfer_n(nc_req, &c.supports);
    let outer = short_side.filter(|(_, pull, held)| ratio(*pull, *held) > ratio(own.0, own.1));
    let (demand, cap) = outer.map_or(own, |(_, pull, held)| (*pull, *held));
    let span_cap = c.studs.span_capacity_n(&c.supports);
    let (bars_en, bars_de) = if c.supports.largest_n() > 0.0 {
        let (bars, width, pull) = (b.as_hogging_m2_per_m, c.beff_h, c.supports.largest_n() / 1e3);
        let (side_en, side_de) = match outer {
            Some((left, ..)) => (format!("the neighbouring span beyond the {} support governs", if *left { "left" } else { "right" }), format!("maßgebend ist das Nachbarfeld jenseits der {} Stütze", if *left { "linken" } else { "rechten" })),
            None if beyond.iter().any(|(_, _, held)| *held <= 0.0) => ("the neighbouring span needs studs for the same force on the other side of the support, and none are entered there".to_owned(), "das Nachbarfeld braucht auf der anderen Seite der Stütze Bolzen für dieselbe Kraft, dort sind keine eingegeben".to_owned()),
            None => ("the studs entered on the other side of the support carry the same force".to_owned(), "die auf der anderen Seite der Stütze eingegebenen Bolzen tragen dieselbe Kraft".to_owned()),
        };
        (
            format!(" The studs beside a support also carry the slab bars: {:.0} mm²/m over b_eff = {width:.2} m are {:.0} mm² and pull with A_s·f_sd = {pull:.0} kN (6.6.2.2, not compared with the printed standard); {:.0} kN in all; {side_en}.", bars * 1e6, bars * width * 1e6, demand / 1e3),
            format!(" Die Bolzen neben einer Stütze tragen zusätzlich die Plattenbewehrung: {:.0} mm²/m auf b_eff = {} m sind {:.0} mm² und ziehen mit A_s·f_sd = {pull:.0} kN (6.6.2.2, nicht mit der gedruckten Norm verglichen); zusammen {:.0} kN; {side_de}.", bars * 1e6, semio_s_plugin_norm_compliance::german_number(format_args!("{width:.2}")), bars * width * 1e6, demand / 1e3),
        )
    } else if b.has_hogging() {
        (" No slab bars are entered over the support, so their pull on the studs is missing here.".to_owned(), " Über der Stütze ist keine Plattenbewehrung eingegeben, ihr Zug an den Bolzen fehlt daher hier.".to_owned())
    } else {
        (String::new(), String::new())
    };
    let mut unknown = Vec::new();
    if b.has_hogging() && c.supports.largest_n() <= 0.0 {
        unknown.push(inputs::Gap::new("asHoggingM2PerM", "slab bars over the support, which pull on the studs", "Plattenbewehrung über der Stütze, die an den Bolzen zieht"));
    }
    let bars_missing = !unknown.is_empty();
    let across = [inputs::Gap::new("studs", "studs of the neighbouring span beside the support", "Bolzen des Nachbarfelds neben der Stütze")];
    let across_missing = beyond.iter().any(|(_, _, held)| *held <= 0.0);
    let at = |leaf: &str| if leaf == "studs" { studs_ref(b) } else { bref(b, leaf) };
    let kt = c.studs.min_reduction();
    let n_half = c.studs.half_count();
    let p_ref = c.reference_resistance_n().max(1.0);
    let mut stud = head(a, format!("en1994.6.6.3.1.prd.{}", b.id), "1994-1-1", "6.6.3.1", studs_ref(b), "Headed stud resistance P_Rd vs moment-dependent demand", "Tragfähigkeit Kopfbolzen P_Rd gegen momentenabhängige Beanspruchung").ndps(&c.combination)
        .utilization(force(demand), force(cap))
        .explanation(lc(
            format!("N_c,req(M_Ed) = {:.0} kN, {n_half:.1} studs per half span, Σ P_Rd = {:.1} kN (mean P_Rd = {:.1} kN, P_Rd,1 = {:.1}, P_Rd,2 = {:.1}, k_t/k_l = {kt:.2}).{bars_en}", nc_req / 1e3, cap / 1e3, p_rd / 1e3, p1 / 1e3, p2 / 1e3),
            format!("N_c,req(M_Ed) = {:.0} kN, {} Bolzen je halber Stützweite, Σ P_Rd = {} kN (mittleres P_Rd = {} kN, P_Rd,1 = {}, P_Rd,2 = {}, k_t/k_l = {}).{bars_de}", nc_req / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{n_half:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", cap / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", p_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", p1 / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", p2 / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{kt:.2}"))),
        ))
        .sampled(STATIONS, |s| {
            let flow = relative(&c.profile, Effect::Shear, s);
            (ratio(demand, cap) * flow, vec![force(demand * flow), force(cap)])
        });
    if kt <= 0.0 && total > 0 {
        stud = stud.evidence_only(CheckStatus::UnverifiedBasis).explanation(lc("Outside the standard's scope: more than two studs per rib, so no sheeting reduction factor applies and no resistance is known.", "Außerhalb des Anwendungsbereichs der Norm: mehr als zwei Bolzen je Rippe, daher gilt kein Abminderungsbeiwert für das Blech und die Tragfähigkeit ist unbekannt."));
    } else if demand > cap {
        let more = ((demand - cap) / p_ref).ceil() as u32;
        let place = outer.map_or_else(|| c.studs.next_position_beside(&c.supports), |(left, ..)| c.studs.next_position_beyond(&c.supports, *left));
        stud = stud.remedy(c.insert_at(place, format!("Insert the next stud (≥ {more} more per half span needed)."), format!("Nächsten Bolzen einfügen (≥ {more} weitere je halber Stützweite nötig).")));
    }
    let holds = demand <= cap;
    stud = inputs::open(inputs::open(stud, holds && bars_missing, at, &unknown), holds && across_missing, at, &across);
    r.push(stud.build());

    let ductile = total > 0 && c.studs.in_span().all(|s| cat::studs_ductile(s.diameter_m, s.height_m));
    let flow: Box<dyn Fn(f64) -> f64 + '_> = if ductile {
        Box::new(plastic_flow(c, nc_req))
    } else {
        Box::new(elastic_flow(c, nc_req))
    };
    let forces = c.studs.forces(&*flow);
    let governing_force = forces.iter().max_by(|x, y| x.utilisation().total_cmp(&y.utilisation()));
    let l_total = c.profile.total().max(1e-9);
    let mut per = head(a, format!("en1994.6.6.2.perstud.{}", b.id), "1994-1-1", "6.6.2", governing_force.map_or_else(|| studs_ref(b), |g| stud_ref(b, &g.id, "diameterM")), "Longitudinal shear force per headed stud", "Längsschubkraft je Kopfbolzen").ndps(&c.combination);
    per = match governing_force {
        Some(g) if kt > 0.0 => {
            let u = g.utilisation();
            let mut checked = per
                .utilization(force(g.force_n), force(g.resistance_n))
                .explanation(lc(
                    format!("Stud {} at x = {:.2} m carries P_Ed = {:.1} kN against P_Rd = {:.1} kN ({} flow, {} studs, k_t/k_l ≥ {kt:.2}).", names::stud(&g.id), g.x_m, g.force_n / 1e3, g.resistance_n / 1e3, if ductile { "uniform plastic" } else { "elastic" }, forces.len()),
                    format!("Bolzen {} bei x = {} m trägt P_Ed = {} kN gegen P_Rd = {} kN ({} Fluss, {} Bolzen, k_t/k_l ≥ {}).", names::stud(&g.id), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", g.x_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", g.force_n / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", g.resistance_n / 1e3)), if ductile { "gleichmäßig plastischer" } else { "elastischer" }, forces.len(), semio_s_plugin_norm_compliance::german_number(format_args!("{kt:.2}"))),
                ))
                .sampled(STATIONS, |s| {
                    let x = s * l_total;
                    forces.iter().min_by(|p, q| (p.x_m - x).abs().total_cmp(&(q.x_m - x).abs())).map_or((0.0, Vec::new()), |n| (n.utilisation(), vec![force(n.force_n), force(n.resistance_n)]))
                });
            if u > 1.0 {
                let own = c.studs.rows.iter().find(|s| s.id == g.id).filter(|s| s.diameter_m * u.sqrt() <= 0.025);
                checked = match own {
                    Some(s) => checked.remedy(Remedy::at_least(stud_ref(b, &g.id, "diameterM"), length(s.diameter_m), length(s.diameter_m * u.sqrt() * 1.001), lc(format!("Increase the diameter of stud {}.", names::stud(&g.id)), format!("Durchmesser von Bolzen {} erhöhen.", names::stud(&g.id))))),
                    None => checked.remedy(c.insert_remedy(format!("Insert a stud next to stud {}.", names::stud(&g.id)), format!("Einen Bolzen neben Bolzen {} einfügen.", names::stud(&g.id)))),
                };
            }
            checked
        }
        Some(_) => per.evidence_only(CheckStatus::UnverifiedBasis).explanation(lc("Outside the standard's scope: more than two studs per rib, so no sheeting reduction factor applies and no resistance is known.", "Außerhalb des Anwendungsbereichs der Norm: mehr als zwei Bolzen je Rippe, daher gilt kein Abminderungsbeiwert für das Blech und die Tragfähigkeit ist unbekannt.")),
        None => per.not_applicable(lc("No studs inside the span.", "Keine Bolzen innerhalb der Stützweite.")),
    };
    per = inputs::open(per, bars_missing && governing_force.is_some_and(|g| g.utilisation() <= 1.0), at, &unknown);
    r.push(per.build());

    let eta_min = cat::eta_min(c.le, part_1_1::plate_yield_pa(&b.steel, b.steel.tf_m, c.f_y), ductile);
    let ncf = part_1_1::n_cf_n(b, c.beff, c.f_y, a).max(1.0);
    let eta = part_1_1::degree_from_capacity(span_cap, ncf);
    let mut etac = head(a, format!("en1994.6.6.1.2.etamin.{}", b.id), "1994-1-1", "6.6.1.2", studs_ref(b), "Minimum degree of shear connection", "Mindestverdübelungsgrad")
        .minimum(dim(eta), dim(eta_min))
        .explanation(lc(
            format!("η = {eta:.3}, η_min = {eta_min:.3} (L_e = {:.2} m, {} studs by their dimensions, 16 ≤ d ≤ 25 mm and h_sc ≥ 4d; a slip capacity from push-out tests is not entered).", c.le, if ductile { "ductile" } else { "non-ductile" }),
            format!("η = {}, η_min = {} (L_e = {} m, {} Bolzen nach ihren Abmessungen, 16 ≤ d ≤ 25 mm und h_sc ≥ 4d; eine Schlupfkapazität aus Ausdrückversuchen ist nicht eingegeben).", semio_s_plugin_norm_compliance::german_number(format_args!("{eta:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{eta_min:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", c.le)), if ductile { "duktile" } else { "nicht duktile" }),
        ));
    if eta < eta_min {
        let more = ((eta_min * ncf - span_cap) / p_ref).ceil() as u32;
        let place = if c.supports.cantilever { c.studs.next_position_m() } else { c.studs.next_position_beside(&c.supports) };
        etac = etac.remedy(c.insert_at(place, format!("Insert the next stud (≥ {more} more per half span so η ≥ η_min)."), format!("Nächsten Bolzen einfügen (≥ {more} weitere je halber Stützweite, damit η ≥ η_min).")));
    }
    r.push(inputs::open(etac, bars_missing && eta >= eta_min, at, &unknown).build());

    let hf = c.hc;
    let l_crit = (c.le / 2.0).max(1e-6);
    let beside = plastic_flow(c, nc_req);
    let vl = cat::connector_flow(nc_req, l_crit, p_rd).0.max(beside(c.studs.origin_m)).max(beside(c.studs.end_m()));
    let l_surf = 2.0 * hf;
    let (v_ed, v_rd_max, asf_req) = cat::slab_shear(vl, l_surf, hf, b.concrete_f_ck_pa, c.p.gamma_c, c.p.gamma_s, 1.0);
    let u_max = v_ed / v_rd_max.max(1.0);
    let u_as = asf_req / b.transverse_as_m2_per_m.max(1e-12);
    let mut vlc = head(a, format!("en1994.6.6.6.vlrd.{}", b.id), "1994-1-1", "6.6.6", bref(b, "transverseAsM2PerM"), "Longitudinal shear in the slab", "Längsschub in der Gurtplatte").ndps(&c.combination)
        .utilization(if u_max > u_as { stress(v_ed) } else { area(asf_req) }, if u_max > u_as { stress(v_rd_max) } else { area(b.transverse_as_m2_per_m) })
        .explanation(lc(format!("v_Ed = {:.2} MPa (shear flow {:.0} kN/m over 2·h_f), v_Rd,max = {:.2} MPa, A_sf/s_f required {:.0} mm²/m, provided {:.0} mm²/m.", v_ed / 1e6, vl / 1e3, v_rd_max / 1e6, asf_req * 1e6, b.transverse_as_m2_per_m * 1e6), format!("v_Ed = {} MPa (Schubfluss {:.0} kN/m über 2·h_f), v_Rd,max = {} MPa, A_sf/s_f erforderlich {:.0} mm²/m, vorhanden {:.0} mm²/m.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", v_ed / 1e6)), vl / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", v_rd_max / 1e6)), asf_req * 1e6, b.transverse_as_m2_per_m * 1e6)))
        .sampled(STATIONS, |s| {
            let flow = relative(&c.profile, Effect::Shear, s);
            (u_max.max(u_as) * flow, vec![force(vl * flow)])
        });
    if u_as > 1.0 {
        vlc = vlc.remedy(Remedy::at_least(bref(b, "transverseAsM2PerM"), area(b.transverse_as_m2_per_m), area(asf_req * 1.02), lc(format!("Increase transverse reinforcement to ≥ {:.0} mm²/m.", asf_req * 1.02e6), format!("Querbewehrung auf ≥ {:.0} mm²/m erhöhen.", asf_req * 1.02e6))));
    }
    if u_max > 1.0 {
        vlc = vlc.remedy(Remedy::at_least(bref(b, "slabThicknessM"), length(b.slab_thickness_m), length((b.slab_thickness_m * u_max * 1.05).min(0.40)), lc("Increase the slab thickness (concrete strut).", "Plattendicke erhöhen (Druckstrebe).")));
    }
    r.push(inputs::open(vlc, bars_missing && u_max.max(u_as) <= 1.0, at, &unknown).build());
}

fn sagging_interaction(r: &mut CheckReport, c: &BeamCtx, v_pl: f64) {
    let (b, a) = (c.beam, c.annex);
    let plastic = cat::plastic_full(&c.sec, c.fyd, c.ys, c.beff, c.hc, c.fcc);
    let at = |s: f64| {
        c.uls.combinations.iter().fold((0.0, 0.0, plastic.m_nm, 0.0), |best: (f64, f64, f64, f64), pair| {
            let m = pair[0] * relative(&c.profile, Effect::Sagging, s);
            let v = pair[2] * relative(&c.profile, Effect::Shear, s);
            let (m_v, rho) = cat::shear_reduced_sagging_moment(&plastic, &c.sec, c.ys, c.beff, c.hc, c.fcc, c.fyd, v, v_pl);
            if ratio(m, m_v) > ratio(best.0, best.2) { (m, v, m_v, rho) } else { best }
        })
    };
    let worst = (0..=200).map(|k| k as f64 / 200.0).map(|s| { let (m, _, m_v, _) = at(s); ratio(m, m_v) }).fold(0.0, f64::max);
    let rho_max = (0..=200).map(|k| at(k as f64 / 200.0).3).fold(0.0, f64::max);
    let mut vm = head(a, format!("en1994.6.2.2.4.vm-sagging.{}", b.id), "1994-1-1", "6.2.2.4", bref(b, "steel.designation"), "Bending–shear interaction in the sagging region", "Interaktion Biegung–Querkraft im Feldbereich").ndps(&c.combination)
        .utilization(dim(worst), dim(1.0))
        .explanation(lc(
            format!("Largest ρ = {rho_max:.3} along the span for V_pl,Rd = {:.0} kN (web strength reduced by 1 − ρ above V_Ed = ½·V_pl,Rd); M_Ed(x) ≤ M_V,Rd(x) with M_pl,Rd = {:.1} kNm.", v_pl / 1e3, plastic.m_nm / 1e3),
            format!("Größtes ρ = {} entlang des Feldes für V_pl,Rd = {:.0} kN (Stegfestigkeit um 1 − ρ abgemindert ab V_Ed = ½·V_pl,Rd); M_Ed(x) ≤ M_V,Rd(x) mit M_pl,Rd = {} kNm.", semio_s_plugin_norm_compliance::german_number(format_args!("{rho_max:.3}")), v_pl / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", plastic.m_nm / 1e3))),
        ))
        .sampled(STATIONS, |s| {
            let (m, _, m_v, _) = at(s);
            (ratio(m, m_v), vec![moment(m), moment(m_v)])
        });
    if worst > 1.0 {
        let interaction = |t: &CompositeBeam| {
            let sec = part_1_1::isection(&t.steel);
            let (plastic, v_pl) = (cat::plastic_full(&sec, c.fyd, c.ys, c.beff, c.hc, c.fcc), part_1_1::vertical_shear_resistance_n(t, c.f_y, a));
            (0..=200)
                .map(|k| f64::from(k) / 200.0)
                .flat_map(|s| c.uls.combinations.iter().map(move |pair| (pair[0] * relative(&c.profile, Effect::Sagging, s), pair[2] * relative(&c.profile, Effect::Shear, s))))
                .map(|(m, v)| ratio(m, cat::shear_reduced_sagging_moment(&plastic, &sec, c.ys, c.beff, c.hc, c.fcc, c.fyd, v, v_pl).0))
                .fold(0.0, f64::max)
        };
        vm = vm.remedy(section_choice(b, lc("Select a heavier steel section.", "Schwereren Stahlquerschnitt wählen."), interaction));
    }
    r.push(vm.build());
}

/// 🧱️ The joint remedy of a custom section with a thicker web: the thinnest one in whole millimetres, up to the thickness for which the yield strength holds, with which `utilisation` is within its limit, together with the section values of the new plates, because a smaller entered value would keep governing.
fn thicker_web(beam: &CompositeBeam, utilisation: impl Fn(&CompositeBeam) -> f64) -> Vec<Remedy> {
    let thickened = |millimetres: u32| {
        let mut trial = beam.clone();
        trial.steel.tw_m = f64::from(millimetres) / 1e3;
        let [area, modulus, second, shear] = trial.steel.plate_values().map(|(_, entered, plates)| entered.max(plates));
        (trial.steel.a_m2, trial.steel.w_pl_y_m3, trial.steel.i_y_m4, trial.steel.a_v_m2) = (area, modulus, second, shear);
        trial
    };
    let thinnest = (beam.steel.tw_m * 1e3).floor() as u32 + 1;
    let Some(trial) = (thinnest..=(cat::YIELD_THICKNESS_M[0] * 1e3) as u32).map(thickened).find(|trial| utilisation(trial) <= 1.0) else { return Vec::new() };
    let quantity = |leaf: &str| if leaf == "twM" { length } else if leaf.ends_with("M2") { area } else { dim };
    let raised: Vec<(&str, f64, f64)> = beam.steel.leaves().into_iter().zip(trial.steel.leaves()).filter(|((_, before), (_, after))| after > before).map(|((leaf, before), (_, after))| (leaf, before, after)).collect();
    let paths: Vec<String> = raised.iter().map(|(leaf, _, _)| bpath(beam, &format!("steel.{leaf}"))).collect();
    let millimetres = trial.steel.tw_m * 1e3;
    raised
        .into_iter()
        .map(|(leaf, before, after)| {
            let action = lc(format!("Increase the web thickness t_w to {millimetres:.0} mm and enter the section values of the new plates."), format!("Stegdicke t_w auf {millimetres:.0} mm erhöhen und die Querschnittswerte der neuen Bleche eingeben."));
            Remedy { options: paths.clone(), ..Remedy::at_least(bref(beam, &format!("steel.{leaf}")), quantity(leaf)(before), quantity(leaf)(after), action) }
        })
        .collect()
}

fn shear(r: &mut CheckReport, c: &BeamCtx) {
    let (b, a) = (c.beam, c.annex);
    let casting = b.construction == semio_s_artifact_norm_en1994_model::ConstructionMethod::Unpropped && c.uls_c.v_n.abs() > c.uls.v_n.abs();
    let governing = if casting { &c.uls_c } else { &c.uls };
    let v_ed = governing.v_n.abs();
    let v_pl = part_1_1::vertical_shear_resistance_n(b, c.f_y, a);
    let sb = part_1_1::shear_buckling_util(&b.steel, c.f_y);
    let mut v = head(a, format!("en1994.6.2.2.vpl.{}", b.id), "1994-1-1", "6.2.2", bref(b, "steel.twM"), "Vertical shear resistance", "Querkrafttragfähigkeit").ndps(&c.combination)
        .utilization(force(v_ed), force(v_pl))
        .explanation(lc(format!("{}: V_Ed = {:.1} kN, V_pl,a,Rd = {:.1} kN, h_w/t_w utilisation {sb:.2}.", governing.label_en, v_ed / 1e3, v_pl / 1e3), format!("{}: V_Ed = {} kN, V_pl,a,Rd = {} kN, h_w/t_w-Ausnutzung {}.", governing.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_pl / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{sb:.2}")))))
        .sampled(STATIONS, |s| {
            let v = v_ed * relative(&c.profile, Effect::Shear, s);
            (ratio(v, v_pl), vec![force(v), force(v_pl)])
        });
    if v_ed > v_pl || sb > 1.0 {
        let worse = |t: &CompositeBeam| ratio(v_ed, part_1_1::vertical_shear_resistance_n(t, c.f_y, a)).max(part_1_1::shear_buckling_util(&t.steel, c.f_y));
        let section = section_choice(b, lc("Select a catalogue section whose web covers V_Ed.", "Katalogquerschnitt wählen, dessen Steg V_Ed deckt."), worse);
        if let Some(rem) = (!section.applicable && v_ed > v_pl).then(|| load_fix(b, v_pl / v_ed.max(1.0) * 0.98, "Reduce the area load so V_Ed ≤ V_pl,Rd.", "Flächenlast senken, damit V_Ed ≤ V_pl,Rd.")).flatten() {
            v = v.remedy(rem);
        }
        v = v.remedy(section);
        if SteelSection::from_catalogue(&b.steel.designation).is_none() {
            v = thicker_web(b, worse).into_iter().fold(v, CheckBuilder::remedy);
        }
    }
    r.push(v.build());
    sagging_interaction(r, c, v_pl);

    if b.has_hogging() {
        let as_total = b.as_hogging_m2_per_m * c.beff_h;
        let fsd = cat::constants::REBAR_FSK / c.p.gamma_s;
        let (m_rd, _) = cat::plastic_hogging(&c.sec, c.fyd, c.ys, as_total, fsd, cat::constants::HOGGING_REBAR_DEPTH_M);
        let reduced = |v: f64| cat::shear_reduced_hogging_moment(m_rd, &c.sec, c.ys, c.fyd, as_total, fsd, cat::constants::HOGGING_REBAR_DEPTH_M, v, v_pl);
        let (m_hog, v_ed, m_v, rho) = c.uls.combinations.iter().fold((0.0, 0.0, m_rd, 0.0), |best: (f64, f64, f64, f64), pair| {
            let (m_v, rho) = reduced(pair[2]);
            if ratio(pair[1], m_v) > ratio(best.0, best.2) { (pair[1], pair[2], m_v, rho) } else { best }
        });
        let mut vm = head(a, format!("en1994.6.2.2.4.vm.{}", b.id), "1994-1-1", "6.2.2.4", bref(b, "asHoggingM2PerM"), "Bending–shear interaction at the support", "Interaktion Biegung–Querkraft am Auflager").ndps(&c.combination)
            .utilization(moment(m_hog), moment(m_v))
            .explanation(lc(format!("ρ = {rho:.3} for V_Ed = {:.0} kN of V_pl,Rd = {:.0} kN; M_V,Rd = {:.1} kNm.", v_ed / 1e3, v_pl / 1e3, m_v / 1e3), format!("ρ = {} für V_Ed = {:.0} kN von V_pl,Rd = {:.0} kN; M_V,Rd = {} kNm.", semio_s_plugin_norm_compliance::german_number(format_args!("{rho:.3}")), v_ed / 1e3, v_pl / 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_v / 1e3)))));
        if m_hog > m_v {
            vm = vm.remedy(Remedy::at_least(bref(b, "asHoggingM2PerM"), area(b.as_hogging_m2_per_m), area(b.as_hogging_m2_per_m * (m_hog / m_v.max(1.0)).max(1.05) * 1.5), lc("Increase the hogging reinforcement.", "Stützbewehrung erhöhen.")));
            if let Some(rem) = load_fix(b, m_v / m_hog.max(1.0) * 0.95, "Reduce the load.", "Last reduzieren.") {
                vm = vm.remedy(rem);
            }
        }
        r.push(vm.build());
    }
}

/// 🦋️ C-23 lateral-torsional buckling of continuous girders and C-51 of bridge girders as inverted U-frames (EN 1994-2 6.4).
fn ltb(r: &mut CheckReport, c: &BeamCtx) {
    let (b, a) = (c.beam, c.annex);
    let construction = b.construction == semio_s_artifact_norm_en1994_model::ConstructionMethod::Unpropped && c.construction_moment_nm() > 1.0;
    let hogging = c.uls.m_hog_nm > 1.0;
    if !(construction || hogging) {
        r.push(head(a, format!("en1994.6.4.ltb.{}", b.id), "1994-1-1", "6.4", bref(b, "construction"), "Lateral-torsional buckling", "Biegedrillknicken").not_applicable(lc("§6.4 not applicable: propped construction without hogging demand.", "§6.4 nicht anwendbar: mit Hilfsstützen ohne Stützmoment.")).build());
        return;
    }
    let use_construction = construction && (!hogging || ratio(c.construction_moment_nm(), part_1_1::ltb_moment_resistance_nm(b, c.f_y, a)) >= ratio(c.uls.m_hog_nm, part_1_1::ltb_hogging(b, c.f_y, a).3));
    let (m_ed, leaf, en, de) = if use_construction { (c.construction_moment_nm(), "construction", "construction stage (steel alone, M_cr bare)", "Herstellung (nur Stahl, M_cr ohne Platte)") } else { (c.uls.m_hog_nm, "support", "hogging region (inverted U-frame M_cr)", "Stützbereich (umgekehrter U-Rahmen M_cr)") };
    let resist = |t: &CompositeBeam| if use_construction { part_1_1::ltb_moment_resistance_nm(t, c.f_y, a) } else { part_1_1::ltb_hogging(t, c.f_y, a).3 };
    let m_b = resist(b);
    let (mcr, lam, chi) = if use_construction {
        let mcr = cat::mcr_bare(&c.sec, b.ltb_length_m.max(0.05));
        let (l, x) = cat::chi_lt(part_1_1::ltb_modulus_m3(b, c.f_y) * c.f_y, mcr, c.sec.h / c.sec.b, part_1_1::is_welded(b));
        (mcr, l, x)
    } else {
        let h = part_1_1::ltb_hogging(b, c.f_y, a);
        (h.0, h.1, h.2)
    };
    let mut l = head(a, format!("en1994.6.4.ltb.{}", b.id), "1994-1-1", "6.4", bref(b, leaf), "Lateral-torsional buckling", "Biegedrillknicken").ndps(&c.combination)
        .utilization(moment(m_ed), moment(m_b))
        .explanation(lc(format!("LTB {en}: M_Ed = {:.1} kNm, M_cr = {:.1} kNm, λ_LT = {lam:.2}, χ_LT = {chi:.2}, M_b,Rd = {:.1} kNm.", m_ed / 1e3, mcr / 1e3, m_b / 1e3), format!("BDK {de}: M_Ed = {} kNm, M_cr = {} kNm, λ_LT = {}, χ_LT = {}, M_b,Rd = {} kNm.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", mcr / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{lam:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{chi:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_b / 1e3)))))
        .sampled(STATIONS, |s| {
            let effect = if use_construction && c.uls_c.m_nm.max(c.uls_c.m_rev_nm) >= c.uls_c.m_hog_nm.max(c.uls_c.m_hog_rev_nm) { Effect::Sagging } else { Effect::Hogging };
            let m = m_ed * relative(&c.profile, effect, s);
            (ratio(m, m_b), vec![moment(m), moment(m_b)])
        });
    if m_ed > m_b {
        let mut short = b.clone();
        short.ltb_length_m = 0.05;
        if resist(&short) >= m_ed {
            let (mut lo, mut hi) = (0.05_f64, b.ltb_length_m.max(0.05));
            for _ in 0..40 {
                let mid = 0.5 * (lo + hi);
                let mut t = b.clone();
                t.ltb_length_m = mid;
                if resist(&t) >= m_ed { lo = mid } else { hi = mid }
            }
            l = l.remedy(Remedy::at_most(bref(b, "ltbLengthM"), length(b.ltb_length_m), length(lo), lc("Reduce the LTB length (add restraints).", "Biegedrillknicklänge verkürzen (Aussteifungen).")));
        } else {
            l = l.remedy(section_choice(b, lc("Select a heavier steel section so M_b,Rd ≥ M_Ed.", "Schwereren Stahlquerschnitt wählen, damit M_b,Rd ≥ M_Ed."), |t| ratio(m_ed, resist(t))));
            if let Some(rem) = load_fix(b, m_b / m_ed.max(1.0) * 0.98, "Reduce the governing area load so LTB M_Ed ≤ M_b,Rd.", "Maßgebende Flächenlast absenken, damit M_Ed ≤ M_b,Rd.") {
                l = l.remedy(rem);
            }
        }
    }
    r.push(l.build());
}

fn sls_stress(r: &mut CheckReport, c: &BeamCtx) {
    let (b, a) = (c.beam, c.annex);
    let (span, support, spacing) = (b.span_m, b.support, b.spacing_m);
    let n0 = cat::modular_ratio(b.concrete_e_cm_pa, 0.0, 0.0);
    let nl = cat::modular_ratio(b.concrete_e_cm_pa, cat::constants::PSI_L_PERMANENT, cat::constants::CREEP_PHI);
    let perm: Vec<CharacteristicAction> = b.actions.iter().filter(|x| x.kind == semio_s_artifact_norm_en1994_model::ActionKind::Permanent).cloned().collect();
    let m_g = part_en1990::stage_effects(&perm, span, b.adjacent_span_m, support, spacing, semio_s_artifact_norm_en1994_model::ActionStage::Composite, a, c.reliability_class, "sls_char").m_nm;
    let m_q = (c.sls_char.m_nm - m_g).max(0.0);
    let m_a = if b.construction == semio_s_artifact_norm_en1994_model::ConstructionMethod::Unpropped { part_en1990::stage_effects(&b.actions, span, b.adjacent_span_m, support, spacing, semio_s_artifact_norm_en1994_model::ActionStage::Construction, a, c.reliability_class, "sls_char").m_nm } else { 0.0 };
    let (sa_t, sa_b) = cat::steel_stresses(&c.sec, m_a);
    let el_l = cat::transformed(&c.sec, c.ys, c.beff, c.hc, nl);
    let el_0 = cat::transformed(&c.sec, c.ys, c.beff, c.hc, n0);
    let (cg, tg, bg) = cat::composite_stresses(&el_l, &c.sec, c.ys, nl, m_g);
    let (cq, tq, bq) = cat::composite_stresses(&el_0, &c.sec, c.ys, n0, m_q);
    let m_up = c.sls_char.m_rev_nm.max(c.sls_char.m_hog_rev_nm);
    let sigma_up = m_up / c.sec.w_el();
    let (up_en, up_de) = if m_up > 1.0 {
        (format!(" Net uplift: M = {:.1} kNm on the steel section alone, {:.1} MPa.", m_up / 1e3, sigma_up / 1e6), format!(" Abhebende Belastung: M = {} kNm auf das Stahlprofil allein, {} MPa.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_up / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma_up / 1e6))))
    } else {
        (String::new(), String::new())
    };
    let m_over = c.sls_char.m_hog_nm;
    let sigma_over = if b.has_hogging() {
        let el = cat::cracked(&c.sec, c.ys, b.as_hogging_m2_per_m * c.beff_h, cat::constants::HOGGING_REBAR_DEPTH_M);
        let m_cast = if b.construction == semio_s_artifact_norm_en1994_model::ConstructionMethod::Unpropped { part_en1990::stage_effects(&b.actions, span, b.adjacent_span_m, support, spacing, semio_s_artifact_norm_en1994_model::ActionStage::Construction, a, c.reliability_class, "sls_char").m_hog_nm } else { 0.0 };
        m_over * (c.ys + c.sec.h - el.y_na).max(el.y_na - c.ys) / el.i + m_cast / c.sec.w_el()
    } else {
        0.0
    };
    let (over_en, over_de) = if b.has_hogging() {
        (format!(" Over the support M = {:.1} kNm on the cracked section, {:.1} MPa.", m_over / 1e3, sigma_over / 1e6), format!(" Über der Stütze M = {} kNm am gerissenen Querschnitt, {} MPa.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_over / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma_over / 1e6))))
    } else {
        (String::new(), String::new())
    };
    let sigma_s = (sa_t + tg + tq).abs().max((sa_b + bg + bq).abs()).max(sigma_up).max(sigma_over);
    let sigma_c = (cg + cq).max(0.0);
    let u_s = sigma_s / c.f_y;
    let u_c = sigma_c / (0.6 * b.concrete_f_ck_pa);
    let (computed, limit) = if u_s >= u_c { (sigma_s, c.f_y) } else { (sigma_c, 0.6 * b.concrete_f_ck_pa) };
    let mut s = head(a, format!("en1994.7.2.2.stress.{}", b.id), "1994-1-1", "7.2.2", bref(b, "actions"), "SLS characteristic stress limitation (staged)", "GZG charakteristische Spannungsbegrenzung (phasenweise)").ndps(&c.combination)
        .utilization(stress(computed), stress(limit))
        .explanation(lc(format!("{}: M_a = {:.1}, M_G = {:.1}, M_Q = {:.1} kNm; σ_a = {:.1} MPa ≤ f_y = {:.0} MPa, σ_c = {:.1} MPa ≤ 0.6 f_ck = {:.1} MPa.{up_en}{over_en}", c.sls_char.label_en, m_a / 1e3, m_g / 1e3, m_q / 1e3, sigma_s / 1e6, c.f_y / 1e6, sigma_c / 1e6, 0.6 * b.concrete_f_ck_pa / 1e6), format!("{}: M_a = {}, M_G = {}, M_Q = {} kNm; σ_a = {} MPa ≤ f_y = {:.0} MPa, σ_c = {} MPa ≤ 0,6 f_ck = {} MPa.{up_de}{over_de}", c.sls_char.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_a / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_g / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_q / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma_s / 1e6)), c.f_y / 1e6, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma_c / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", 0.6 * b.concrete_f_ck_pa / 1e6)))));
    if computed > limit {
        if let Some(rem) = load_fix(b, limit / computed.max(1.0) * 0.98, "Reduce the area load so the SLS stresses stay within the limits.", "Flächenlast senken, damit die GZG-Spannungen eingehalten werden.") {
            s = s.remedy(rem);
        }
        s = s.remedy(Remedy::at_most(bref(b, "spanM"), length(b.span_m), length(b.span_m * (limit / computed.max(1.0)).sqrt() * 0.98), lc("Shorten the span.", "Spannweite verkürzen.")));
    }
    r.push(s.build());
}

fn governing(effects: &part_en1990::DesignEffects, position: cat::SpanPosition) -> f64 {
    if position == cat::SpanPosition::Cantilever { effects.m_hog_nm.abs() } else { effects.m_nm }
}

/// ⬆️ The moment against the usual direction at the governing section of a span.
fn reversed(effects: &part_en1990::DesignEffects, position: cat::SpanPosition) -> f64 {
    if position == cat::SpanPosition::Cantilever { effects.m_hog_rev_nm } else { effects.m_rev_nm }
}

fn unit_moment(kind: semio_s_artifact_norm_en1994_model::ActionKind, b: &CompositeBeam) -> f64 {
    let action = CharacteristicAction { q_area_pa: 1.0, ..CharacteristicAction::point_force("", semio_s_artifact_norm_en1994_model::ActionStage::Composite, kind, "", 0.0) };
    let (m_span, m_hog, _, _) = part_en1990::action_internals(&action, b.span_m, b.adjacent_span_m, b.support, 1.0);
    if cat::span_position(b.support) == cat::SpanPosition::Cantilever { m_hog.abs().max(1e-9) } else { m_span.max(1e-9) }
}

fn stiffness(c: &BeamCtx, i_uncracked: f64) -> cat::continuous::Stiffness {
    let ei1 = cat::constants::E_A * i_uncracked;
    let as_total = c.beam.as_hogging_m2_per_m * c.beff_h;
    let ei2 = cat::constants::E_A * cat::cracked(&c.sec, c.ys, as_total, cat::constants::HOGGING_REBAR_DEPTH_M).i;
    cat::continuous::Stiffness { ei1, ei2: ei2.min(ei1), cracked_fraction: c.beam.cracked_length_fraction.clamp(0.0, 0.5) }
}

fn deflection(r: &mut CheckReport, c: &BeamCtx) {
    let (b, a) = (c.beam, c.annex);
    let position = cat::span_position(b.support);
    let cantilever = position == cat::SpanPosition::Cantilever;
    let (span, support, spacing, neighbour) = (b.span_m, b.support, b.spacing_m, b.neighbour_span_m());
    let n0 = cat::modular_ratio(b.concrete_e_cm_pa, 0.0, 0.0);
    let nl = cat::modular_ratio(b.concrete_e_cm_pa, cat::constants::PSI_L_PERMANENT, cat::constants::CREEP_PHI);
    let ns = cat::modular_ratio(b.concrete_e_cm_pa, cat::constants::PSI_L_SHRINKAGE, cat::constants::CREEP_PHI);
    let perm: Vec<CharacteristicAction> = b.actions.iter().filter(|x| x.kind == semio_s_artifact_norm_en1994_model::ActionKind::Permanent).cloned().collect();
    let m_g = governing(&part_en1990::stage_effects(&perm, span, b.adjacent_span_m, support, spacing, semio_s_artifact_norm_en1994_model::ActionStage::Composite, a, c.reliability_class, "sls_char"), position);
    let g = m_g / unit_moment(semio_s_artifact_norm_en1994_model::ActionKind::Permanent, b);
    let q = (governing(&c.sls_freq, position) - m_g).max(0.0) / unit_moment(semio_s_artifact_norm_en1994_model::ActionKind::Imposed, b);
    let i_l = cat::transformed(&c.sec, c.ys, c.beff, c.hc, nl).i;
    let i_0 = cat::transformed(&c.sec, c.ys, c.beff, c.hc, n0).i;
    let defl = |load: f64, pattern: cat::continuous::Pattern, stiff: cat::continuous::Stiffness| cat::continuous::span_deflection_m(position, span, neighbour, load, pattern, stiff);
    let d_perm = defl(g, cat::continuous::Pattern::AllSpans, stiffness(c, i_l));
    let d_var = defl(q, cat::continuous::Pattern::OwnSpan, stiffness(c, i_0));
    let moving: Vec<CharacteristicAction> = b.actions.iter().filter(|x| x.kind != semio_s_artifact_norm_en1994_model::ActionKind::Permanent).cloned().collect();
    let lifting = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_en1990::stage_effects(&moving, span, b.adjacent_span_m, support, spacing, semio_s_artifact_norm_en1994_model::ActionStage::Composite, a, c.reliability_class, "sls_freq")).0;
    let d_up = defl(reversed(&lifting, position) / unit_moment(semio_s_artifact_norm_en1994_model::ActionKind::Imposed, b), cat::continuous::Pattern::OwnSpan, cat::continuous::Stiffness::uniform(stiffness(c, i_0).ei2)).abs();
    let d_c = if b.construction == semio_s_artifact_norm_en1994_model::ConstructionMethod::Unpropped {
        let qc = governing(&part_en1990::stage_effects(&b.actions, span, b.adjacent_span_m, support, spacing, semio_s_artifact_norm_en1994_model::ActionStage::Construction, a, c.reliability_class, "sls_char"), position) / unit_moment(semio_s_artifact_norm_en1994_model::ActionKind::Permanent, b);
        defl(qc, cat::continuous::Pattern::AllSpans, cat::continuous::Stiffness::uniform(cat::constants::E_A * c.sec.i_y))
    } else {
        0.0
    };
    let d_sh = if position == cat::SpanPosition::Simple {
        let es = cat::transformed(&c.sec, c.ys, c.beff, c.hc, ns);
        cat::deflection_shrinkage(span, cat::constants::SHRINKAGE_STRAIN, c.beff, c.hc, ns, (es.y_na - c.hc / 2.0).max(0.0), es.i)
    } else {
        0.0
    };
    let lifted = (d_c + d_perm - d_up).abs() > (d_c + d_perm + d_var + d_sh).abs();
    let (d_q, d_s) = if lifted { (0.0 - d_up, 0.0) } else { (d_var, d_sh) };
    let total = d_c + d_perm + d_q + d_s;
    let upward = |governs: bool| if governs && d_up <= 0.0 { (" The variable loads would relieve the span and are left out.", " Die veränderlichen Lasten würden das Feld entlasten und bleiben außer Ansatz.") } else if governs { (" The uplift governs; the slab is then in tension, so δ_Q rests on the cracked section.", " Die abhebende Last ist maßgebend; die Platte wird dann gezogen, daher gilt für δ_Q der gerissene Querschnitt.") } else { ("", "") };
    let (up_en, up_de) = upward(lifted);
    let reference = if cantilever { 2.0 * span } else { span };
    let lim = part_1_1::deflection_limit_m(reference, a);
    let div = part_1_1::deflection_span_divisor(a);
    let cracked_note = if b.has_hogging() && b.cracked_length_fraction > 1e-9 { format!(", EI₂ over {:.0} % of the span at the internal supports", b.cracked_length_fraction * 100.0) } else { String::new() };
    let cracked_note_de = if b.has_hogging() && b.cracked_length_fraction > 1e-9 { format!(", EI₂ auf {:.0} % der Stützweite an den Innenstützen", b.cracked_length_fraction * 100.0) } else { String::new() };
    let mut d = head(a, format!("en1994.7.3.1.deflection.{}", b.id), "1994-1-1", "7.3.1", bref(b, "actions"), "SLS deflection with creep and shrinkage", "Durchbiegung GZG mit Kriechen und Schwinden").ndps(&c.combination)
        .utilization(length(total.abs()), length(lim))
        .explanation(lc(format!("δ = δ_construction {:.1} + δ_G(n_L) {:.1} + δ_Q(n_0) {:.1} + δ_shrinkage {:.1} = {:.1} mm, |δ| ≤ {}/{div:.0} = {:.1} mm (three-moment statics of the {}{cracked_note}).{up_en}", d_c * 1e3, d_perm * 1e3, d_q * 1e3, d_s * 1e3, total * 1e3, if cantilever { "2L" } else { "L" }, lim * 1e3, b.support.as_str().replace('_', " ")), format!("δ = δ_Bauzustand {} + δ_G(n_L) {} + δ_Q(n_0) {} + δ_Schwinden {} = {} mm, |δ| ≤ {}/{div:.0} = {} mm (Dreimomentengleichung, {}{cracked_note_de}).{up_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", d_c * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", d_perm * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", d_q * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", d_s * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", total * 1e3)), if cantilever { "2L" } else { "L" }, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lim * 1e3)), semio_s_artifact_norm_en1994_checks::german::support(b.support))));
    if total.abs() > lim {
        let ratio = (lim / total.abs().max(1e-12)).clamp(0.0, 1.0);
        d = d.remedy(Remedy::at_most(bref(b, "spanM"), length(b.span_m), length(b.span_m * ratio.powf(0.25) * 0.95), lc(format!("Reduce the span so δ ≤ L/{div:.0}."), format!("Spannweite reduzieren, damit δ ≤ L/{div:.0}."))));
        if let Some(rem) = load_fix(b, ratio * 0.5, "Reduce the imposed load.", "Nutzlast reduzieren.") {
            d = d.remedy(rem);
        }
    }
    r.push(d.build());

    let div_q = cat::registry_rows::number(cat::registry_rows::VARIABLE_DEFLECTION);
    let lim_q = reference / div_q;
    let (d_var, (up_en, up_de)) = if d_up > d_var.abs() { (-d_up, upward(true)) } else { (d_var, upward(false)) };
    let mut dv = head(a, format!("en1994.7.3.1.deflection-variable.{}", b.id), "1994-1-1", "7.3.1", bref(b, "actions"), "SLS deflection from variable actions", "Durchbiegung GZG aus veränderlichen Einwirkungen").ndps(&c.combination)
        .utilization(length(d_var.abs()), length(lim_q))
        .explanation(lc(format!("δ_Q = {:.1} mm ≤ L/{div_q:.0} = {:.1} mm.{up_en}", d_var.abs() * 1e3, lim_q * 1e3), format!("δ_Q = {} mm ≤ L/{div_q:.0} = {} mm.{up_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", d_var.abs() * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lim_q * 1e3)))));
    if d_var.abs() > lim_q {
        dv = dv.remedy(Remedy::at_most(bref(b, "spanM"), length(b.span_m), length(b.span_m * (lim_q / d_var.abs().max(1e-12)).powf(0.25) * 0.95), lc("Reduce the span.", "Spannweite reduzieren.")));
    }
    r.push(dv.build());
}

struct Crack {
    util: f64,
    as_min_per_m: f64,
    cracking_pa: f64,
    sigma_s: f64,
    s_allow: Option<f64>,
    w_k: f64,
}

/// 🔬️ Crack control of one reinforcement layout; a limit below the smallest crack width of the bar spacing table is compared with the computed crack width as well.
fn crack_eval(c: &BeamCtx, as_per_m: f64, bar_spacing: f64) -> Crack {
    let b = c.beam;
    let n0 = cat::modular_ratio(b.concrete_e_cm_pa, 0.0, 0.0);
    let fct = cat::fctm_pa(b.concrete_f_ck_pa);
    let el0 = cat::transformed(&c.sec, c.ys, c.beff_h, c.hc, n0);
    let z0 = (el0.y_na - c.hc / 2.0).max(1e-3);
    let act = c.beff_h * c.hc;
    let tabulated = cat::tabulated_crack_width_m();
    let cracking = if b.has_hogging() { cat::crack_width::cracking_stress_pa(cat::crack_width::bar_diameter_m(as_per_m, bar_spacing), b.wk_limit_m, fct).min(cat::constants::REBAR_FSK) } else { cat::constants::REBAR_FSK };
    let as_min_per_m = cat::as_min_m2(fct, act, c.hc, z0, cracking) / c.beff_h.max(1e-9);
    let m_hog = c.sls_qp.m_hog_nm.abs();
    let (sigma_s, s_allow, w_k) = if m_hog > 1.0 {
        let state = cat::crack_width::hogging(&c.sec, c.ys, c.hc, c.beff_h, as_per_m, b.concrete_f_ck_pa);
        let s0 = state.sigma_per_nm * m_hog;
        let s = s0 + state.delta_sigma_pa;
        (s, cat::max_bar_spacing_m(s, b.wk_limit_m.max(tabulated)), cat::crack_width::crack_width_m(s0, as_per_m, bar_spacing, c.hc, b.concrete_f_ck_pa, b.concrete_e_cm_pa))
    } else {
        (0.0, cat::max_bar_spacing_m(0.0, b.wk_limit_m.max(tabulated)), 0.0)
    };
    let u_min = as_min_per_m / as_per_m.max(1e-12);
    let u_sig = sigma_s / cat::constants::rebar_stress_limit_pa();
    let u_s = s_allow.map(|s| bar_spacing / s.max(1e-6)).unwrap_or(10.0);
    let u_w = if b.wk_limit_m < tabulated { w_k / b.wk_limit_m.max(1e-9) } else { 0.0 };
    Crack { util: u_min.max(u_sig).max(u_s).max(u_w), as_min_per_m, cracking_pa: cracking, sigma_s, s_allow, w_k }
}

fn crack(r: &mut CheckReport, c: &BeamCtx) {
    let (b, a) = (c.beam, c.annex);
    let ev = crack_eval(c, b.as_hogging_m2_per_m, b.bar_spacing_m);
    let mut ck = head(a, format!("en1994.7.4.crack.{}", b.id), "1994-1-1", "7.4", bref(b, "asHoggingM2PerM"), "SLS crack control and minimum reinforcement", "GZG Rissbreitenbegrenzung und Mindestbewehrung").ndps(&c.combination)
        .utilization(dim(ev.util), dim(1.0))
        .explanation(lc(
            format!("{}: A_s,min = {:.0} mm²/m at {:.0} MPa right after cracking, provided {:.0}; σ_s = {:.0} MPa, w_k = {:.3} mm (EN 1992-1-1 7.3.4), s_max = {} mm, bar s = {:.0} mm.", c.sls_qp.label_en, ev.as_min_per_m * 1e6, ev.cracking_pa / 1e6, b.as_hogging_m2_per_m * 1e6, ev.sigma_s / 1e6, ev.w_k * 1e3, ev.s_allow.map(|s| format!("{:.0}", s * 1e3)).unwrap_or_else(|| "n/a".into()), b.bar_spacing_m * 1e3),
            format!("{}: A_s,min = {:.0} mm²/m bei {:.0} MPa direkt nach der Rissbildung, vorhanden {:.0}; σ_s = {:.0} MPa, w_k = {} mm (EN 1992-1-1 7.3.4), s_max = {} mm, Stababstand = {:.0} mm.", c.sls_qp.label_de, ev.as_min_per_m * 1e6, ev.cracking_pa / 1e6, b.as_hogging_m2_per_m * 1e6, ev.sigma_s / 1e6, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", ev.w_k * 1e3)), ev.s_allow.map(|s| format!("{:.0}", s * 1e3)).unwrap_or_else(|| "–".into()), b.bar_spacing_m * 1e3),
        ));
    if ev.util > 1.0 {
        let feasible = |as_m: f64, s: f64| crack_eval(c, as_m, s).util <= 0.99;
        let mut as_fix = None;
        if feasible(0.05, b.bar_spacing_m) {
            let (mut lo, mut hi) = (b.as_hogging_m2_per_m, 0.05);
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                if feasible(mid, b.bar_spacing_m) { hi = mid } else { lo = mid }
            }
            as_fix = Some(hi);
        }
        let mut s_fix = None;
        let s_cand = (b.bar_spacing_m * 0.5).max(0.05);
        if feasible(b.as_hogging_m2_per_m, s_cand) {
            let (mut lo, mut hi) = (s_cand, b.bar_spacing_m);
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                if feasible(b.as_hogging_m2_per_m, mid) { lo = mid } else { hi = mid }
            }
            s_fix = Some(lo);
        }
        if let Some(as_req) = as_fix {
            ck = ck.remedy(Remedy::at_least(bref(b, "asHoggingM2PerM"), area(b.as_hogging_m2_per_m), area(as_req), lc(format!("Provide ≥ {:.0} mm²/m hogging reinforcement.", as_req * 1e6), format!("≥ {:.0} mm²/m Stützbewehrung vorsehen.", as_req * 1e6))));
        }
        if let Some(s_req) = s_fix {
            ck = ck.remedy(Remedy::at_most(bref(b, "barSpacingM"), length(b.bar_spacing_m), length(s_req), lc(format!("Reduce the bar spacing to ≤ {:.0} mm.", s_req * 1e3), format!("Stababstand auf ≤ {:.0} mm verringern.", s_req * 1e3))));
        }
        if as_fix.is_none() && s_fix.is_none() {
            let spacing = (1..=(b.bar_spacing_m / 0.025).floor() as u32).rev().map(|n| 0.025 * f64::from(n)).find(|s| feasible(0.05, *s));
            if let Some(s_req) = spacing {
                let (mut lo, mut hi) = (b.as_hogging_m2_per_m, 0.05);
                for _ in 0..60 {
                    let mid = 0.5 * (lo + hi);
                    if feasible(mid, s_req) { hi = mid } else { lo = mid }
                }
                let joint = vec![bpath(b, "asHoggingM2PerM"), bpath(b, "barSpacingM")];
                let mut reinforce = Remedy::at_least(bref(b, "asHoggingM2PerM"), area(b.as_hogging_m2_per_m), area(hi), lc(format!("Provide ≥ {:.0} mm²/m hogging reinforcement together with the smaller bar spacing.", hi * 1e6), format!("≥ {:.0} mm²/m Stützbewehrung zusammen mit dem kleineren Stababstand vorsehen.", hi * 1e6)));
                let mut closer = Remedy::at_most(bref(b, "barSpacingM"), length(b.bar_spacing_m), length(s_req), lc(format!("Reduce the bar spacing to ≤ {:.0} mm together with the added reinforcement.", s_req * 1e3), format!("Stababstand zusammen mit der zusätzlichen Bewehrung auf ≤ {:.0} mm verringern.", s_req * 1e3)));
                reinforce.options = joint.clone();
                closer.options = joint;
                ck = ck.remedy(reinforce).remedy(closer);
            } else {
                ck = ck.remedy(Remedy::advisory(bref(b, "asHoggingM2PerM"), lc("No hogging reinforcement and bar spacing satisfies the crack limit: revise the section.", "Keine Stützbewehrung mit Stababstand erfüllt die Rissgrenze: den Querschnitt überarbeiten.")));
            }
        }
    }
    r.push(ck.build());
}

/// 🧵 C-43 tension stiffening of the hogging zone (EN 1994-1-1, 7.4.3; EN 1994-2, 6.8.5.4): the bar stress σ_s = σ_s,0 + Δσ_s with σ_s,0 from the characteristic hogging moment of the span envelope on the cracked section and Δσ_s = f_ctm·k/(α_st·ρ_s), limited to 0.8·f_sk (7.2.2); unverified k and f_sk (`ndp.en1994.2.rebar-fatigue-range`).
fn tension_stiffening(r: &mut CheckReport, c: &BeamCtx) {
    let (b, a) = (c.beam, c.annex);
    let m_hog = c.sls_char.m_hog_nm.abs();
    if !b.has_hogging() || m_hog <= 1.0 || b.as_hogging_m2_per_m <= 1e-12 {
        return;
    }
    let st = cat::crack_width::hogging(&c.sec, c.ys, c.hc, c.beff_h, b.as_hogging_m2_per_m, b.concrete_f_ck_pa);
    let s0 = st.sigma_per_nm * m_hog;
    let sigma = s0 + st.delta_sigma_pa;
    let lim = cat::constants::rebar_stress_limit_pa();
    let share = lim / cat::constants::REBAR_FSK;
    let rho_s = b.as_hogging_m2_per_m * c.beff_h / (c.beff_h * c.hc).max(1e-9);
    let mut ts = head(a, format!("en1994.7.4.3.tension-stiffening.{}", b.id), "1994-1-1", "7.4.3", bref(b, "asHoggingM2PerM"), "Reinforcement stress with tension stiffening in the hogging zone", "Bewehrungsspannung mit Zugversteifung im Stützbereich").ndps(&c.combination)
        .utilization(dim(sigma / lim), dim(1.0))
        .explanation(lc(
            format!("{}: M_hog = {:.1} kNm (span envelope), σ_s,0 = {:.1} MPa on the cracked section, Δσ_s = {:.1} MPa (ρ_s = {:.2} %), σ_s = {:.1} MPa ≤ {share:.1}·f_sk = {:.0} MPa; unverified: ndp.en1994.2.rebar-fatigue-range.", c.sls_char.label_en, m_hog / 1e3, s0 / 1e6, st.delta_sigma_pa / 1e6, rho_s * 100.0, sigma / 1e6, lim / 1e6),
            format!("{}: M_Stütz = {} kNm (Feldumhüllende), σ_s,0 = {} MPa am gerissenen Querschnitt, Δσ_s = {} MPa (ρ_s = {} %), σ_s = {} MPa ≤ {}·f_sk = {:.0} MPa; ungeprüft: ndp.en1994.2.rebar-fatigue-range.", c.sls_char.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_hog / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s0 / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", st.delta_sigma_pa / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", rho_s * 100.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{share:.1}")), lim / 1e6),
        ));
    if sigma > lim {
        let req = b.as_hogging_m2_per_m * (sigma / lim) * 1.05;
        ts = ts.remedy(Remedy::at_least(bref(b, "asHoggingM2PerM"), area(b.as_hogging_m2_per_m), area(req), lc(format!("Provide ≥ {:.0} mm²/m hogging reinforcement.", req * 1e6), format!("≥ {:.0} mm²/m Stützbewehrung vorsehen.", req * 1e6))));
    }
    r.push(ts.ndps(&["ndp.en1994.2.rebar-fatigue-range"]).build());
}

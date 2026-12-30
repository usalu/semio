//! 🧱️ Slenderness, prestress and ductility checks: the column slenderness, the prestress limits and the reinforcement ductility of the member evaluation. See [`super`].

use super::*;

/// 🏛 The second-order data of a column or wall in one combination (N, N·m) for bending in the plane of the actions or `across` it: the first-order moment with the minimum eccentricity max(h/30, 20 mm) of 6.1(4), the moment with the nominal curvature and the imperfection, the resistance and the slenderness against its limit. See EN 1992-1-1 5.8.3 and 5.8.8.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColumnMoments {
    pub across: bool,
    pub accidental: bool,
    pub n_ed: f64,
    pub m_first: f64,
    pub m_second: f64,
    pub m_imperfection: f64,
    pub m_total: f64,
    pub m_rd: f64,
    pub lambda: f64,
    pub lambda_limit: f64,
    pub phi_ef: f64,
    pub n_ratio: f64,
    pub omega: f64,
    pub radius: f64,
}

/// 🏛 The [`ColumnMoments`] of `effect` on `sec`, whose bending axis is the checked one: ω of the total reinforcement (5.8.3.1), the effective depth h/2 + i_s with the radius of gyration i_s of the total reinforcement (5.8.8.3(2)) and the effective creep ratio φ(∞,t0) M_0Eqp / M_0Ed (5.8.4(2)) with the largest first-order moment of the quasi-permanent combinations and φ of Annex B.1 at 28 d and 50 years.
fn column_moments(doc: &En1992Snapshot, member: &RcMember, sec: &Sec, f_ck: f64, f_yk: f64, e_s: f64, effect: &DesignEffects, effects: &[DesignEffects], across: bool, m_rd: f64) -> ColumnMoments {
    let (annex, geo, accidental) = (doc.annex, Geo::of(sec, member), effect.is_accidental());
    let e_min = ndp(annex, "ndp.en1992.min-eccentricity") / 1000.0;
    let first = |e: &DesignEffects| (if across { 0.0 } else { e.m_ed.abs() }).max((-e.n_ed).max(0.0) * (geo.h / 30.0).max(e_min));
    let (h, zc, n_ed, m_first) = (geo.h, sec.gross_props().zc, (-effect.n_ed).max(0.0), first(effect));
    let (area_s, inertia_s) = sec.bars.iter().fold((0.0, 0.0), |t, b| (t.0 + b.a, t.1 + b.a * (b.z - zc).powi(2)));
    let (fcd, fyd) = (f_cd(annex, f_ck / 1e6, accidental) * 1e6, f_yd(annex, f_yk / 1e6, accidental) * 1e6);
    let radius = (geo.i_y / geo.area.max(1e-12)).sqrt();
    let lambda = part_1_1::slenderness(member.buckling_length, radius);
    let n_ratio = n_ed / (geo.area * fcd).max(1.0);
    let omega = area_s * 1e-6 * fyd / (geo.area * fcd).max(1e-9);
    let lambda_limit = part_1_1::lambda_limit(n_ratio, omega, annex);
    let creep = creep_phi(f_ck / 1.0e6 + 8.0, 100.0 * member.relative_humidity.clamp(0.2, 1.0), 2.0e3 * geo.area / geo.u.max(1e-9), 28.0, 18_250.0, &format!("{:?}", doc.cement_type));
    let sustained = effects.iter().filter(|e| e.situation == "sls_qp").map(first).fold(0.0, f64::max);
    let phi_ef = creep * (sustained / m_first.max(1e-9)).min(1.0);
    let m2 = if lambda > lambda_limit {
        let (e2, ..) = nominal_curvature(f_ck / 1e6, fcd / 1e6, fyd / 1e6, e_s / 1e6, geo.area / h.max(1e-9) * 1e3, h * 1e3, area_s, (inertia_s / area_s.max(1e-9)).sqrt(), n_ed, member.buckling_length * 1e3, phi_ef, std::f64::consts::PI * std::f64::consts::PI);
        n_ed * e2 / 1e3
    } else {
        0.0
    };
    let m_imperfection = n_ed * (member.buckling_length / 400.0);
    ColumnMoments { across, accidental, n_ed, m_first, m_second: m2, m_imperfection, m_total: m_first + m2 + m_imperfection, m_rd, lambda, lambda_limit, phi_ef, n_ratio, omega, radius }
}

/// 🗜️ Whether an ultimate or accidental combination compresses the member.
fn compressed_ultimately(effects: &[DesignEffects]) -> bool {
    effects.iter().any(|e| matches!(e.situation.as_str(), "uls" | "accidental") && e.n_ed < 0.0)
}

/// 🏛 The [`ColumnMoments`] of every ultimate and accidental combination in both bending planes of a column or wall, or of another compressed member, with a buckling length, each with the section turned to its plane; the actions bend in the plane of the member height, the other plane carries the minimum eccentricity, and the one buckling length holds for both. `None` for other members.
fn column_planes<'a>(doc: &En1992Snapshot, member: &RcMember, sections: &Sections, effects: &'a [DesignEffects]) -> Option<Vec<(ColumnMoments, Sec, &'a DesignEffects)>> {
    if member.buckling_length <= 0.0 || !(matches!(member.kind, MemberKind::Column | MemberKind::Wall) || compressed_ultimately(effects)) {
        return None;
    }
    let (concrete, steel) = (doc.concrete(&member.concrete_grade_id)?, doc.reinforcement(&member.reinforcement_grade_id)?);
    let mut planes: Vec<(&DesignEffects, bool)> = Vec::new();
    for e in effects.iter().filter(|e| matches!(e.situation.as_str(), "uls" | "accidental")) {
        planes.push((e, false));
        if !planes.iter().any(|(f, across)| *across && f.n_ed == e.n_ed && f.situation == e.situation) {
            planes.push((e, true));
        }
    }
    Some(planes.into_iter().map(|(e, across)| {
        let face = sections.at(e);
        let sec = if across { face.sec.turned() } else { face.sec.clone() };
        let m_rd = if across { member_m_rd_nm(&sec, e.n_ed) } else { face.m_rd(e.n_ed) };
        (column_moments(doc, member, &sec, concrete.f_ck, steel.f_yk, steel.e_s, e, effects, across, m_rd), sec, e)
    }).collect())
}

/// 🏛 The combination and bending plane with the largest total moment over resistance among the planes of [`column_planes`].
fn governing_plane<'a>(planes: Vec<(ColumnMoments, Sec, &'a DesignEffects)>) -> Option<(ColumnMoments, Sec, &'a DesignEffects)> {
    let ratio = |c: &ColumnMoments| c.m_total / c.m_rd.max(1.0);
    planes.into_iter().max_by(|a, b| ratio(&a.0).total_cmp(&ratio(&b.0)))
}

/// 🏛 The governing combination and bending plane of the slenderness check of a member, see [`column_planes`] and [`governing_plane`].
pub fn governing_column<'a>(doc: &En1992Snapshot, member: &RcMember, sections: &Sections, effects: &'a [DesignEffects]) -> Option<(ColumnMoments, Sec, &'a DesignEffects)> {
    column_planes(doc, member, sections, effects).and_then(governing_plane)
}

/// 🧭️ Limits of 5.8.9(3) below which both planes are verified separately: the ratio of the slendernesses, and the ratio of the relative eccentricities that counts as small in one plane or the other.
const SEPARATE_PLANES: (f64, f64) = (2.0, 0.2);

/// 🧭️ Bending of a compressed member about both axes (N·m): the design moments and resistances in the plane of the actions (`m_y`) and across it (`m_z`), and the exponent and sum of Eq. 5.39.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BiaxialMoments {
    pub m_y: f64,
    pub m_rd_y: f64,
    pub m_z: f64,
    pub m_rd_z: f64,
    pub exponent: f64,
    pub utilization: f64,
}

/// 🧭️ The [`BiaxialMoments`] of the entered moment `m_ed` with the second-order moments of both planes and the imperfection in the less favourable one; `None` when both planes may be verified separately. See EN 1992-1-1 5.8.9(2) to (4).
pub fn biaxial_moments(y: &ColumnMoments, z: &ColumnMoments, m_ed: f64) -> Option<BiaxialMoments> {
    let (slenderness_ratio, small) = SEPARATE_PLANES;
    let similar = y.lambda.max(z.lambda) <= slenderness_ratio * y.lambda.min(z.lambda);
    let exponent = biaxial_exponent(y.n_ratio / (1.0 + y.omega));
    let (m_rd_y, m_rd_z) = (y.m_rd.max(1.0), z.m_rd.max(1.0));
    [(y.m_imperfection, 0.0), (0.0, z.m_imperfection)]
        .into_iter()
        .map(|(in_plane, across)| (m_ed + y.m_second + in_plane, z.m_second + across))
        .filter(|(m_y, m_z)| {
            let (e_y, e_z) = (m_y / y.radius.max(1e-9), m_z / z.radius.max(1e-9));
            !(similar && e_y.min(e_z) <= small * e_y.max(e_z))
        })
        .map(|(m_y, m_z)| BiaxialMoments { m_y, m_rd_y, m_z, m_rd_z, exponent, utilization: (m_y / m_rd_y).powf(exponent) + (m_z / m_rd_z).powf(exponent) })
        .max_by(|a, b| a.utilization.total_cmp(&b.utilization))
}

/// 🧭️ Checks bending about both axes together (EN 1992-1-1 5.8.9) in every compressed combination of `planes`.
fn check_biaxial_bending(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, planes: &[(ColumnMoments, Sec, &DesignEffects)]) {
    if !planes.iter().any(|(c, ..)| c.n_ed > 0.0) {
        return;
    }
    let check = CheckResult::assess(format!("en1992.5.8.biaxial.{}", member.id), part_11(), clause_11("§5.8.9"), member_ref(doc, member, &member_path(&member.id, "bucklingLength")), l("Bending about both axes", "Biegung um beide Achsen")).remedies_attached_by("attach_minimal_remedies").annex(annex);
    let governing = planes
        .iter()
        .filter(|(y, ..)| !y.across && y.n_ed > 0.0)
        .filter_map(|(y, _, e)| {
            let (z, ..) = planes.iter().find(|(z, _, f)| z.across && f.n_ed == e.n_ed && f.situation == e.situation)?;
            biaxial_moments(y, z, e.m_ed.abs()).map(|moments| (moments, *e))
        })
        .max_by(|a, b| a.0.utilization.total_cmp(&b.0.utilization));
    let Some((b, effect)) = governing else {
        out.push(check.not_applicable(l("Both bending planes may be verified separately (5.8.9(3)): their slendernesses differ by a factor of at most 2, and the relative eccentricity in one plane is at most 0.2 times that in the other.", "Beide Biegeebenen dürfen getrennt nachgewiesen werden (5.8.9(3)): Ihre Schlankheiten unterscheiden sich höchstens um den Faktor 2, und die bezogene Ausmitte in einer Ebene beträgt höchstens das 0,2-fache der anderen.")).build());
        return;
    };
    let one = |value: f64| Quantity::new(QuantityKind::Dimensionless, value);
    let de = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}"));
    let two = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.2}"));
    let text = l(
        &format!("(M_Ed,y/M_Rd,y)^a + (M_Ed,z/M_Rd,z)^a = ({:.1}/{:.1})^{:.2} + ({:.1}/{:.1})^{:.2} = {:.2} ≤ 1 with second-order moments, moments in kNm, y in the plane of the actions, z across it ({}).", b.m_y / 1e3, b.m_rd_y / 1e3, b.exponent, b.m_z / 1e3, b.m_rd_z / 1e3, b.exponent, b.utilization, effect.combination_id),
        &format!("(M_Ed,y/M_Rd,y)^a + (M_Ed,z/M_Rd,z)^a = ({}/{})^{} + ({}/{})^{} = {} ≤ 1 mit Momenten nach Theorie II. Ordnung, Momente in kNm, y in der Ebene der Einwirkungen, z quer dazu ({}).", de(b.m_y / 1e3), de(b.m_rd_y / 1e3), two(b.exponent), de(b.m_z / 1e3), de(b.m_rd_z / 1e3), two(b.exponent), two(b.utilization), effect.combination_id),
    );
    out.push(ndps(unsourced(check.utilization(one(b.utilization), one(1.0)), within_limit(b.utilization), text, coded_rule()).ndps(&effect.reads), &[]).build());
}

/// 🏛 Checks the column slenderness and the nominal curvature in both bending planes.
pub(super) fn check_column_slenderness(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, sections: &Sections, effects: &[DesignEffects]) {
    let (upright, compressed) = (matches!(member.kind, MemberKind::Column | MemberKind::Wall), compressed_ultimately(effects));
    if member.buckling_length <= 0.0 && (upright || compressed) {
        let target = member_ref(doc, member, &member_path(&member.id, "bucklingLength"));
        let check = CheckResult::assess(format!("en1992.5.8.slender.{}", member.id), part_11(), clause_11("§5.8.3"), target.clone(), l("Column slenderness", "Stützenschlankheit")).annex(annex);
        out.push(if compressed {
            missing_input(check, if upright { CheckStatus::Fail } else { CheckStatus::UnverifiedBasis }, target, l("The member is compressed but its buckling length is not entered (l_0 = 0), so slenderness and second-order effects are unknown.", "Das Bauteil ist gedrückt, aber die Knicklänge ist nicht angegeben (l_0 = 0), daher sind Schlankheit und Theorie II. Ordnung unbekannt."), l("Enter the buckling length.", "Knicklänge angeben."))
        } else {
            check.not_applicable(l("No ultimate combination compresses the member.", "Keine Kombination im Grenzzustand der Tragfähigkeit drückt das Bauteil.")).build()
        });
        return;
    }
    let Some(planes) = record_ndp_reads(|| column_planes(doc, member, sections, effects)).0 else { return };
    check_biaxial_bending(doc, member, out, annex, &planes);
    let Some((column, _, effect)) = governing_plane(planes) else { return };
    let (plane_en, plane_de) = if column.across { ("across the plane of the actions", "quer zur Ebene der Einwirkungen") } else { ("in the plane of the actions", "in der Ebene der Einwirkungen") };
    let sl = CheckResult::assess(format!("en1992.5.8.slender.{}", member.id), part_11(), clause_11("§5.8.3"), member_ref(doc, member, &member_path(&member.id, "bucklingLength")), l("Column slenderness", "Stützenschlankheit")).remedies_attached_by("attach_minimal_remedies")
        .utilization(moment_nm(column.m_total), moment_nm(column.m_rd.max(1.0)))
        .annex(annex)
        .explanation(noted(&member_zero_note(member, "nK"), l(
            &format!("Slenderness λ={:.1} (limit {:.1}, n={:.2}, φ_ef={:.2}, {plane_en}; the one length l_0={} m holds for both axes); second-order M_Ed+M₂={:.1} kNm ≤ M_Rd={:.1} kNm ({})", column.lambda, column.lambda_limit, column.n_ratio, column.phi_ef, member.buckling_length, column.m_total / 1e3, column.m_rd / 1e3, effect.combination_id),
            &format!("Schlankheit λ={} (Grenze {}, n={}, φ_ef={}, {plane_de}; die eine Länge l_0={} m gilt für beide Achsen); Theorie II. Ordnung M_Ed+M₂={} kNm ≤ M_Rd={} kNm ({})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", column.lambda)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", column.lambda_limit)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", column.n_ratio)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", column.phi_ef)), semio_s_plugin_norm_compliance::german_number(member.buckling_length), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", column.m_total / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", column.m_rd / 1e3)), effect.combination_id),
        )));
    out.push(ndps(sl.ndps(&effect.reads).ndps(concrete_rows(column.accidental)), &["ndp.en1992.a-09.1", "ndp.en1992.min-eccentricity", if column.accidental { "ndp.en1992.gamma-s-acc" } else { "ndp.en1992.gamma-s" }]).build());
}

/// 🗜️ Decompression of one fibre, compression positive: the compression the prestress alone gives (`prestress`) against the tension the quasi-permanent moment and tensile normal force ask (`load`), as `(demand, capacity)` with `demand / capacity <= 1` exactly when the net stress `prestress - load` stays compressive. A fibre the prestress alone puts in tension (`prestress <= 0`) is measured against the mean prestress `reference`, so its ratio exceeds 1 until the load relieves it. See EN 1992-1-1 §7.3.1 and [`check_prestress`].
fn decompression_side(prestress: f64, load: f64, reference: f64) -> (f64, f64) {
    if prestress > 0.0 {
        (load.max(0.0), prestress)
    } else {
        let reference = reference.max(1.0);
        ((reference + load - prestress).max(0.0), reference)
    }
}

/// 🎻 Checks the prestress steel and the stress limits.
pub(super) fn check_prestress(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, f_ck: f64, geo: &Geo, effects: &[DesignEffects]) {
    if let Some(ps) = &member.prestress {
        let steel = doc.prestress_steels.iter().find(|s| s.id == member.prestress_steel_id);
        if member.prestress_steel_id.is_empty() || steel.is_none() {
            let options: Vec<String> = doc.prestress_steels.iter().map(|s| s.id.clone()).collect();
            let mut dangling = CheckResult::assess(
                format!("en1992.integrity.prestressSteel.{}", member.id),
                part_11(),
                clause_11("§5.10"),
                member_ref(doc, member, &member_path(&member.id, "prestressSteelId")),
                l("Prestressing steel reference", "Spannstahl-Referenz"),
            )
            .annex(annex)
            .explanation(l(
                &format!("Member {} refers to the prestressing steel '{}', which does not exist; choose an existing one.", member.id, member.prestress_steel_id),
                &format!("Bauteil {} verweist auf den Spannstahl '{}', den es nicht gibt; einen vorhandenen wählen.", member.id, member.prestress_steel_id),
            ))
            .status(CheckStatus::Fail);
            dangling = dangling.remedy(Remedy::one_of(
                member_ref(doc, member, &member_path(&member.id, "prestressSteelId")),
                if options.is_empty() { vec!["yp1860".into()] } else { options },
                l(
                    "Choose one of the entered prestressing steels.",
                    "Einen der eingegebenen Spannstähle wählen.",
                ),
            ));
            out.push(dangling.build());
        } else {
        let steel = steel.unwrap();
        let ecc = member.tendon_eccentricity_mid().unwrap_or(ps.eccentricity);
        let p_m0 = ps.force;
        let p_minf = p_m0 * (1.0 - ps.loss_ratio.clamp(0.0, 1.0));
        let a_p = ps.area.max(1e-12);
        let sigma_pm0 = p_m0 / a_p;
        let sigma_pminf = p_minf / a_p;
        let f_pk = steel.f_pk;
        let f_p01k = steel.f_p0_1k;
        let sigma_p_max = (0.8 * f_pk).min(0.9 * f_p01k);
        let sigma_pm0_lim = (0.75 * f_pk).min(0.85 * f_p01k);
        let ac = geo.area.max(1e-12);
        let i = geo.i_y;
        let (z_bot, z_top) = (geo.zc_bot.max(1e-9), geo.zc_top.max(1e-9));
        let sigma_c = p_m0 / ac + p_m0 * ecc.abs() * (if ecc >= 0.0 { z_bot } else { z_top }) / i.max(1e-18);
        let share = ndp(annex, "ndp.en1992.prestress-sigma-c-transfer");
        let (lim_c, share_de) = (share * f_ck, share.to_string().replace('.', ","));
        let util_fpk = sigma_pm0 / (0.75 * f_pk).max(1.0);
        let util_fp01 = sigma_pm0 / (0.85 * f_p01k).max(1.0);
        let util_pmax = sigma_pm0 / sigma_p_max.max(1.0);
        let util_c = sigma_c / lim_c.max(1.0);
        let util_inf = sigma_pminf / sigma_pm0_lim.max(1.0);
        let util = util_fpk.max(util_fp01).max(util_pmax).max(util_c).max(util_inf);
        let pre = CheckResult::assess(format!("en1992.5.10.prestress.{}", member.id), part_11(), clause_11("§5.10.2"), member_ref(doc, member, &member_path(&member.id, "prestress")), l("Prestress stress limits", "Vorspannungs-Spannungsgrenzen")).remedies_attached_by("attach_minimal_remedies")
            .utilization(stress_pa(util * lim_c), stress_pa(lim_c.max(1.0)))
            .annex(annex);
        let pre = unsourced(pre, within_limit(util * lim_c / lim_c.max(1.0)), l(
                &format!("Prestress: σ_pm0={:.0} MPa ≤ min(0.75 f_pk, 0.85 f_p0,1k)={:.0} MPa; σ_pm,∞={:.0} MPa; σ_p,max={:.0} MPa; σ_c={:.1} MPa ≤ {share} f_ck; P_m,∞={:.0} kN (losses {:.0}%, steel {}).",
                    sigma_pm0 / 1e6, sigma_pm0_lim / 1e6, sigma_pminf / 1e6, sigma_p_max / 1e6, sigma_c / 1e6, p_minf / 1e3, ps.loss_ratio * 100.0, steel.id),
                &format!("Vorspannung: σ_pm0={:.0} MPa ≤ min(0,75 f_pk; 0,85 f_p0,1k)={:.0} MPa; σ_pm,∞={:.0} MPa; σ_p,max={:.0} MPa; σ_c={} MPa ≤ {share_de} f_ck; P_m,∞={:.0} kN (Verluste {:.0} %, Stahl {}).", sigma_pm0 / 1e6, sigma_pm0_lim / 1e6, sigma_pminf / 1e6, sigma_p_max / 1e6, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma_c / 1e6)), p_minf / 1e3, ps.loss_ratio * 100.0, steel.id),
            ), l("The document has no concrete strength at the time of stressing; f_ck stands in for it, so the concrete stress is no compliant verdict.", "Das Dokument nennt keine Betonfestigkeit zum Zeitpunkt des Vorspannens; f_ck steht stellvertretend, daher ist die Betonspannung kein Konformitätsnachweis."));
        let (w_bot, w_top) = (i.max(1e-18) / z_bot, i.max(1e-18) / z_top);
        let mean = p_minf / ac;
        let sides = |e: Option<&DesignEffects>| {
            let (m_qp, pull) = e.map_or((0.0, 0.0), |e| (e.m_ed, e.n_ed.max(0.0) / ac));
            [(mean + p_minf * ecc / w_bot, m_qp / w_bot + pull), (mean - p_minf * ecc / w_top, pull - m_qp / w_top)]
                .map(|(prestress, load)| decompression_side(prestress, load, mean))
                .into_iter()
                .max_by(|a, b| (a.0 / a.1).total_cmp(&(b.0 / b.1)))
                .unwrap_or((0.0, 1.0))
        };
        let sls_qp = governing_by(effects, "sls_qp", |e| { let (demand, capacity) = sides(Some(e)); demand / capacity });
        let ((demand, capacity), (m_qp, pull)) = (sides(sls_qp), sls_qp.map_or((0.0, 0.0), |e| (e.m_ed, e.n_ed.max(0.0) / ac)));
        let sigma_bot = mean + p_minf * ecc / w_bot - m_qp / w_bot - pull;
        let sigma_top = mean - p_minf * ecc / w_top + m_qp / w_top - pull;
        let decomp = CheckResult::assess(format!("en1992.5.10.decompression.{}", member.id), part_11(), clause_11("§7.3.1"), member_ref(doc, member, &member_path(&member.id, "prestress")), l("Decompression SLS", "Dekompression GZG"))
            .utilization(stress_pa(demand), stress_pa(capacity))
            .remedy(Remedy::advisory(member_ref(doc, member, &member_path(&member.id, "prestress")), l("Clarify whether decompression is required for the exposure class; if so, enter the design case SL-09.", "Klären, ob für die Expositionsklasse Dekompression gefordert ist; wenn ja, den Bemessungsfall SL-09 eingeben.")))
            .annex(annex);
        let decomp = unsourced(decomp, true, l(
                &format!("Decompression under the quasi-permanent combination: σ_bottom={:.2} MPa, σ_top={:.2} MPa (compression positive, P_m,∞={:.0} kN, e={:.0} mm, M_qp={:.1} kNm).", sigma_bot / 1e6, sigma_top / 1e6, p_minf / 1e3, ecc * 1e3, m_qp / 1e3),
                &format!("Dekompression unter quasi-ständiger Kombination: σ_unten={} MPa, σ_oben={} MPa (Druck positiv, P_m,∞={:.0} kN, e={:.0} mm, M_qp={} kNm).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", sigma_bot / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", sigma_top / 1e6)), p_minf / 1e3, ecc * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_qp / 1e3))),
            ), l("Whether decompression is required, and under which combination, depends on the exposure class; this is not compared with the printed standard and the member does not state it, so there is no verdict. If it is required, enter the design case SL-09.", "Ob und unter welcher Kombination die Dekompression verlangt ist, hängt von der Expositionsklasse ab; das ist nicht mit der gedruckten Norm verglichen und das Bauteil gibt es nicht an, daher kein Urteil. Ist sie verlangt, den Bemessungsfall SL-09 eingeben."));
        out.push(ndps(pre, &["ndp.en1992.pr-01.1", "ndp.en1992.pr-05.1", "ndp.en1992.sl-02.1", "ndp.en1992.prestress-sigma-c-transfer"]).build().citing(&[]));
        out.push(ndps(decomp.ndps(sls_qp.map_or(&[][..], |e| e.reads.as_slice())), &["ndp.en1992.pr-05.1", "ndp.en1992.sl-02.1"]).build().citing(&[]));
        }
    } else if !member.prestress_steel_id.is_empty() {
        let options: Vec<String> = doc.prestress_steels.iter().map(|s| s.id.clone()).collect();
        let mut dangling = CheckResult::assess(
            format!("en1992.integrity.prestressSteel.orphan.{}", member.id),
            part_11(),
            clause_11("§5.10"),
            member_ref(doc, member, &member_path(&member.id, "prestressSteelId")),
            l("Orphan prestressing steel id", "Verwaiste Spannstahl-Id"),
        )
        .annex(annex)
        .explanation(l(
            &format!("Member {} has the prestressing steel '{}' but no prestress.", member.id, member.prestress_steel_id),
            &format!("Bauteil {} hat den Spannstahl '{}', aber keine Vorspannung.", member.id, member.prestress_steel_id),
        ))
        .status(CheckStatus::Fail);
        dangling = dangling.remedy(Remedy::one_of(
            member_ref(doc, member, &member_path(&member.id, "prestressSteelId")),
            if options.is_empty() { vec![String::new()] } else { options },
            l("Remove the prestressing steel or enter the prestress.", "Den Spannstahl entfernen oder die Vorspannung eingeben."),
        ));
        out.push(dangling.build());
    }
}

/// 🧵 Checks the reinforcement ductility class against Annex C.
pub(super) fn check_ductility(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice, reinf: &semio_s_artifact_norm_en1992_model::ReinforcementGrade) {
    {
        let (k_min, eps_min) = part_1_1::ductility_minima(annex, reinf.ductility);
        let ok_k = reinf.k >= k_min;
        let ok_e = reinf.eps_uk >= eps_min;
        let util_d = (k_min / reinf.k.max(1e-6)).max(eps_min / reinf.eps_uk.max(1e-9));
        let eps_ud = 0.9 * reinf.eps_uk;
        let mut duct = CheckResult::assess(format!("en1992.annexC.ductility.{}", member.id), part_11(), clause_11("§3.2.4"), member_ref(doc, member, &format!("reinforcementGrades[id={}].ductility", member.reinforcement_grade_id)), l("Reinforcement ductility class", "Duktilitätsklasse Betonstahl"))
            .utilization(Quantity::new(QuantityKind::Dimensionless, util_d), Quantity::new(QuantityKind::Dimensionless, 1.0))
            .annex(annex);
        duct = duct.explanation(l(
                &format!("Ductility {:?}: k={:.2} ≥ {:.2}, ε_uk={:.1}% ≥ {:.1}%, ε_ud=0.9ε_uk={:.2}% (inclined top branch).", reinf.ductility, reinf.k, k_min, reinf.eps_uk * 100.0, eps_min * 100.0, eps_ud * 100.0),
                &format!("Duktilität {:?}: k={} ≥ {}, ε_uk={} % ≥ {} %, ε_ud=0,9ε_uk={} % (geneigter oberer Ast).", reinf.ductility, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", reinf.k)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", k_min)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", reinf.eps_uk * 100.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", eps_min * 100.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", eps_ud * 100.0))),
            ));
        if !(ok_k && ok_e) {
            duct = duct.remedy(Remedy::at_least(
                member_ref(doc, member, &format!("reinforcementGrades[id={}].k", member.reinforcement_grade_id)),
                Quantity::new(QuantityKind::Dimensionless, reinf.k),
                Quantity::new(QuantityKind::Dimensionless, k_min),
                l("Raise k / ε_uk to Annex C Table C.1 minima for the declared ductility class.", "k / ε_uk auf die Mindestwerte nach Anhang C Tabelle C.1 der angegebenen Duktilitätsklasse anheben."),
            ));
        }
        out.push(ndps(duct, &[]).build());
    }
}

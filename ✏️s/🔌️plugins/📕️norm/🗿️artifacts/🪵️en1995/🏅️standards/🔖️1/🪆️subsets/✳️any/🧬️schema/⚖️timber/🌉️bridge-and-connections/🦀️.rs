//! 🌉️ Footbridge member and connection assessments of the EN 1995 timber checks. See [`super`].

use super::*;

pub(super) fn assess_bridge_member(annex: AnnexChoice, params: &AnnexParams, m: &TimberMember, sc: ServiceClass, props: &TimberProperties, material: &[&'static str], combos: &[LoadCombo]) -> Vec<Assessed<TimberMember>> {
    let head = |id: String, clause: ClauseId, leaf: &str, en: &str, de: &str| Head { id, part: "EN 1995-2", clause, subject: member_subject(m, leaf), title: loc(en, de), annex };
    let (kh, size_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| k_h(m.h_m, props.product, props.rho_k));
    let wsec = w_m3(m);
    let q_crowd = crowd_line_n_per_m(m);
    let moment_coefficient = match m.support {
        SupportType::SimplySupported => 1.0 / 8.0,
        SupportType::Cantilever => 1.0 / 2.0,
        SupportType::ContinuousTwoSpan => 1.0 / 8.0,
    };
    let m_crowd = q_crowd * m.span_m.powi(2) * moment_coefficient;
    let kcrit = k_crit(lambda_rel_m(wsec, props.f_m_k, effective_m_crit_nm(m, props)));
    let position_open = load_position_matters(m, props);
    let width_open = !positive(m.bridge_deck_width_m);
    let (width_en, width_de) = (
        format!("the crowd of 800 N per person acts on the width b = {:.2} m of the girder only; the deck width is not entered, and a wider deck gives more load", m.b_m),
        format!("die Personenlast von 800 N je Person wirkt nur auf die Breite b = {} m des Trägers; die Belagbreite ist nicht eingegeben, und ein breiterer Belag gibt mehr Last", decimal_comma(m.b_m)),
    );
    let bending = |duration: LoadDuration, kind: ComboKind| k_mod(sc, duration) * kh * kcrit * props.f_m_k / params.gamma_m_in(props.product, kind);
    let ultimate: Vec<&LoadCombo> = combos.iter().filter(|c| c.kind.ultimate()).collect();
    let governing = worst(&ultimate, &|c| (if wsec > 0.0 { c.m_ed_nm.abs() / wsec } else { 0.0 }, bending(c.duration, c.kind), loc("", "")));
    let (sigma_m, f_m_d, combination, bending_reads) = governing.map_or_else(|| (0.0, bending(LoadDuration::Medium, ComboKind::Uls), loc("", ""), Vec::new()), |w| (w.demand, w.capacity, w.text, w.ndps));

    let ((share, limit), fatigue_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (fatigue_crowd_share(), miner_limit()));
    let m_fat = share * m_crowd;
    let delta_sigma = if wsec > 0.0 { m_fat / wsec } else { 0.0 };
    let delta_mpa = (delta_sigma / 1e6).max(1e-6);
    let crowded = positive(m.bridge_crowd_per_m2);
    let ((a_w, b_w), assumed) = semio_s_plugin_norm_compliance::record_ndp_reads(|| sn_curve(Some(m.bridge_a).filter(|a| positive(*a)), Some(m.bridge_b).filter(|b| positive(*b))));
    let n_r = 10.0_f64.powf(a_w - b_w * delta_mpa.log10()).max(1.0);
    let beta = if positive(m.bridge_beta) { m.bridge_beta } else { 1.0 };
    let fatigue = |n: f64| {
        let damage = beta * n / n_r;
        assessed(
            head(format!("en1995.2.a.fatigue.{}", m.id), ClauseId::new("EN 1995-2", "§6.2", "6.2"), "bridgeNObs", "Bridge fatigue (Miner sum)", "Brückenermüdung (Miner-Summe)"),
            Quantity::new(QuantityKind::Dimensionless, damage),
            Quantity::new(QuantityKind::Dimensionless, limit),
            loc(
                &format!("D=β·n/N_R={damage:.3}: β={beta}, Δσ={delta_mpa:.3} MPa ({share}·crowd LM), n={n:.0}, N_R=10^({a_w:.1}−{b_w:.1}·log Δσ)={n_r:.0}."),
                &format!("D=β·n/N_R={}: β={}, Δσ={} MPa ({}·Personenlast), n={n:.0}, N_R=10^({}−{}·log Δσ)={n_r:.0}.", semio_s_plugin_norm_compliance::german_number(format_args!("{damage:.3}")), decimal_comma(beta), semio_s_plugin_norm_compliance::german_number(format_args!("{delta_mpa:.3}")), decimal_comma(share), semio_s_plugin_norm_compliance::german_number(format_args!("{a_w:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{b_w:.1}"))),
            ),
            DEPTH_LEVERS,
        )
        .withheld(!positive(m.bridge_beta), "the damage consequence factor β is not entered; β = 1 is the smallest one", "der Beiwert β für die Schadensfolgen ist nicht eingegeben; β = 1 ist der kleinste")
        .withheld(
            true,
            "unverified: a and b are labelled as coefficients of EN 1995-2 Annex A, but this check uses them in the curve log N_R = a − b·log Δσ; label and curve do not match, and the printed Annex A has not been read",
            "ungeprüft: a und b sind als Beiwerte nach EN 1995-2 Anhang A bezeichnet, dieser Nachweis nutzt sie aber in der Kurve log N_R = a − b·log Δσ; Bezeichnung und Kurve passen nicht zusammen, und der gedruckte Anhang A ist nicht gelesen",
        )
        .withheld(width_open, &width_en, &width_de)
        .citing(&fatigue_reads)
        .citing(&assumed)
    };
    let mut out: Vec<Assessed<TimberMember>> = fatigue_cycles(m).filter(|_| crowded).map(fatigue).into_iter().collect();

    let ei = props.e_0_mean * i_m4(m);
    let mu = if m.mass_kg_per_m > 0.0 { m.mass_kg_per_m } else { props.rho_k * area_m2(m) };
    let f1 = bridge_f1(m.span_m, ei, mu);
    let (zeta, zeta_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| if m.damping_xi > 0.0 { m.damping_xi } else { default_damping() });
    let (zeta_en, zeta_de) = assumed_damping(zeta);
    let n_peds = m.bridge_crowd_per_m2.max(0.0) * m.span_m * crowd_width_m(m);
    let modal_mass = mu * m.span_m / 2.0;
    let ((lim_v, lim_h, band_v, band_h), comfort_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        let limit = |id: &str| semio_s_plugin_norm_compliance::ndp_number(id, annex);
        (limit("ndp.en1990.a2.footbridge.acc_v"), limit("ndp.en1990.a2.footbridge.acc_h"), limit("ndp.en1991.2.footbridge-band-vertical-max"), limit("ndp.en1991.2.footbridge-band-horizontal-max"))
    });
    let above = |frequency: f64, band: f64| if frequency > band { loc(&format!(" Above {band} Hz no check is required."), &format!(" Über {} Hz ist kein Nachweis erforderlich.", semio_s_plugin_norm_compliance::german_number(format_args!("{band}")))) } else { loc("", "") };
    let (a_vert, vertical_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| if f1 > band_v { 0.0 } else { group_acceleration(single_pedestrian_acceleration(f1, modal_mass, zeta, true), n_peds, true) });
    let f_lat = bridge_f1(m.span_m, props.e_0_mean * m.h_m * m.b_m.powi(3) / 12.0, mu);
    let (a_hor, horizontal_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| if f_lat > band_h { 0.0 } else { group_acceleration(single_pedestrian_acceleration(f_lat, modal_mass, zeta, false), n_peds, false) });
    if crowded {
        let (free_v, free_h) = (above(f1, band_v), above(f_lat, band_h));
        out.push(assessed(
            head(format!("en1995.2.b.avert.{}", m.id), ClauseId::new("EN 1995-2", "Annex B", "B"), "bridgeCrowdPerM2", "Bridge pedestrian a_vert", "Brücke Fußgänger a_vert"),
            Quantity::acceleration_m_s2(a_vert),
            Quantity::acceleration_m_s2(lim_v),
            loc(&format!("a_vert={a_vert:.3} m/s² vs ≤ {lim_v:.3} m/s² (f1={f1:.2} Hz).{}", free_v.en), &format!("a_vert={} m/s² gegen ≤ {} m/s² (f1={} Hz).{}", semio_s_plugin_norm_compliance::german_number(format_args!("{a_vert:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{lim_v:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{f1:.2}")), free_v.de)),
            DEPTH_LEVERS,
        )
        .assuming(m.damping_xi <= 0.0, &zeta_en, &zeta_de)
        .withheld(width_open, &width_en, &width_de)
        .citing(&zeta_reads)
        .citing(&vertical_reads)
        .citing(&comfort_reads));
        out.push(assessed(
            head(format!("en1995.2.b.ahor.{}", m.id), ClauseId::new("EN 1995-2", "Annex B", "B"), "bridgeCrowdPerM2", "Bridge pedestrian a_hor", "Brücke Fußgänger a_hor"),
            Quantity::acceleration_m_s2(a_hor),
            Quantity::acceleration_m_s2(lim_h),
            loc(&format!("a_hor={a_hor:.3} m/s² vs ≤ {lim_h:.3} m/s² (f_lat={f_lat:.2} Hz).{}", free_h.en), &format!("a_hor={} m/s² gegen ≤ {} m/s² (f_lat={} Hz).{}", semio_s_plugin_norm_compliance::german_number(format_args!("{a_hor:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{lim_h:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{f_lat:.2}")), free_h.de)),
            DEPTH_LEVERS,
        )
        .assuming(m.damping_xi <= 0.0, &zeta_en, &zeta_de)
        .withheld(width_open, &width_en, &width_de)
        .citing(&zeta_reads)
        .citing(&horizontal_reads)
        .citing(&comfort_reads));
    }
    out.push(assessed(
        head(format!("en1995.2.uls.bending.{}", m.id), ClauseId::new("EN 1995-2", "§5", "5"), "bridgeCrowdPerM2", "Bridge ULS bending", "Brücke GZT Biegung"),
        Quantity::new(QuantityKind::Stress, sigma_m),
        Quantity::new(QuantityKind::Stress, f_m_d.max(1e-9)),
        loc(
            &format!("ULS of the member actions and the crowd: σ_m={:.3} MPa vs f_m,d={:.3} MPa{}.", sigma_m / 1e6, f_m_d / 1e6, combination.en),
            &format!("GZT aus Bauteileinwirkungen und Personen: σ_m={} MPa gegen f_m,d={} MPa{}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", sigma_m / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", f_m_d / 1e6)), combination.de),
        ),
        DEPTH_LEVERS,
    )
    .withheld(position_open, LOAD_POSITION.0, LOAD_POSITION.1)
    .withheld(crowded && width_open, &width_en, &width_de)
    .citing(material)
    .citing(&size_reads)
    .citing(&bending_reads));
    if crowded {
        let (q, f) = deflecting_load(m.support, (q_crowd, 0.0), (q_crowd, 0.0));
        let w = deflection_m(m, props, q, f);
        let (divisor, divisor_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| semio_s_plugin_norm_compliance::ndp_number("ndp.en1995.bridge.w-divisor", annex));
        let lim = m.span_m / divisor;
        out.push(assessed(
            head(format!("en1995.2.sls.deflection.{}", m.id), ClauseId::new("EN 1995-2", "§7", "7"), "bridgeCrowdPerM2", "Bridge SLS deflection", "Brücke GZG Durchbiegung"),
            Quantity::length_m(w),
            Quantity::length_m(lim),
            loc(&format!("w={:.1} mm vs L/{divisor}={:.1} mm.", w * 1000.0, lim * 1000.0), &format!("w={} mm gegen L/{divisor}={} mm.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", w * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lim * 1000.0)))),
            DEPTH_LEVERS,
        )
        .withheld(width_open, &width_en, &width_de)
        .citing(&divisor_reads)
        .citing(material));
    }
    out
}

pub(super) fn evaluate_connection(annex: AnnexChoice, params: &AnnexParams, c: &TimberConnection) -> Vec<CheckResult> {
    let (props, material) = semio_s_plugin_norm_compliance::record_ndp_reads(|| properties_for_class(c.strength_class.id()));
    let Some(props) = props else {
        return vec![CheckResult::assess(
            format!("en1995.conn.material.{}", c.id),
            "EN 1995-1-1",
            ClauseId::new("EN 1995-1-1", "§8", "8"),
            conn_subject(c, "strengthClass"),
            loc("Connection timber class", "Holzklasse der Verbindung"),
        )
        .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
        .explanation(loc(
            &format!("Unknown strength class '{}'.", c.strength_class.id()),
            &format!("Unbekannte Festigkeitsklasse '{}'.", c.strength_class.id()),
        ))
        .remedy(Remedy::one_of(
            conn_subject(c, "strengthClass"),
            strength_class_options().iter().map(|s| s.to_ascii_lowercase()).collect(),
            loc("Select a tabulated strength class (EN 338 / EN 14080).", "Tabellierte Festigkeitsklasse wählen (EN 338 / EN 14080)."),
        ))
        .annex(annex)
        .build()];
    };
    let probe = |candidate: &TimberConnection| assess_connection(annex, params, candidate, &props, &material).into_iter().map(|a| (a.id, a.utilization)).collect();
    let mut out = finish(c, assess_connection(annex, params, c, &props, &material), conn_subject, &probe);
    out.extend(uncategorised_actions(annex, &conn_subject(c, "actions"), c.actions.iter().map(|a| (a.id.as_str(), a.kind, a.category))));
    out.extend(connection_gaps(annex, c, parse_service_class(c.service_class).is_some(), connection_angle_deg(c).is_some_and(|angle| angle > 0.0)));
    out
}

/// 🧭️ Why the load of a connection is taken along the grain while its angle is not entered.
fn along_grain(c: &TimberConnection) -> (&'static str, &'static str) {
    if c.load_direction == semio_s_artifact_norm_en1995_model::LoadDirection::AtAngle {
        return (
            "the load acts at an angle, but the angle α is not entered; the calculation takes it along the grain (α = 0), and another angle changes the result",
            "die Kraft wirkt unter einem Winkel, aber der Winkel α ist nicht eingegeben; die Rechnung nimmt sie in Faserrichtung an (α = 0), und ein anderer Winkel ändert das Ergebnis",
        );
    }
    (
        "the direction of the load is not entered; the calculation takes it along the grain (α = 0), and another angle changes the result",
        "die Richtung der Kraft ist nicht eingegeben; die Rechnung nimmt sie in Faserrichtung an (α = 0), und ein anderer Winkel ändert das Ergebnis",
    )
}

/// 🧭️ A check of a connection whose load angle is not entered, `factor` giving its utilisation at an angle in degrees over the one along the grain: without a pass where an angle is worse, with the assumption said where none is, without a verdict where a failure along the grain holds at an angle, a failure at every angle stays.
fn undirected(check: Assessed<TimberConnection>, c: &TimberConnection, factor: impl Fn(f64) -> f64) -> Assessed<TimberConnection> {
    if connection_angle_deg(c).is_some() {
        return check;
    }
    let (least, most) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (0..=90).map(|angle| factor(f64::from(angle))).fold((f64::INFINITY, 0.0_f64), |(least, most), at| (least.min(at), most.max(at)))).0;
    let (en, de) = along_grain(c);
    if check.utilization > 1.0 && check.utilization * least <= 1.0 {
        return check.open(en, de, "loadDirection", loc("Enter the direction of the load.", "Richtung der Kraft eingeben."));
    }
    let worst = most <= 1.0 + 1e-9 && least < 1.0 - 1e-9;
    let (taken_en, taken_de) = if c.load_direction == semio_s_artifact_norm_en1995_model::LoadDirection::AtAngle {
        ("the angle α of the load as 0, the worst one for this check", "der Winkel α der Kraft mit 0, der ungünstigste für diesen Nachweis")
    } else {
        ("the load along the grain (α = 0), the worst angle for this check", "die Kraft in Faserrichtung (α = 0), der ungünstigste Winkel für diesen Nachweis")
    };
    check.assuming(worst, taken_en, taken_de).withheld(most > 1.0 + 1e-9, en, de)
}

fn assess_connection(annex: AnnexChoice, params: &AnnexParams, c: &TimberConnection, props: &TimberProperties, material: &[&'static str]) -> Vec<Assessed<TimberConnection>> {
    let combos = enumerate_connection_combos(c, params);
    let ultimate: Vec<&LoadCombo> = combos.iter().filter(|c| c.kind.ultimate()).collect();
    let head = |id: String, clause: &str, leaf: &str, en: &str, de: &str| Head {
        id,
        part: "EN 1995-1-1",
        clause: ClauseId::new("EN 1995-1-1", &format!("§{clause}"), clause),
        subject: conn_subject(c, leaf),
        title: loc(en, de),
        annex,
    };
    use semio_s_artifact_norm_en1995_model::FastenerType as F;
    let kind = match c.fastener_type { F::Nail => "nail", F::Screw => "screw", F::Bolt => "bolt", F::Dowel => "dowel" };
    let (d, t1, t2, ts) = (c.diameter_m * 1000.0, c.t1_m * 1000.0, c.t2_m * 1000.0, c.steel_plate_thickness_m * 1000.0);
    let rho = props.rho_k;
    let (alpha, wood) = (connection_angle_deg(c).unwrap_or(0.0), wood_of(c.strength_class.id()));
    let resistance = |sc: ServiceClass| -> Option<Assessed<TimberConnection>> {
        let my = yield_moment(kind, c.f_u_k / 1e6, d, 0.7 * d);
        let share = rope_share_of(kind);
        let fax = if kind == "screw" { screw_withdrawal_n(d, t2, rho) } else { 0.0 };
        let per_plane = |angle: f64| {
            let fh = embedment_fh(kind, "timber", rho, d, angle, wood, 0.0);
            let modes = match (c.steel_plate, c.shear_planes >= 2) {
                (true, true) => modes_steel_timber("double_center", t1, ts, d, fh, my, fax, share),
                (true, false) => modes_steel_timber("single", t1, ts, d, fh, my, fax, share),
                (false, true) => modes_tt_double(t1, t2, d, fh, fh, my, fax, share),
                (false, false) => modes_tt_single(t1, t2, d, fh, fh, my, fax, share),
            };
            modes.iter().map(|m| m.1).fold(f64::INFINITY, f64::min)
        };
        let f_v_rk_1 = per_plane(alpha);
        let rows = c.rows;
        let (n_per_row, rest) = (f64::from(c.number / rows), c.number % rows);
        let left_out = if rest == 0 { loc("", "") } else { loc(&format!(" {rest} of the {} fasteners do not fill the rows and are not counted.", c.number), &format!(" {rest} der {} Verbindungsmittel füllen die Reihen nicht und sind nicht angerechnet.", c.number)) };
        let effective = |angle: f64| n_ef_value(kind, n_per_row, c.spacing_m * 1000.0, d, angle) * f64::from(rows);
        let nef = effective(alpha);
        let planes = c.shear_planes as f64;
        let w = worst(&ultimate, &|combo| (combo.n_ed_n.abs(), k_mod(sc, combo.duration) / params.gamma_m_connection_in(combo.kind) * nef * planes * f_v_rk_1, loc("", "")))?;
        let (f_ed, f_v_rd, combination) = (w.demand, w.capacity, &w.text);
        let (clause, johansen_id) = if c.steel_plate { ("8.2.3", "en1995.8.2.3.johansen") } else { ("8.2.2", "en1995.8.2.2.johansen") };
        let per_fastener = f_v_rd / nef.max(1e-9);
        let columns = (n_per_row as usize).clamp(1, 16);
        let shares = row_shares(columns, nef / (rows as f64) * columns as f64 / n_per_row);
        let peak = shares.iter().copied().fold(0.0, f64::max) * columns as f64 * nef / n_per_row / f64::from(rows);
        let lift = if peak < 1.0 - 1e-9 { 1.0 / peak } else { 1.0 };
        let stations: Vec<Station> = (0..rows.min(4) as usize)
            .flat_map(|r| {
                let v = if rows.min(4) > 1 { r as f64 / (rows.min(4) - 1) as f64 } else { 0.5 };
                shares.iter().enumerate().map(move |(k, w)| (r, v, k, *w))
            })
            .map(|(_, v, k, w)| {
                let u = if columns > 1 { k as f64 / (columns - 1) as f64 } else { 0.5 };
                let force = lift * f_ed * w * columns as f64 / n_per_row / f64::from(rows);
                Station::ratio_of(&[u, v], Quantity::force_kn(force / 1000.0), Quantity::force_kn(per_fastener.max(1e-9) / 1000.0))
            })
            .collect();
        let check = assessed(
            head(format!("{johansen_id}.{}", c.id), clause, "actions", "Dowel-type connection (Johansen EYM)", "Stiftförmige Verbindung (Johansen)"),
            Quantity::force_kn(f_ed / 1000.0),
            Quantity::force_kn(f_v_rd / 1000.0),
            loc(
                &format!("F_Ed={:.2} kN vs F_v,Rd={:.2} kN (F_v,Rk={:.2} kN, α={alpha:.0}°, n_ef={:.2}, planes={:.1}){}.{}", f_ed / 1000.0, f_v_rd / 1000.0, f_v_rk_1 / 1000.0, nef, planes, combination.en, left_out.en),
                &format!("F_Ed={} kN gegen F_v,Rd={} kN (F_v,Rk={} kN, α={alpha:.0}°, n_ef={}, Ebenen={}){}.{}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", f_ed / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", f_v_rd / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", f_v_rk_1 / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", nef)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", planes)), combination.de, left_out.de),
            ),
            JOHANSEN_LEVERS,
        )
        .assuming(c.steel_plate && ts <= 0.0, "a thin steel plate", "ein dünnes Stahlblech")
        .withheld(c.steel_plate && c.shear_planes >= 2, "the steel plate is taken in the centre; two outer thin plates carry less, and the document has no field for the arrangement", "das Stahlblech ist innenliegend angesetzt; zwei außenliegende dünne Bleche tragen weniger, und das Dokument hat kein Feld für die Anordnung")
        .withheld(c.shear_planes > 2, "more than two shear planes are calculated with the resistance of a double shear connection", "mehr als zwei Scherfugen sind mit der Tragfähigkeit einer zweischnittigen Verbindung gerechnet")
        .withheld(
            kind == "screw",
            "the document has no root diameter, thread length or head pull-through of the screw; 0.7 d, the whole thickness t₂ and no pull-through are taken without a source",
            "das Dokument nennt weder Kerndurchmesser noch Gewindelänge noch Kopfdurchziehen der Schraube; 0,7 d, die ganze Dicke t₂ und kein Durchziehen sind ohne Quelle angesetzt",
        )
        .withheld(short_nail(kind, d, if c.steel_plate || c.shear_planes >= 2 { t1 } else { t2 }), SHORT_NAIL.0, SHORT_NAIL.1)
        .citing(material)
        .citing(&w.ndps)
        .fielded("fastener-force", stations);
        Some(undirected(check, c, |angle| nef * f_v_rk_1 / (effective(angle) * per_plane(angle))))
    };
    let service = parse_service_class(c.service_class).filter(|_| connection_needs(c, true).iter().all(|need| need.met));
    let mut out: Vec<Assessed<TimberConnection>> = service.and_then(resistance).into_iter().collect();
    if !positive(c.diameter_m) {
        return out;
    }
    let table_at = |angle: f64| spacing_table(if kind == "screw" { "nail" } else { kind }, d, angle, rho);
    let picked = |table: &[(&'static str, f64)], name: &str| table.iter().find(|r| r.0 == name).map(|r| r.1).unwrap_or(0.0) / 1000.0;
    let (table, spacing_reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| table_at(alpha));
    let pick = |name: &str| picked(&table, name);
    for (kind_id, leaf, minimum, provided, en, de, levers) in [
        ("a1", "spacingM", pick("a1"), c.spacing_m, "Fastener spacing a₁", "Verbindungsmittelabstand a₁", SPACING_LEVERS),
        ("a3t", "endDistanceM", pick("a3t"), c.end_distance_m, "End distance a₃,t", "Hirnholzabstand a₃,t", END_LEVERS),
        ("a4t", "edgeDistanceM", pick("a4t"), c.edge_distance_m, "Edge distance a₄,t", "Randabstand a₄,t", EDGE_LEVERS),
    ] {
        let check = assessed(
            head(format!("en1995.8.spacing.{kind_id}.{}", c.id), "8.3", leaf, en, de),
            Quantity::length_m(minimum),
            Quantity::length_m(provided.max(1e-12)),
            loc(
                &format!("Required ≥ {:.1} mm, provided {:.1} mm (Tables 8.2–8.5, α = {alpha:.0}°).", minimum * 1000.0, provided * 1000.0),
                &format!("Erforderlich ≥ {} mm, vorhanden {} mm (Tabellen 8.2–8.5, α = {alpha:.0}°).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", minimum * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", provided * 1000.0))),
            ),
            levers,
        )
        .withheld(needs_predrilling(if kind == "screw" && d <= 6.0 { "nail" } else { kind }, rho), PREDRILL.0, PREDRILL.1)
        .citing(&spacing_reads);
        out.push(undirected(check, c, |angle| picked(&table_at(angle), kind_id) / minimum));
    }
    out
}

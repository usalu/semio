//! ➕️ Extension checks: equivalent span per span position (C-03), non-linear bending resistance M-κ (C-10), patch loading (C-24), load introduction (C-31) and LM1 bridge actions (C-48).

use super::*;

fn bref(beam: &CompositeBeam, leaf: &str) -> SubjectRef {
    SubjectRef::new(beam.id.clone(), format!("beams[id={}].{leaf}", beam.id), lc(format!("Composite beam {}", names::short(&beam.id)), format!("Verbundträger {}", names::short(&beam.id))))
}

fn cref(col: &CompositeColumn, leaf: &str) -> SubjectRef {
    SubjectRef::new(col.id.clone(), format!("columns[id={}].{leaf}", col.id), lc(format!("Column {}", names::short(&col.id)), format!("Stütze {}", names::short(&col.id))))
}

fn ratio(demand: f64, capacity: f64) -> f64 {
    if capacity > 1e-12 { demand / capacity } else if demand > 0.0 { f64::INFINITY } else { 0.0 }
}

fn span_label(position: cat::SpanPosition) -> (&'static str, &'static str) {
    match position {
        cat::SpanPosition::Simple => ("simple span", "Einfeldträger"),
        cat::SpanPosition::End => ("end span", "Endfeld"),
        cat::SpanPosition::Interior => ("interior span", "Innenfeld"),
        cat::SpanPosition::Cantilever => ("cantilever", "Kragarm"),
    }
}

/// 🧩 The extension checks of one composite beam (reads the snapshot only).
pub(crate) fn beam_extensions(report: &mut CheckReport, doc: &En1994Snapshot, beam_in: &CompositeBeam) {
    let annex = doc.annex;
    let p = AnnexParams::for_annex(annex);
    let mut beam = beam_in.clone();
    beam.steel = SteelSection::resolve(&beam.steel);
    let sec = part_1_1::isection(&beam.steel);
    let fyd = doc.steel_f_y_pa / p.gamma_m0;
    let fcc = cat::fcc_beam_pa(beam.concrete_f_ck_pa, p.gamma_c);
    let hc = part_1_1::concrete_height_m(&beam);
    let ys = beam.slab_thickness_m;
    let le = cat::equivalent_span_m(beam.support, beam.span_m, false);
    let le_h = if beam.has_hogging() { cat::le_over_support_m(beam.support, beam.span_m, beam.neighbour_span_m()) } else { beam.span_m };
    let half = beam.spacing_m / 2.0;
    let beff = cat::effective_width_m(le, 0.0, half, half, false);
    let (uls, combination) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_en1990::uls_composite(&beam.actions, beam.span_m, beam.adjacent_span_m, beam.support, beam.spacing_m, annex, doc.reliability_class));
    let b = &beam;

    let position = cat::span_position(b.support);
    let span_ratio = cat::adjacent_span_ratio(&[b.span_m, b.neighbour_span_m()]);
    let (pos_en, pos_de) = span_label(position);
    let le_check = head(annex, format!("en1994.5.4.1.2.le.{}", b.id), "1994-1-1", "5.4.1.2", bref(b, "support"), "Equivalent span L_e for the span position", "Ersatzstützweite L_e für die Feldlage")
        .informative(length(le))
        .explanation(lc(
            format!("{pos_en}: L_e,sagging = {le:.2} m, L_e,hogging = {le_h:.2} m (Fig. 5.1); neighbouring span {:.2} m, span ratio {span_ratio:.2}.", b.neighbour_span_m()),
            format!("{pos_de}: L_e,Feld = {} m, L_e,Stütze = {} m (Bild 5.1); Nachbarfeld {} m, Feldlängenverhältnis {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{le:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{le_h:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", b.neighbour_span_m())), semio_s_plugin_norm_compliance::german_number(format_args!("{span_ratio:.2}"))),
        ));
    report.push(le_check.build());

    let m_ed = uls.m_nm;
    let inp = cat::NonlinearInput::standard(fyd, fcc, 0.0, 0.0);
    let m_nl = cat::nonlinear_mrd(&sec, ys, beff, hc, &inp);
    let kappa_u = cat::ultimate_curvature(&sec, ys, beff, hc, &inp);
    let m_pl = cat::plastic_full(&sec, fyd, ys, beff, hc, fcc).m_nm;
    let mut mk = head(annex, format!("en1994.6.2.1.4.mkappa.{}", b.id), "1994-1-1", "6.2.1.4", bref(b, "actions"), "Non-linear bending resistance (M-κ)", "Nichtlineare Biegetragfähigkeit (M-κ)").ndps(&combination)
        .utilization(moment(m_ed), moment(m_nl))
        .explanation(lc(
            format!("Strain-compatible M-κ: M_Rd,nl = {:.1} kNm at κ_u = {:.2} 1/km (ε_cu = {:.1} ‰, ε_su = {:.0} ‰); plastic M_pl,Rd = {:.1} kNm, ratio {:.3}.", m_nl / 1e3, kappa_u * 1e3, inp.eps_cu * 1e3, inp.eps_su * 1e3, m_pl / 1e3, ratio(m_nl, m_pl)),
            format!("Dehnungskompatible M-κ: M_Rd,nl = {} kNm bei κ_u = {} 1/km (ε_cu = {} ‰, ε_su = {:.0} ‰); plastisch M_pl,Rd = {} kNm, Verhältnis {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_nl / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", kappa_u * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", inp.eps_cu * 1e3)), inp.eps_su * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_pl / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", ratio(m_nl, m_pl)))),
        ));
    if m_ed > m_nl {
        mk = mk.remedy(Remedy::at_least(bref(b, "slabThicknessM"), length(b.slab_thickness_m), length((b.slab_thickness_m * m_ed / m_nl.max(1.0)).min(0.30)), lc("Increase slab thickness.", "Plattendicke erhöhen.")));
    }
    report.push(mk.build());

    let fac = part_en1990::factors(annex, doc.reliability_class);
    let point_forces: Vec<&CharacteristicAction> = b.actions.iter().filter(|x| x.kind != semio_s_artifact_norm_en1994_model::ActionKind::Fatigue && x.f_k_n.abs() > 1e-9).collect();
    let toward = |sign: f64| -> f64 { point_forces.iter().map(|x| (sign * x.f_k_n).max(0.0) * if x.kind == semio_s_artifact_norm_en1994_model::ActionKind::Permanent { fac.gamma_g_sup() } else { fac.gamma_q_building() }).sum() };
    let f_ed = toward(1.0).max(toward(-1.0));
    if f_ed > 0.0 {
        let entered = b.patch_bearing_length_m > 1e-9;
        let bearing = if entered { b.patch_bearing_length_m } else { cat::constants::PATCH_BEARING_LENGTH_M };
        let patch = |section: &SteelSection| {
            let s = part_1_1::isection(section);
            cat::patch_loading(s.hw(), section.tw_m, section.width_m, section.tf_m, doc.steel_f_y_pa, doc.steel_f_y_pa, bearing, b.ltb_length_m.max(s.hw()), p.gamma_m1)
        };
        let bending = |section: &SteelSection| {
            let mut trial = b.clone();
            trial.steel = section.clone();
            let (s, supports) = (part_1_1::isection(section), part_studs::support_forces(&trial, doc.steel_f_y_pa, annex));
            let sagging = cat::plastic_sagging(&s, fyd, ys, beff, hc, fcc, part_studs::of(&trial, &doc.studs, annex).span_capacity_n(&supports)).m_nm;
            let bars = b.as_hogging_m2_per_m * cat::effective_width_m(le_h, 0.0, half, half, false);
            let hogging = cat::plastic_hogging(&s, fyd, ys, bars, cat::constants::REBAR_FSK / p.gamma_s, cat::constants::HOGGING_REBAR_DEPTH_M).0;
            let support = if b.has_hogging() { uls.m_hog_nm / hogging.max(1.0) } else { 0.0 };
            (uls.m_nm / sagging.max(1.0)).max(support)
        };
        let both = |section: &SteelSection| {
            let (f_rd, share) = (patch(section).0, bending(section));
            (f_ed / f_rd.max(1e-9)).max(cat::patch_interaction(f_ed, f_rd, share, 1.0))
        };
        let (f_rd, chi, ly, lam) = patch(&b.steel);
        let (share, u) = (bending(&b.steel), both(&b.steel));
        let (with_en, with_de) = (
            format!(" With the bending moment, M_Ed/M_Rd = {share:.2} at its worst section: (0.8·F_Ed/F_Rd + M_Ed/M_Rd)/1.4 = {:.2} (EN 1993-1-5, 7.2).", cat::patch_interaction(f_ed, f_rd, share, 1.0)),
            format!(" Mit dem Biegemoment, M_Ed/M_Rd = {} am ungünstigsten Querschnitt: (0,8·F_Ed/F_Rd + M_Ed/M_Rd)/1,4 = {} (EN 1993-1-5, 7.2).", semio_s_plugin_norm_compliance::german_number(format_args!("{share:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", cat::patch_interaction(f_ed, f_rd, share, 1.0)))),
        );
        let mut pl = head(annex, format!("en1994.6.4.patch.{}", b.id), "1993-1-5", "6", bref(b, if entered { "steel.designation" } else { "patchBearingLengthM" }), "Patch loading of the steel web", "Konzentrierte Lasteinleitung in den Stahlsteg")
            .utilization(dim(u), dim(1.0))
            .explanation(lc(
                format!("F_Ed = {:.1} kN, F_Rd = χ_F·ℓ_y·t_w·f_yw/γ_M1 = {:.1} kN (χ_F = {chi:.3}, ℓ_y = {ly:.3} m, λ_F = {lam:.3}); bearing length {:.0} mm and stiffener spacing = lateral restraint spacing assumed.{with_en}", f_ed / 1e3, f_rd / 1e3, bearing * 1e3),
                format!("F_Ed = {} kN, F_Rd = χ_F·ℓ_y·t_w·f_yw/γ_M1 = {} kN (χ_F = {}, ℓ_y = {} m, λ_F = {}); Lasteinleitungslänge {:.0} mm und Steifenabstand = Abstand der seitlichen Halterungen angenommen.{with_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", f_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", f_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{chi:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{ly:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{lam:.3}")), bearing * 1e3),
            ));
        if !entered {
            pl = pl
                .status(if u > 1.0 { CheckStatus::Fail } else { CheckStatus::UnverifiedBasis })
                .explanation(lc(
                    format!("No bearing length is entered (it is {} m). The comparison F_Ed = {:.1} kN, F_Rd = {:.1} kN uses {:.0} mm, an own assumption without a source, so it proves nothing.{with_en}", b.patch_bearing_length_m, f_ed / 1e3, f_rd / 1e3, bearing * 1e3),
                    format!("Keine Lasteinleitungslänge eingegeben (sie ist {} m). Der Vergleich F_Ed = {} kN, F_Rd = {} kN nutzt {:.0} mm, eine eigene Annahme ohne Quelle, und ist daher kein Nachweis.{with_de}", semio_s_plugin_norm_compliance::german_number(b.patch_bearing_length_m), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", f_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", f_rd / 1e3)), bearing * 1e3),
                ))
                .remedy(Remedy::advisory(bref(b, "patchBearingLengthM"), lc("Enter the bearing length of the concentrated force.", "Lasteinleitungslänge der Einzellast eingeben.")));
        }
        if u > 1.0 {
            pl = pl.remedy(section_choice(b, lc("Select a heavier steel section or add web stiffeners.", "Schwereren Stahlquerschnitt wählen oder Stegsteifen anordnen."), |t| both(&t.steel)));
        }
        report.push(pl.build());
    } else {
        report.push(head(annex, format!("en1994.6.4.patch.{}", b.id), "1993-1-5", "6", bref(b, "actions"), "Patch loading of the steel web", "Konzentrierte Lasteinleitung in den Stahlsteg").not_applicable(lc("No concentrated force acts on the beam.", "Auf den Träger wirkt keine Einzellast.")).build());
    }

    if doc.structure_kind == semio_s_artifact_norm_en1994_model::StructureKind::Bridge {
        let lanes = cat::notional_lanes(b.bridge_lanes, b.spacing_m);
        let (mut m_lm, mut v_lm) = (0.0, 0.0);
        for lane in 1..=lanes {
            let (axle, udl) = cat::lm1_lane(annex == AnnexChoice::De, lane);
            let (m, v) = cat::lm1_simple_span_effects(b.span_m, axle, udl);
            m_lm += m;
            v_lm += v;
        }
        let permanent: Vec<CharacteristicAction> = b.actions.iter().filter(|x| x.kind == semio_s_artifact_norm_en1994_model::ActionKind::Permanent).cloned().collect();
        let g = part_en1990::uls_composite(&permanent, b.span_m, b.adjacent_span_m, b.support, b.spacing_m, annex, doc.reliability_class);
        let gamma_q = part_en1990::gamma_q(annex, doc.reliability_class);
        let m_demand = g.m_nm + gamma_q * m_lm;
        let m_rd = cat::plastic_full(&sec, fyd, ys, beff, hc, fcc).m_nm;
        let v_demand = g.v_n + gamma_q * v_lm;
        let v_rd = part_1_1::vertical_shear_resistance_n(b, doc.steel_f_y_pa, annex);
        let util = ratio(m_demand, m_rd).max(ratio(v_demand, v_rd));
        let mut lm = head(annex, format!("en1994.2.lm1.{}", b.id), "1991-2", "4.3.2", bref(b, "spanM"), "Load Model 1 on the girder", "Lastmodell 1 auf dem Hauptträger").ndps(&[AnnexParams::GAMMA_M0, AnnexParams::GAMMA_C, "ndp.en1991.2.lm1-axle-spacing"])
            .utilization(dim(util), dim(1.0))
            .explanation(lc(
                format!("{lanes} notional lane(s) of {:.0} m (the larger of the entered number and the lanes on the girder spacing): M_LM1 = {:.1} kNm, V_LM1 = {:.1} kN (tandem + UDL, simple span); with permanent actions M = {:.1} kNm ≤ M_pl,Rd = {:.1} kNm, V = {:.1} kN ≤ V_pl,Rd = {:.1} kN.", cat::lane_width_m(), m_lm / 1e3, v_lm / 1e3, m_demand / 1e3, m_rd / 1e3, v_demand / 1e3, v_rd / 1e3),
                format!("{lanes} rechnerische Fahrstreifen à {:.0} m (größerer Wert aus Eingabe und Fahrstreifen auf dem Trägerabstand): M_LM1 = {} kNm, V_LM1 = {} kN (Doppelachse + Gleichlast, Einfeldträger); mit ständigen Einwirkungen M = {} kNm ≤ M_pl,Rd = {} kNm, V = {} kN ≤ V_pl,Rd = {} kN.", cat::lane_width_m(), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_lm / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_lm / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_demand / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_demand / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_rd / 1e3))),
            ));
        if util > 1.0 {
            let traffic = |t: &CompositeBeam| {
                let bending = cat::plastic_full(&part_1_1::isection(&t.steel), fyd, ys, beff, hc, fcc).m_nm;
                ratio(m_demand, bending).max(ratio(v_demand, part_1_1::vertical_shear_resistance_n(t, doc.steel_f_y_pa, annex)))
            };
            lm = lm.remedy(section_choice(b, lc("Select a heavier steel section.", "Schwereren Stahlquerschnitt wählen."), traffic));
        }
        report.push(lm.build());
    }
}

/// 🧩 The extension checks of one composite column (load introduction, cl. 6.7.4).
pub(crate) fn column_extensions(report: &mut CheckReport, doc: &En1994Snapshot, col: &CompositeColumn) {
    let annex = doc.annex;
    let n_ed = part_en1990::uls_column(&col.actions, annex, doc.reliability_class).n_n.abs();
    let steel_share = part_column::steel_contribution(col, annex).clamp(0.0, 1.0);
    let from_actions = n_ed * (1.0 - steel_share);
    let (origin_en, origin_de) = if col.introduced_force_n > from_actions { ("N_intro,Ed entered as a design value", "N_intro,Ed als Bemessungswert eingegeben") } else { ("N_intro,Ed = N_Ed·(1 − A_a·f_yd/N_pl,Rd)", "N_intro,Ed = N_Ed·(1 − A_a·f_yd/N_pl,Rd)") };
    let (small_en, small_de) = if col.introduced_force_n > 0.0 && col.introduced_force_n <= from_actions {
        (format!(" The entered force of {:.1} kN is smaller than the one from the actions and does not count.", col.introduced_force_n / 1e3), format!(" Die eingegebene Kraft von {} kN ist kleiner als die aus den Einwirkungen und zählt nicht.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", col.introduced_force_n / 1e3))))
    } else {
        (String::new(), String::new())
    };
    let n_intro = col.introduced_force_n.max(from_actions);
    let transfer = |trial: &CompositeColumn| {
        let contact = part_column::contact(trial);
        let l_v = cat::introduction_length_m(trial.outer_size_m, trial.length_m);
        (contact, l_v, cat::load_introduction(contact.kind, n_intro, contact.perimeter_m, l_v))
    };
    let (contact, l_v, (ed, rd, util)) = transfer(col);
    let mut chk = head(annex, format!("en1994.6.7.4.introduction.{}", col.id), "1994-1-1", "6.7.4", cref(col, "outerSizeM"), "Introduction of loads into the composite column", "Lasteinleitung in die Verbundstütze")
        .utilization(dim(util), dim(1.0))
        .explanation(lc(
            format!("{origin_en} = {:.1} kN over l_v = min(2d, L/3) = {:.2} m and the contact perimeter u = {:.2} m ({}): τ_Ed = {:.3} MPa against τ_Rd = {:.2} MPa (Table 6.6). Shear connectors in the column are not part of this model.{small_en}", n_intro / 1e3, l_v, contact.perimeter_m, contact.en, ed / 1e6, rd / 1e6),
            format!("{origin_de} = {} kN auf l_v = min(2d, L/3) = {} m und dem Kontaktumfang u = {} m ({}): τ_Ed = {} MPa gegen τ_Rd = {} MPa (Tabelle 6.6). Verbundmittel in der Stütze sind nicht Teil dieses Modells.{small_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_intro / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", l_v)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", contact.perimeter_m)), contact.de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", ed / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", rd / 1e6))),
        ));
    if util > 1.0 {
        let grown = (1..=40).map(|step| col.outer_size_m * (1.0 + 0.05 * f64::from(step))).find(|size| transfer(&CompositeColumn { outer_size_m: *size, ..col.clone() }).2 .2 <= 1.0);
        chk = chk.remedy(match grown {
            Some(size) => Remedy::at_least(cref(col, "outerSizeM"), length(col.outer_size_m), length(size), lc("Increase the outer size or add shear connectors in the introduction length.", "Außenabmessung vergrößern oder Verbundmittel in der Einleitungslänge anordnen.")),
            None => Remedy::advisory(cref(col, "outerSizeM"), lc("Add shear connectors in the introduction length; a larger outer size that was tried is not enough.", "Verbundmittel in der Einleitungslänge anordnen; die geprüften größeren Außenabmessungen reichen nicht.")),
        });
    }
    report.push(model_limits::opened(chk.build(), &columns::equivalent_tube(col)));
}

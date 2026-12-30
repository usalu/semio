//! 🏛️ Shell and structure checks: the shell, through-thickness, tension, high-strength, bridge, tower, pile and crane checks. See [`super`].

use super::*;

/// 🥫 Checks the shells and silos, the through-thickness properties, the tension components and the high-strength steels.
pub(super) fn check_shell_and_member_properties(document: &En1993Snapshot, annex: AnnexChoice, params: AnnexParams, scope: Scope<'_>, report: &mut CheckReport) {
    for silo in document.silo_shells.iter().filter(|e| scope.admits("siloShells", &e.id)) {
        let p_h = part_4::janssen_pressure(silo.k, silo.gamma, silo.depth);
        let sigma_ed = part_4::membrane_hoop_stress(p_h, silo.radius, silo.thickness);
        let sigma_rcr = part_1_6::sigma_x_rcr(silo.thickness, silo.radius, 210.0e9);
        let lam = part_1_6::lambda_bar(silo.fy, sigma_rcr);
        let alpha = part_1_6::alpha_imperfection(silo.radius, silo.thickness);
        let chi = part_1_6::chi(lam, alpha);
        let sigma_rd = part_1_6::design_resistance(silo.fy, chi, params);
        let subject = |leaf: &str, en: &str, de: &str| SubjectRef::new(&silo.id, format!("siloShells[id={}].{leaf}", silo.id), loc(en, de));
        let b = CheckResult::assess(
            format!("en1993.1-6.shell.{}", silo.id),
            "DIN EN 1993-1-6",
            ClauseId::new("EN 1993-1-6", "8", "8.5.2"),
            subject("thickness", &format!("Shell {}", silo.id), &format!("Schale {}", silo.id)),
            loc("Meridional buckling resistance of the shell", "Meridianbeulwiderstand der Schale"),
        )
        .annex(annex)
        .ndp(AnnexParams::GAMMA_M1)
        .explanation(loc(
            &format!("σ_x,Rd={:.1} MPa (χ={:.3}). It limits the compression along the meridian, not the hoop tension of the stored solid.", sigma_rd / 1e6, chi),
            &format!("σ_x,Rd={} MPa (χ={}). Er begrenzt den Druck in Meridianrichtung, nicht den Ringzug aus dem Schüttgut.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma_rd / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", chi))),
        ));
        let friction = silo.wall_friction > 0.0 && silo.plan_area > 0.0 && silo.plan_perimeter > 0.0;
        let entered = silo.meridional_stress > 0.0 && silo.length > 0.0 && silo.fabrication_class.as_str().chars().next().is_some();
        report.push(if friction || entered {
            b.informative(stress_pa(sigma_rd)).build()
        } else {
            b.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
                .remedy(Remedy::advisory(subject("wallFriction", "Wall friction", "Wandreibung"), loc("Enter the wall friction, plan area and plan perimeter, or the meridional stress with the shell length and fabrication class: the wall compression is not checked without them.", "Wandreibung, Grundfläche und Grundrissumfang eingeben oder die Meridianspannung mit Schalenlänge und Herstelltoleranzklasse: ohne sie ist der Wanddruck nicht nachgewiesen.")))
                .build()
        });

        let sigma_yd = silo.fy / params.gamma_m0;
        let mut b = CheckResult::assess(
            format!("en1993.4-1.silo.{}", silo.id),
            "DIN EN 1993-4-1",
            ClauseId::new("EN 1993-4-1", "5", "5.3"),
            subject("thickness", &format!("Silo {}", silo.id), &format!("Nachweis: Silo {}", silo.id)),
            loc("Silo wall membrane stress", "Silowand Membranspannung"),
        )
        .annex(annex)
        .ndps(&["ndp.en1993.v-803.1", AnnexParams::GAMMA_M0])
        .utilization(stress_pa(sigma_ed), stress_pa(sigma_yd))
        .explanation(loc(
            &format!("Hoop tension of the full pressure without wall friction σ_θ,Ed={:.1} MPa against f_y/γM0={:.1} MPa.", sigma_ed / 1e6, sigma_yd / 1e6),
            &format!("Ringzug aus dem vollen Druck ohne Wandreibung σ_θ,Ed={} MPa gegen f_y/γM0={} MPa.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma_ed / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma_yd / 1e6))),
        ));
        if sigma_ed > sigma_yd {
            let t_req = silo.thickness * (sigma_ed / sigma_yd);
            b = b.remedy(Remedy::at_least(
                subject("thickness", "Wall thickness", "Wanddicke"),
                length_m(silo.thickness),
                length_m(t_req),
                loc(&format!("Increase thickness to ≥ {:.1} mm.", t_req * 1000.0), &format!("Dicke auf ≥ {} mm erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", t_req * 1000.0)))),
            ));
        }
        report.push(forgotten_entries::open(b, sigma_ed <= sigma_yd, &[forgotten_entries::stored_solid(silo)]).build());
        super::special_parts_checks::check_shell(annex, params, silo, report);
    }

    for member in document.members.iter().filter(|e| scope.admits("memberProperties", &e.id)) {
        super::special_parts_checks::check_member(document, annex, member, report);
    }

    for tc in document.tension_components.iter().filter(|e| scope.admits("tensionComponents", &e.id)) {
        let forces: Vec<(String, f64)> = tc.actions.iter().map(|a| (a.load_case_id.clone(), a.force)).collect();
        let combos = combine_scalar_forces(document, &forces);
        let Peak { value: n_ed, combination_id: gov, ndps: action_ndps } = peak_scalar(&combos, |v| v);
        let slack = peak_scalar(&combos, |v| -v);
        let ((rd, gamma_r), factor_reads) = record_ndp_reads(|| (part_1_11::tension_component_resistance_n(tc.f_uk, tc.f_k), part_1_11::gamma_r()));
        let mut b = CheckResult::assess(
            format!("en1993.1-11.tc.{}", tc.id),
            "DIN EN 1993-1-11",
            ClauseId::new("EN 1993-1-11", "6", "6.2"),
            SubjectRef::new(&tc.id, &format!("tensionComponents[id={}].actions", tc.id), loc(&format!("Cable {}", tc.id), &format!("Zugglied {}", tc.id))),
            loc("Tension component", "Zugglied"),
        )
        .annex(annex)
        .ndps(&action_ndps)
        .ndps(&factor_reads)
        .utilization(force_n(n_ed), force_n(rd))
        .explanation(loc(
            &format!("N_Ed={:.1} kN (gov. {}), F_Rd={:.1} kN.", n_ed / 1000.0, gov, rd / 1000.0),
            &format!("Zugglied N_Ed={} kN (maßgebend {}), F_Rd={} kN.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed / 1000.0)), gov, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", rd / 1000.0))),
        ));
        if slack.value > 0.0 {
            b = b.ndps(&slack.ndps).status(semio_s_plugin_norm_compliance::CheckStatus::Fail).explanation(loc(
                &format!("The component goes slack: {} gives a compression of {:.1} kN, which a tension component cannot carry. Largest tension N_Ed={:.1} kN (gov. {}), F_Rd={:.1} kN.", slack.combination_id, slack.value / 1000.0, n_ed / 1000.0, gov, rd / 1000.0),
                &format!("Das Zugglied wird schlaff: {} ergibt einen Druck von {} kN, den ein Zugglied nicht aufnimmt. Größter Zug N_Ed={} kN (maßgebend {}), F_Rd={} kN.", slack.combination_id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", slack.value / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed / 1000.0)), gov, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", rd / 1000.0))),
            ));
            if let Some(row) = tc.actions.iter().find(|a| document.load_cases.iter().any(|c| c.id == a.load_case_id && c.kind == semio_s_artifact_norm_en1993_model::ActionKind::Permanent)) {
                let required = row.force + slack.value;
                b = b.remedy(Remedy::at_least(
                    SubjectRef::new(&tc.id, &format!("tensionComponents[id={}].actions[id={}].force", tc.id, row.id), loc("Permanent tension", "Ständiger Zug")),
                    force_n(row.force),
                    force_n(required),
                    loc(&format!("Raise the permanent tension (prestress) to at least {:.1} kN.", required / 1000.0), &format!("Ständigen Zug (Vorspannung) auf mindestens {} kN erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", required / 1000.0)))),
                ));
            }
        }
        if n_ed > rd {
            b = b.remedy(Remedy::at_least(
                SubjectRef::new(&tc.id, &format!("tensionComponents[id={}].fK", tc.id), loc("Characteristic resistance", "Charakteristische Tragfähigkeit")),
                force_n(tc.f_k),
                force_n(n_ed),
                loc(
                    &format!("Increase F_k to at least {:.1} kN.", n_ed / 1000.0),
                    &format!("F_k auf mindestens {} kN erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed / 1000.0))),
                ),
            ));
            b = b.remedy(Remedy::at_least(
                SubjectRef::new(&tc.id, &format!("tensionComponents[id={}].fUk", tc.id), loc("Ultimate strength", "Bruchfestigkeit")),
                force_n(tc.f_uk),
                force_n(n_ed * gamma_r),
                loc(
                    &format!("Or raise F_uk to ≥ {:.1} kN.", n_ed * gamma_r / 1000.0),
                    &format!("Oder F_uk auf ≥ {} kN anheben.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed * gamma_r / 1000.0))),
                ),
            ));
        }
        report.push(forgotten_entries::open(b, slack.value <= 0.0 && n_ed <= rd, &[forgotten_entries::tension_actions(tc)]).build());
        super::special_parts_checks::check_tension(document, annex, params, tc, report);
    }

    for material in document.materials.iter().filter(|m| (m.fy >= 460.0e6) && scope.admits("hssMaterials", &m.id)) {
        for member in document.members.iter().filter(|m| m.material_id == material.id) {
            let Some(section) = find_section(document, &member.section_id) else { continue };
            let ((class, w_used), section_reads) = record_ndp_reads(|| {
                let class = part_1_1::section_class_rolled_i(section, material.fy);
                (class, part_1_1::bending_modulus_y(section, class, material.fy))
            });
            let m_rd = part_1_1::bending_resistance_nm(w_used, material.fy, class, params);
            let combinations = combine_member_actions(document, &member.id);
            if let Some(gov) = governing_row(&combinations, "uls", |r| r.action.my.abs()) {
                let mut b = CheckResult::assess(
                    format!("en1993.1-12.hss.{}", member.id),
                    "DIN EN 1993-1-12",
                    ClauseId::new("EN 1993-1-12", "4", "4.1"),
                    subject_member(member, &format!("members[id={}].id", member.id)),
                    loc("HSS bending resistance", "HSS Biegetragfähigkeit"),
                )
                .annex(annex)
                .ndps(&gov.ndps)
                .ndp(AnnexParams::GAMMA_M0)
                .ndps(&section_reads)
                .utilization(moment_nm(gov.action.my.abs()), moment_nm(m_rd))
                .explanation(loc(
                    &format!("M_Ed={:.1} kNm (gov. {}), M_c,Rd={:.1} kNm (class {}).", gov.action.my.abs() / 1000.0, gov.combination_id, m_rd / 1000.0, class),
                    &format!("HSS Biegung M_Ed={} kNm (maßgebend {}), M_c,Rd={} kNm (Klasse {}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", gov.action.my.abs() / 1000.0)), gov.combination_id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_rd / 1000.0)), class),
                ));
                if gov.action.my.abs() > m_rd {
                    let options = next_section_options(section, section.area, section.w_pl_y);
                    if !options.is_empty() {
                        b = b.remedy(Remedy::one_of(
                            subject_member(member, &format!("members[id={}].sectionId", member.id)),
                            options.clone(),
                            loc(
                                &format!("Select stockier section: {}.", options.join(", ")),
                                &format!("Gedrungeneren Querschnitt wählen: {}.", options.join(", ")),
                            ),
                        ));
                    } else {
                        let w_req = gov.action.my.abs() * params.gamma_m0 / material.fy * 1.01;
                        b = b.remedy(Remedy::at_least(
                            subject_member(member, &format!("sections[id={}].wElY", section.id)),
                            moment_nm(section.w_el_y),
                            moment_nm(w_req.max(section.w_el_y)),
                            loc("Increase W_el,y so M_el,Rd covers M_Ed.", "W_el,y erhöhen, damit M_el,Rd die M_Ed deckt."),
                        ));
                    }
                }
                report.push(b.build());
                forgotten_entries::note_zero_actions(report, report.checks.len() - 1, document, &member.id, |_| true);
            }
        }
    }
}

/// 🌉 Checks the bridge, tower, pile and crane runway rules.
pub(super) fn check_bridge_tower_pile_and_crane(document: &En1993Snapshot, annex: AnnexChoice, params: AnnexParams, scope: Scope<'_>, report: &mut CheckReport) {
    for bf in document.bridge_fatigue.iter().filter(|e| scope.admits("bridgeFatigue", &e.id)) {
        let gmf = part_2::fatigue_factor(bf, annex);
        let delta_e2 = part_2::damage_equivalent_stress(bf.lambda, bf.phi2, bf.delta_sigma_p);
        let limit = part_1_9::detail_category_pa(bf.category) / gmf;
        let mut b = CheckResult::assess(
            format!("en1993.2.fat.{}", bf.id),
            "DIN EN 1993-2",
            ClauseId::new("EN 1993-2", "9", "9.5"),
            SubjectRef::new(&bf.id, &format!("bridgeFatigue[id={}].deltaSigmaP", bf.id), loc(&format!("Bridge {}", bf.id), &format!("Brücke {}", bf.id))),
            loc("Bridge damage-equivalent fatigue", "Schädigungsäquivalente Ermüdung Brücke"),
        )
        .annex(annex)
        .ndp(part_2::fatigue_factor_id(bf, annex))
        .utilization(stress_pa(delta_e2), stress_pa(limit))
        .explanation(loc(
            &format!("Δσ_E2={:.1} MPa (λ={:.2}, φ2={:.2}), limit={:.1} MPa.", delta_e2 / 1e6, bf.lambda, bf.phi2, limit / 1e6),
            &format!("Schädigungsäquivalente Δσ_E2={} MPa (λ={}, φ2={}), Grenzwert={} MPa.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", delta_e2 / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", bf.lambda)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", bf.phi2)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limit / 1e6))),
        ));
        if delta_e2 > limit {
            b = b.remedy(Remedy::at_most(
                SubjectRef::new(&bf.id, &format!("bridgeFatigue[id={}].deltaSigmaP", bf.id), loc("Stress range", "Spannungsschwingbreite")),
                stress_pa(bf.delta_sigma_p),
                stress_pa(limit / (bf.lambda * bf.phi2).max(1e-9)),
                loc(
                    &format!("Reduce Δσ_p to at most {:.1} MPa.", limit / (bf.lambda * bf.phi2).max(1e-9) / 1e6),
                    &format!("Δσ_p auf höchstens {} MPa reduzieren.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limit / (bf.lambda * bf.phi2).max(1e-9) / 1e6))),
                ),
            ));
            b = b.remedy(Remedy::one_of(
                SubjectRef::new(&bf.id, &format!("bridgeFatigue[id={}].category", bf.id), loc("Detail category", "Kerbfall")),
                vec!["100".into(), "112".into(), "125".into()],
                loc(
                    &format!("Or improve bridge detail category."),
                    &format!("Oder Brücken-Kerbfall verbessern."),
                ),
            ));
        }
        report.push(forgotten_entries::open(b, delta_e2 <= limit, &[forgotten_entries::stress_range(bf), forgotten_entries::equivalence(bf)]).build());

        if let Some(member) = document.members.iter().find(|m| m.id == bf.member_id) {
            if let (Some(section), Some(material)) = (find_section(document, &member.section_id), find_material(document, &member.material_id)) {
                let combinations = combine_member_actions(document, &member.id);
                let n_rd = part_1_1::axial_resistance_n(section.area, material.fy, params);
                let m_rd = part_1_1::bending_resistance_nm(section.w_pl_y, material.fy, 2, params);
                let utilisation = |r: &CombinedEffects| part_2::bridge_interaction_eta(r.action.n, n_rd, r.action.my, m_rd);
                if let Some(gov) = governing_row(&combinations, "uls", utilisation) {
                    let eta = utilisation(gov);
                    let mut b = CheckResult::assess(
                        format!("en1993.2.int.{}", bf.id),
                        "DIN EN 1993-2",
                        ClauseId::new("EN 1993-2", "6", "6.2"),
                        subject_member(member, &format!("members[id={}].id", member.id)),
                        loc("Bridge member interaction", "Brückenbauteil Interaktion"),
                    )
                    .annex(annex)
                    .ndps(&gov.ndps)
                    .ndp(AnnexParams::GAMMA_M0)
                    .utilization(dimensionless(eta), dimensionless(1.0))
                    .explanation(loc(
                        &format!("Bridge interaction η={:.3} (gov. {}).", eta, gov.combination_id),
                        &format!("Brücken-Interaktion η={} (maßgebende Kombination {}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", eta)), gov.combination_id),
                    ));
                    if eta > 1.0 {
                        let options = next_section_options(section, section.area * eta, section.w_pl_y * eta);
                        b = b.remedy(Remedy::one_of(
                            subject_member(member, &format!("members[id={}].sectionId", member.id)),
                            options.clone(),
                            loc(&format!("Upsize: {}.", options.join(", ")), &format!("Querschnitt vergrößern: {}.", options.join(", "))),
                        ));
                    }
                    report.push(b.build());
                    forgotten_entries::note_zero_actions(report, report.checks.len() - 1, document, &member.id, |_| true);
                }
            }
        }
        super::special_parts_checks::check_bridge(annex, bf, report);
    }

    for tower in document.tower_legs.iter().filter(|e| scope.admits("towerLegs", &e.id)) {
        let Some(member) = document.members.iter().find(|m| m.id == tower.member_id) else { continue };
        let Some(section) = find_section(document, &member.section_id) else { continue };
        let Some(material) = find_material(document, &member.material_id) else { continue };
        if part_1_1::hollow_route_open(section) {
            report.push(
                CheckResult::assess(
                    format!("en1993.3-1.tower.{}", tower.id),
                    "DIN EN 1993-3-1",
                    ClauseId::new("EN 1993-3-1", "6", "6.3"),
                    SubjectRef::new(&tower.id, &format!("sections[id={}].fabrication", section.id), loc(&format!("Tower {}", tower.id), &format!("Turm {}", tower.id))),
                    loc("Tower leg buckling", "Turmstiel Knicken"),
                )
                .annex(annex)
                .explanation(loc(
                    "The buckling curve of Table 6.2 depends on the fabrication route of the hollow section (hot finished: a, a0 for S460; cold formed: c). Choose it on the section; no curve is assumed.",
                    "Die Knickspannungslinie nach Tabelle 6.2 hängt von der Herstellungsart des Hohlprofils ab (warmgefertigt: a, a0 bei S460; kaltgefertigt: c). Herstellungsart am Querschnitt wählen; es wird keine Linie angenommen.",
                )).status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
                .build(),
            );
            continue;
        }
        let forces: Vec<(String, f64)> = tower.actions.iter().map(|a| (a.load_case_id.clone(), a.force)).collect();
        let combos = combine_scalar_forces(document, &forces);
        let (chi, chi_reads) = record_ndp_reads(|| part_1_1::tower_flexural_chi(section, member.buckling_length_y, member.buckling_length_z, material.e_modulus, material.fy));
        let tension_rd = part_1_1::net_tension_resistance_n(section.area, section.area_net, material.fy, material.fu, params) / (tower.force_coefficient.max(0.1) * tower.dynamic_factor.max(0.1)).max(1.0);
        let buckling_rd = part_3::tower_buckling_n(section.area, material.fy, chi, tower.force_coefficient, tower.dynamic_factor, params);
        let (Peak { value: n_ed, combination_id: gov, ndps: action_ndps }, tension) = governing_direction(&combos, buckling_rd, tension_rd);
        let n_rd = if tension { tension_rd } else { buckling_rd };
        let (kind_en, kind_de) = if tension { ("tension", "Zug") } else { ("compression", "Druck") };
        let resistance = if tension { "N_t,Rd=min(A·f_y/γ_M0, 0.9·A_net·f_u/γ_M2)".to_owned() } else { format!("N_b,Rd (χ={chi:.3})") };
        let mut b = CheckResult::assess(
            format!("en1993.3-1.tower.{}", tower.id),
            "DIN EN 1993-3-1",
            ClauseId::new("EN 1993-3-1", "6", "6.3"),
            SubjectRef::new(&tower.id, &format!("towerLegs[id={}].actions", tower.id), loc(&format!("Tower {}", tower.id), &format!("Turm {}", tower.id))),
            loc("Tower leg buckling", "Turmstiel Knicken"),
        )
        .annex(annex)
        .ndps(&action_ndps)
        .ndps(if tension { &[AnnexParams::GAMMA_M0, AnnexParams::GAMMA_M2] } else { &[AnnexParams::GAMMA_M1] })
        .ndps(if tension { &[] } else { &chi_reads })
        .utilization(force_n(n_ed), force_n(n_rd))
        .explanation(loc(
            &format!("N_Ed={:.1} kN {kind_en} (gov. {}), {resistance}={:.1} kN (c_f={:.2}, c_d={:.2} Annex B).", n_ed / 1000.0, gov, n_rd / 1000.0, tower.force_coefficient, tower.dynamic_factor),
            &format!("Turmstiel N_Ed={} kN {kind_de} (maßgebend {}), {}={} kN (c_f={}, c_d={} Anhang B).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed / 1000.0)), gov, semio_s_plugin_norm_compliance::german_number(&resistance), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_rd / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", tower.force_coefficient)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", tower.dynamic_factor))),
        ));
        if n_ed > n_rd {
            let options = next_section_options(section, section.area * n_ed / n_rd.max(1e-9), section.w_pl_y);
            b = b.remedy(Remedy::one_of(
                subject_member(member, &format!("members[id={}].sectionId", member.id)),
                options.clone(),
                loc(&format!("Upsize tower section: {}.", options.join(", ")), &format!("Turmquerschnitt vergrößern: {}.", options.join(", "))),
            ));
            let amplification = (tower.force_coefficient.max(0.1) * tower.dynamic_factor.max(0.1)).max(1.0);
            let required = (amplification * n_rd / n_ed.max(1e-9)) / tower.dynamic_factor.max(0.1);
            if required >= 0.1 && required * tower.dynamic_factor.max(0.1) >= 1.0 {
                b = b.remedy(Remedy::at_most(
                    SubjectRef::new(&tower.id, &format!("towerLegs[id={}].forceCoefficient", tower.id), loc("Force coefficient", "Kraftbeiwert")),
                    dimensionless(tower.force_coefficient),
                    dimensionless(required),
                    loc(&format!("Or reduce force coefficient c_f to {required:.2}."), &format!("Oder Kraftbeiwert c_f auf {} verringern.", semio_s_plugin_norm_compliance::german_number(format_args!("{required:.2}")))),
                ));
            }
        }
        report.push(forgotten_entries::open(b, n_ed <= n_rd, &[forgotten_entries::wind_factors(tower), forgotten_entries::tower_actions(tower)]).build());
        let point = tower_design_point(document, tower);
        if point.my > 0.0 || point.mz > 0.0 {
            let ((class, eta), section_reads) = record_ndp_reads(|| (part_1_1::section_class_rolled_i(section, material.fy), tower_section_eta(section, material, params, &point)));
            let mut nm = CheckResult::assess(
                format!("en1993.3-1.tower.nm.{}", tower.id),
                "DIN EN 1993-1-1",
                ClauseId::new("EN 1993-1-1", "6", "6.2.9"),
                SubjectRef::new(&tower.id, &format!("towerLegs[id={}].actions", tower.id), loc(&format!("Tower {}", tower.id), &format!("Turm {}", tower.id))),
                loc("Tower leg bending and axial force", "Turmstiel Biegung und Normalkraft"),
            )
            .annex(annex)
            .ndps(&point.ndps)
            .ndp(AnnexParams::GAMMA_M0)
            .ndps(&section_reads)
            .utilization(dimensionless(eta), dimensionless(1.0))
            .explanation(loc(
                &format!("N_Ed={:.1} kN (gov. {}), M_y,Ed={:.2} kNm, M_z,Ed={:.2} kNm (gov. {}), section kind {}, class {class}: η={eta:.3} from 6.2.9.", point.n / 1000.0, point.axial_combination, point.my / 1e3, point.mz / 1e3, point.moment_combination, choice_en(section.kind)),
                &format!("N_Ed={} kN (maßgebend {}), M_y,Ed={} kNm, M_z,Ed={} kNm (maßgebend {}), Querschnittsart {}, Klasse {class}: η={} nach 6.2.9.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", point.n / 1000.0)), point.axial_combination, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", point.my / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", point.mz / 1e3)), point.moment_combination, choice_de(section.kind), semio_s_plugin_norm_compliance::german_number(format_args!("{eta:.3}"))),
            ));
            if !(eta <= 1.0) {
                let options = next_section_options(section, section.area * eta.max(1.0), section.w_pl_y * eta.max(1.0));
                nm = if options.is_empty() {
                    nm.remedy(Remedy::at_least(SubjectRef::new(&tower.id, &format!("sections[id={}].area", section.id), loc("Section area", "Querschnittsfläche")), area_m2(section.area), area_m2(section.area * if eta.is_finite() { eta } else { 2.0 }), loc("Increase the tower leg section area.", "Querschnittsfläche des Turmstiels vergrößern.")))
                } else {
                    nm.remedy(Remedy::one_of(subject_member(member, &format!("members[id={}].sectionId", member.id)), options.clone(), loc(&format!("Upsize tower section: {}.", options.join(", ")), &format!("Turmquerschnitt vergrößern: {}.", options.join(", ")))))
                };
            }
            report.push(nm.build());
            forgotten_entries::note_zero_actions(report, report.checks.len() - 1, document, &member.id, |_| true);
        }
        super::special_parts_checks::check_tower(annex, params, tower, report);
    }

    for pile in document.piles.iter().filter(|e| scope.admits("piles", &e.id)) {
        let Some(section) = find_section(document, &pile.section_id) else { continue };
        let Some(material) = find_material(document, &pile.material_id) else { continue };
        let limit = part_5::pile_driving_stress_limit(material.fy);
        let mut b = CheckResult::assess(
            format!("en1993.5.drive.{}", pile.id),
            "DIN EN 1993-5",
            ClauseId::new("EN 1993-5", "2", "2.7"),
            SubjectRef::new(&pile.id, &format!("piles[id={}].drivingStress", pile.id), loc(&format!("Pile {}", pile.id), &format!("Pfahl {}", pile.id))),
            loc("Pile driving stress", "Rammspannung"),
        )
        .annex(annex)
        .ndp("ndp.en1993.5.pile-driving-limit-ratio")
        .utilization(stress_pa(pile.driving_stress), stress_pa(limit))
        .explanation(loc(
            &format!("σ={:.0} MPa, limit 0.9·f_y={:.0} MPa.", pile.driving_stress / 1e6, limit / 1e6),
            &format!("Rammspannung σ={:.0} MPa, Grenze 0.9·f_y={:.0} MPa.", pile.driving_stress / 1e6, limit / 1e6),
        ));
        if pile.driving_stress > limit {
            b = b.remedy(Remedy::at_most(
                SubjectRef::new(&pile.id, &format!("piles[id={}].drivingStress", pile.id), loc("Driving stress", "Rammspannung")),
                stress_pa(pile.driving_stress),
                stress_pa(limit),
                loc(
                    &format!("Reduce driving stress to ≤ {:.0} MPa.", limit / 1e6),
                    &format!("Rammspannung auf ≤ {:.0} MPa reduzieren.", limit / 1e6),
                ),
            ));
        }
        report.push(forgotten_entries::open(b, pile.driving_stress <= limit, &[forgotten_entries::driving(pile)]).build());

        let k_red = part_5::pile_soil_reduction(pile.driving_stress, material.fy, pile.embedded_length, pile.shaft_perimeter);
        let n_rd = part_5::pile_compression_n(section.area, material.fy, k_red, params);
        let forces: Vec<(String, f64)> = pile.actions.iter().map(|a| (a.load_case_id.clone(), a.force)).collect();
        let combos = combine_scalar_forces(document, &forces);
        let Peak { value: n_ed, combination_id: gov, ndps: action_ndps } = peak_scalar(&combos, f64::abs);
        let mut b = CheckResult::assess(
            format!("en1993.5.comp.{}", pile.id),
            "DIN EN 1993-5",
            ClauseId::new("EN 1993-5", "5", "5.3"),
            SubjectRef::new(&pile.id, &format!("piles[id={}].actions", pile.id), loc(&format!("Pile {}", pile.id), &format!("Pfahl {}", pile.id))),
            loc("Pile compression", "Pfahl Druck"),
        )
        .annex(annex)
        .ndps(&action_ndps)
        .ndps(&[AnnexParams::GAMMA_M0, "ndp.en1993.5.pile-driving-limit-ratio", "ndp.en1993.5.pile-full-capacity-driving-ratio"])
        .utilization(force_n(n_ed), force_n(n_rd))
        .explanation(loc(
            &format!("N_Ed={:.1} kN (gov. {}), N_c,Rd={:.1} kN (k_red={:.2} derived from driving/geometry).", n_ed / 1000.0, gov, n_rd / 1000.0, k_red),
            &format!("Pfahl Druck N_Ed={} kN (maßgebend {}), N_c,Rd={} kN (k_red={} aus Rammspannung/Geometrie abgeleitet).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed / 1000.0)), gov, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_rd / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", k_red))),
        ));
        if n_ed > n_rd {
            let options = next_section_options(section, section.area * n_ed / n_rd.max(1e-9), section.w_pl_y);
            b = b.remedy(Remedy::one_of(
                SubjectRef::new(&pile.id, &format!("piles[id={}].sectionId", pile.id), loc("Pile section", "Pfahlquerschnitt")),
                options.clone(),
                loc(&format!("Upsize pile section: {}.", options.join(", ")), &format!("Pfahlquerschnitt vergrößern: {}.", options.join(", "))),
            ));
            let full_capacity_stress = part_5::pile_full_capacity_driving_ratio() * material.fy;
            b = b.remedy(Remedy::at_most(
                SubjectRef::new(&pile.id, &format!("piles[id={}].drivingStress", pile.id), loc("Driving stress", "Rammspannung")),
                stress_pa(pile.driving_stress),
                stress_pa(full_capacity_stress),
                loc(
                    &format!("Or reduce driving stress to at most {:.0} MPa (0.6·f_y) so that k_red is not reduced by driving damage.", full_capacity_stress / 1e6),
                    &format!("Oder Rammspannung auf höchstens {:.0} MPa (0,6·f_y) senken, damit k_red nicht durch Rammschäden gemindert wird.", full_capacity_stress / 1e6),
                ),
            ));
        }
        report.push(forgotten_entries::open(b, n_ed <= n_rd, &[forgotten_entries::driving(pile), forgotten_entries::ground(pile), forgotten_entries::pile_actions(pile)]).build());
        super::special_parts_checks::check_pile(document, annex, params, pile, report);
    }

    for crane in document.crane_runways.iter().filter(|e| scope.admits("craneRunways", &e.id)) {
        let forces: Vec<(String, f64)> = crane.actions.iter().map(|a| (a.load_case_id.clone(), a.force * crane.phi.max(1.0))).collect();
        let combos = combine_scalar_forces(document, &forces);
        let Peak { value: f_ed, combination_id: gov, ndps: action_ndps } = peak_scalar(&combos, f64::abs);
        let l_eff = part_6::effective_length(crane.wheel_contact_length, crane.dispersion);
        let sigma = part_6::wheel_load_web_stress(f_ed, l_eff, crane.web_thickness);
        let limit = crane.fy / params.gamma_m0;
        let mut b = CheckResult::assess(
            format!("en1993.6.crane.{}", crane.id),
            "DIN EN 1993-6",
            ClauseId::new("EN 1993-6", "5", "5.7.1"),
            SubjectRef::new(&crane.id, &format!("craneRunways[id={}].webThickness", crane.id), loc(&format!("Crane {}", crane.id), &format!("Kranbahn {}", crane.id))),
            loc("Crane runway web stress", "Kranbahn Stegspannung"),
        )
        .annex(annex)
        .ndps(&action_ndps)
        .ndp(AnnexParams::GAMMA_M0)
        .utilization(stress_pa(sigma), stress_pa(limit))
        .explanation(loc(
            &format!("σ_oz={:.1} MPa (gov. {}, φ={:.2}), f_y/γ_M0={:.1} MPa.", sigma / 1e6, gov, crane.phi, limit / 1e6),
            &format!("Kranbahn-Stegspannung σ_oz={} MPa (maßgebend {}, φ={}), f_y/γ_M0={} MPa.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma / 1e6)), gov, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", crane.phi)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limit / 1e6))),
        ));
        if sigma > limit {
            let t_req = f_ed / (l_eff * limit);
            b = b.remedy(Remedy::at_least(
                SubjectRef::new(&crane.id, &format!("craneRunways[id={}].webThickness", crane.id), loc("Web thickness", "Stegdicke")),
                length_m(crane.web_thickness),
                length_m(t_req),
                loc(
                    &format!("Increase web thickness to at least {:.1} mm.", t_req * 1000.0),
                    &format!("Stegdicke auf mindestens {} mm erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", t_req * 1000.0))),
                ),
            ));
            b = b.remedy(Remedy::at_most(
                SubjectRef::new(&crane.id, &format!("craneRunways[id={}].phi", crane.id), loc("Dynamic factor", "Dynamikfaktor")),
                dimensionless(crane.phi),
                dimensionless((crane.phi * limit / sigma.max(1e-9)).max(1.0)),
                loc(
                    &format!("Or reduce dynamic factor φ."),
                    &format!("Oder Dynamikfaktor φ verringern."),
                ),
            ));
        }
        report.push(forgotten_entries::open(b, sigma <= limit, &[forgotten_entries::crane_actions(crane)]).build());
        super::special_parts_checks::check_crane(annex, params, crane, report);
    }
}

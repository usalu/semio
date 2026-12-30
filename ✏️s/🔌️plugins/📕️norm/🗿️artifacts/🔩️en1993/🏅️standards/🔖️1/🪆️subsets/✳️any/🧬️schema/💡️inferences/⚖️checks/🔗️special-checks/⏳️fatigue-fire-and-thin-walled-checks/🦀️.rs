//! ⏳️ Fatigue, fire and thin walled checks: the fatigue, fire, cold-formed, stainless and plated panel checks. See [`super`].

use super::*;

/// ⏳ Checks the Palmgren-Miner fatigue details of EN 1993-1-9 and the fire resistance of EN 1993-1-2.
pub(super) fn check_fatigue_and_fire(document: &En1993Snapshot, annex: AnnexChoice, params: AnnexParams, scope: Scope<'_>, report: &mut CheckReport) {
    for fat in document.fatigue_details.iter().filter(|e| scope.admits("fatigueDetails", &e.id)) {
        let gmf = part_1_9::gamma_mf(fat.method, fat.consequence, annex);
        let delta_c = part_1_9::detail_category_pa(fat.category);
        let history: Vec<f64> = fat.stress_history.split_whitespace().filter_map(|v| v.parse::<f64>().ok()).collect();
        let bands: Vec<(f64, f64)> = fat.spectrum.iter().map(|b| (b.delta_sigma, b.cycles)).collect();
        let blocks: Vec<(f64, f64)> = if history.len() >= 2 { crate::clauses::fatigue_fire::rainflow(&history).into_iter().map(|(range, n)| (range * 1e6, n)).collect() } else { Vec::new() };
        let damage_of = |rows: &[(f64, f64)]| part_1_9::miner_damage(rows, delta_c, gmf);
        let counted = if bands.is_empty() || damage_of(&blocks) > damage_of(&bands) { blocks } else { Vec::new() };
        let spectrum = if counted.is_empty() { bands } else { counted.clone() };
        let origin_en = if counted.is_empty() { format!("{} bands", fat.spectrum.len()) } else { format!("{} rainflow blocks of {} history points (ASTM three-point counting, half cycles 0.5)", counted.len(), history.len()) };
        let origin_de = if counted.is_empty() { format!("{} Stufen", fat.spectrum.len()) } else { format!("{} Rainflow-Blöcke aus {} Punkten der Spannungsgeschichte (ASTM-Dreipunktzählung, Halbzyklen 0,5)", counted.len(), history.len()) };
        let damage = part_1_9::miner_damage(&spectrum, delta_c, gmf);
        let mut b = CheckResult::assess(
            format!("en1993.1-9.fat.{}", fat.id),
            "DIN EN 1993-1-9",
            ClauseId::new("EN 1993-1-9", "8", "8"),
            SubjectRef::new(&fat.id, &format!("fatigueDetails[id={}].{}", fat.id, if counted.is_empty() { "spectrum" } else { "stressHistory" }), loc(&format!("Fatigue {}", fat.id), &format!("Ermüdung {}", fat.id))),
            loc("Fatigue Palmgren-Miner damage", "Ermüdungsschädigung Palmgren-Miner"),
        )
        .annex(annex)
        .ndp(part_1_9::gamma_mf_id(fat.method, fat.consequence))
        .utilization(dimensionless(damage), dimensionless(1.0))
        .explanation(loc(
            &format!("D={:.3} (Σ n_i/N_i, cat. {}, γ_Mf={}, {origin_en}).", damage, fat.category, gmf),
            &format!("Schädigung D={} (Σ n_i/N_i, Kerbfall {}, γ_Mf={}, {origin_de}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", damage)), fat.category, german(gmf)),
        ));
        if damage > 1.0 {
            let cats = [80u8, 90, 100, 112, 125, 140, 160];
            let options: Vec<String> = cats.iter().filter(|c| {
                part_1_9::miner_damage(&spectrum, part_1_9::detail_category_pa(**c), gmf) <= 1.0
            }).map(|c| c.to_string()).collect();
            if !options.is_empty() {
                b = b.remedy(Remedy::one_of(
                    SubjectRef::new(&fat.id, &format!("fatigueDetails[id={}].category", fat.id), loc("Detail category", "Kerbfall")),
                    options.clone(),
                    loc(
                        &format!("Improve detail category to one of: {}.", options.join(", ")),
                        &format!("Kerbfall verbessern auf eine von: {}.", options.join(", ")),
                    ),
                ));
            }
            if let Some(peak) = fat.spectrum.iter().filter(|_| counted.is_empty()).max_by(|a, b| a.delta_sigma.partial_cmp(&b.delta_sigma).unwrap()) {
                let ds_req = peak.delta_sigma / damage.max(1.0).powf(1.0 / 3.0);
                b = b.remedy(Remedy::at_most(
                    SubjectRef::new(&fat.id, &format!("fatigueDetails[id={}].spectrum[id={}].deltaSigma", fat.id, peak.id), loc("Stress range", "Spannungsschwingbreite")),
                    stress_pa(peak.delta_sigma),
                    stress_pa(ds_req),
                    loc(
                        &format!("Reduce peak Δσ to at most {:.1} MPa.", ds_req / 1e6),
                        &format!("Spitzen-Δσ auf höchstens {} MPa reduzieren.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", ds_req / 1e6))),
                    ),
                ));
            }
        }
        report.push(forgotten_entries::open(b, damage <= 1.0, &[forgotten_entries::bands(fat)]).build());
    }

    for fire in document.fire_exposures.iter().filter(|e| scope.admits("fireExposures", &e.id)) {
        let rating = part_1_2::parse_rating(fire.rating.as_str());
        let (theta_a, heating_reads) = record_ndp_reads(|| fire_steel_temperature(document, fire));
        let (theta_cr, critical_reads) = record_ndp_reads(|| fire_critical_temperature(document, fire));
        let (t_req, required_reads) = record_ndp_reads(|| part_1_2::required_protection_thickness(fire_steel(document, fire), rating, fire.section_factor, theta_cr, fire.protection_conductivity, fire.protection_density, fire.protection_specific_heat, thickest_protection(document, fire)));
        let fire_member = document.members.iter().find(|m| m.id == fire.member_id);
        let fire_section = fire_member.and_then(|m| find_section(document, &m.section_id));
        let fy_fire = fire_member.and_then(|m| find_material(document, &m.material_id)).map(|m| m.fy).unwrap_or(355.0e6);
        let lambda_member = match (fire_member, fire_section) {
            (Some(m), Some(sec)) => {
                let about = |length: f64, inertia: f64| part_1_1::lambda_bar(length, part_1_1::radius_of_gyration(inertia, sec.area), 210.0e9, fy_fire);
                let twist = (sec.area * fy_fire / part_1_1::twisting_critical_force(sec, m.buckling_length_y, m.buckling_length_z, 210.0e9, 210.0e9 / 2.6)).sqrt();
                about(m.buckling_length_y, sec.iy).max(about(m.buckling_length_z, sec.iz)).max(twist)
            }
            _ => 0.0,
        };
        let ((ky, ke, chi_fi), reduction_reads) = record_ndp_reads(|| (part_1_2::k_y_theta(theta_a), part_1_2::k_e_theta(theta_a), part_1_2::chi_fi(lambda_member, theta_a, fy_fire)));

        let b = CheckResult::assess(
            format!("en1993.1-2.prot.{}", fire.id),
            "DIN EN 1993-1-2",
            ClauseId::new("EN 1993-1-2", "4", "4.2.5"),
            SubjectRef::new(&fire.id, &format!("fireExposures[id={}].protectionThickness", fire.id), loc(&format!("Fire {}", fire.id), &format!("Brandschutz {}", fire.id))),
            loc("Fire protection thickness", "Brandschutzdicke"),
        )
        .annex(annex)
        .ndps(&critical_reads)
        .ndps(&required_reads);
        let protection = || SubjectRef::new(&fire.id, &format!("fireExposures[id={}].protectionThickness", fire.id), loc("Protection thickness", "Brandschutzdicke"));
        let load_level = || part_1_2::sufficient_load_level(fire.mu0, theta_a).filter(|_| !fire_class4(document, fire)).map(|mu| {
            Remedy::at_most(
                SubjectRef::new(&fire.id, &format!("fireExposures[id={}].mu0", fire.id), loc("Load level μ0", "Ausnutzung μ0")),
                dimensionless(fire.mu0),
                dimensionless(mu),
                loc(
                    &format!("Reduce cold utilization μ₀ from {:.2} to at most {:.2}.", fire.mu0, mu),
                    &format!("Kaltausnutzung μ₀ von {} auf höchstens {} senken.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", fire.mu0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", mu))),
                ),
            )
        });
        let other_protection = || Remedy::advisory(
            SubjectRef::new(&fire.id, &format!("fireExposures[id={}].protectionConductivity", fire.id), loc("Conductivity of the protection", "Wärmeleitfähigkeit der Bekleidung")),
            loc("Choose a protection material with a lower conductivity or a section with a smaller section factor.", "Bekleidung mit kleinerer Wärmeleitfähigkeit oder Querschnitt mit kleinerem Profilfaktor wählen."),
        );
        let b = match t_req {
            Some(t_req) => {
                let holds = fire.protection_thickness + 1e-9 >= t_req;
                let b = b.minimum(length_m(fire.protection_thickness), length_m(t_req)).explanation(loc(
                    &format!("t_p={:.0} mm, required={:.0} mm (§4.2.5 incremental, Am/V={:.0} m⁻¹, θ_a={:.0} °C).", fire.protection_thickness * 1000.0, t_req * 1000.0, fire.section_factor, theta_a),
                    &format!("t_p={:.0} mm, erforderlich={:.0} mm (§4.2.5 inkrementell, Am/V={:.0} m⁻¹, θ_a={:.0} °C).", fire.protection_thickness * 1000.0, t_req * 1000.0, fire.section_factor, theta_a),
                ));
                let b = if holds {
                    b
                } else {
                    b.remedy(Remedy::at_least(
                        protection(),
                        length_m(fire.protection_thickness),
                        length_m(t_req),
                        loc(
                            &format!("Increase protection from {:.0} mm to at least {:.0} mm.", fire.protection_thickness * 1000.0, t_req * 1000.0),
                            &format!("Brandschutz von {:.0} mm auf mindestens {:.0} mm erhöhen.", fire.protection_thickness * 1000.0, t_req * 1000.0),
                        ),
                    ))
                };
                forgotten_entries::open(b, holds, &[forgotten_entries::protection(fire)]).build()
            }
            None => {
                let thickest = thickest_protection(document, fire);
                let theta = part_1_2::steel_temperature_c(fire_steel(document, fire), rating, fire.section_factor, fire.protection_thickness, fire.protection_conductivity, fire.protection_density, fire.protection_specific_heat);
                let b = b.minimum(temperature_c(theta_cr), temperature_c(theta)).status(semio_s_plugin_norm_compliance::CheckStatus::Fail).explanation(loc(
                    &format!("No thickness of this protection up to {:.0} mm keeps the steel below θ_a,cr={theta_cr:.0} °C; with t_p={:.0} mm it reaches {theta:.0} °C (§4.2.5 incremental, Am/V={:.0} m⁻¹).", thickest * 1000.0, fire.protection_thickness * 1000.0, fire.section_factor),
                    &format!("Keine Dicke dieser Bekleidung bis {:.0} mm hält den Stahl unter θ_a,cr={theta_cr:.0} °C; mit t_p={:.0} mm erreicht er {theta:.0} °C (§4.2.5 inkrementell, Am/V={:.0} m⁻¹).", thickest * 1000.0, fire.protection_thickness * 1000.0, fire.section_factor),
                ));
                rated_in_celsius(b.remedy(other_protection()).build(), theta, theta_cr)
            }
        };
        report.push(b);

        let mut b = CheckResult::assess(
            format!("en1993.1-2.theta.{}", fire.id),
            "DIN EN 1993-1-2",
            ClauseId::new("EN 1993-1-2", "4", "4.2.4"),
            SubjectRef::new(&fire.id, &format!("fireExposures[id={}].mu0", fire.id), loc(&format!("Fire {}", fire.id), &format!("Brand {}", fire.id))),
            loc("Critical steel temperature", "Kritische Stahltemperatur"),
        )
        .annex(annex)
        .ndps(&heating_reads)
        .ndps(&critical_reads)
        .minimum(temperature_c(theta_cr), temperature_c(theta_a))
        .explanation(loc(
            &format!("θ_a,cr={:.0} °C ≥ θ_a={:.0} °C (μ₀={:.2}, k_y,θ={:.2}, k_E,θ={:.2}, χ_fi={:.2}).", theta_cr, theta_a, fire.mu0, ky, ke, chi_fi),
            &format!("Kritische Stahltemperatur θ_a,cr={:.0} °C ≥ berechnete θ_a={:.0} °C (Ausnutzung μ₀={}, Abminderung k_y,θ={}, k_E,θ={}, χ_fi={}).", theta_cr, theta_a, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", fire.mu0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", ky)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", ke)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", chi_fi))),
        ));
        if theta_cr + 1e-6 < theta_a {
            let thicker = t_req.filter(|t_req| *t_req > fire.protection_thickness).map(|t_req| {
                Remedy::at_least(
                    protection(),
                    length_m(fire.protection_thickness),
                    length_m(t_req),
                    loc(
                        &format!("Or increase protection to at least {:.0} mm.", t_req * 1000.0),
                        &format!("Oder Brandschutz auf mindestens {:.0} mm erhöhen.", t_req * 1000.0),
                    ),
                )
            });
            let changes: Vec<Remedy> = load_level().into_iter().chain(thicker).collect();
            let changes = if changes.is_empty() { vec![other_protection()] } else { changes };
            b = changes.into_iter().fold(b, |b, change| b.remedy(change));
        }
        report.push(rated_in_celsius(forgotten_entries::open(b, theta_cr + 1e-6 >= theta_a, &[forgotten_entries::protection(fire)]).build(), theta_a, theta_cr));

        if let (Some(member), Some(section)) = (fire_member, fire_section) {
            let rows = combine_member_actions(document, &member.id);
            let n_ed = uls_rows(&rows).iter().map(|r| r.action.n).fold(0.0_f64, f64::max);
            if n_ed > 0.0 {
                let (eta_fi, eta_reads) = record_ndp_reads(|| fire_load_reduction(document, &member.id));
                let n_fi_ed = eta_fi * n_ed;
                let n_b_fi = crate::clauses::fatigue_fire::n_b_fi_t_rd(chi_fi, section.area, ky, fy_fire, 1.0);
                let mut nfi =
                    CheckResult::assess(
                        format!("en1993.1-2.nfi.{}", fire.id),
                        "DIN EN 1993-1-2",
                        ClauseId::new("EN 1993-1-2", "4", "4.2.3.2"),
                        SubjectRef::new(&fire.id, &format!("fireExposures[id={}].designTemperature", fire.id), loc(&format!("Fire {}", fire.id), &format!("Brand {}", fire.id))),
                        loc("Buckling resistance in fire", "Knickwiderstand im Brandfall"),
                    )
                    .annex(annex)
                    .ndps(&uls_ndps(&rows))
                    .ndps(&heating_reads)
                    .ndps(&reduction_reads)
                    .ndps(&eta_reads)
                    .utilization(force_n(n_fi_ed), force_n(n_b_fi))
                    .explanation(loc(
                        &format!("N_fi,Ed={eta_fi:.2}·N_Ed={:.1} kN, N_b,fi,t,Rd={:.1} kN (χ_fi={:.3}, k_y,θ={:.3}, λ̄={:.2}, the largest of bending about both axes and buckling with twist).", n_fi_ed / 1000.0, n_b_fi / 1000.0, chi_fi, ky, lambda_member),
                        &format!("N_fi,Ed={}·N_Ed={} kN, N_b,fi,t,Rd={} kN (χ_fi={}, k_y,θ={}, λ̄={}, der größte Wert aus Biegeknicken um beide Achsen und Knicken mit Verdrehung).", semio_s_plugin_norm_compliance::german_number(format_args!("{eta_fi:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_fi_ed / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_b_fi / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", chi_fi)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", ky)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", lambda_member))),
                    ));
                if !(n_fi_ed <= n_b_fi) {
                    let k = if (n_fi_ed / n_b_fi).is_finite() { n_fi_ed / n_b_fi } else { 2.0 };
                    nfi = nfi.remedy(Remedy::at_least(
                        SubjectRef::new(&member.id, &format!("sections[id={}].area", section.id), loc("Section area", "Querschnittsfläche")),
                        area_m2(section.area),
                        area_m2(section.area * k),
                        loc(&format!("Increase the section area to about {:.1} cm² (first estimate) or protect the member against fire.", section.area * k * 1e4), &format!("Querschnittsfläche auf etwa {} cm² erhöhen (erste Schätzung) oder das Bauteil brandschutztechnisch bekleiden.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", section.area * k * 1e4)))),
                    ));
                }
                report.push(forgotten_entries::open(nfi, n_fi_ed <= n_b_fi, &[forgotten_entries::protection(fire)]).build());
                forgotten_entries::note_zero_actions(report, report.checks.len() - 1, document, &member.id, |_| true);
            }
        }
        super::special_parts_checks::check_stainless_fire(document, annex, fire, report);
    }
}

/// 🧊 Checks the cold-formed members, the stainless members and the plated panels.
pub(super) fn check_cold_formed_stainless_and_plated(document: &En1993Snapshot, annex: AnnexChoice, params: AnnexParams, scope: Scope<'_>, report: &mut CheckReport) {
    for cf in document.cold_formed_members.iter().filter(|e| scope.admits("coldFormedMembers", &e.id)) {
        check_cold_formed_section(cf, annex, report);
        let forces: Vec<(String, f64)> = cf.actions.iter().map(|a| (a.load_case_id.clone(), a.force)).collect();
        let combos = combine_scalar_forces(document, &forces);
        let Peak { value: n_ed, combination_id: gov, ndps: action_ndps } = peak_scalar(&combos, f64::abs);
        let ((lp, rho), rho_reads) = record_ndp_reads(|| {
            let lp = part_1_3::lambda_p(cf.b_bar, cf.thickness, cf.fy, cf.k_sigma);
            (lp, part_1_3::reduction_factor(lp, cf.psi))
        });
        let n_eff = rho * cf.gross_resistance;
        let mut b = CheckResult::assess(
            format!("en1993.1-3.cf.{}", cf.id),
            "DIN EN 1993-1-3",
            ClauseId::new("EN 1993-1-3", "5", "5.5.2"),
            SubjectRef::new(&cf.id, &format!("coldFormedMembers[id={}].thickness", cf.id), loc(&format!("CF {}", cf.id), &format!("Kaltprofil {}", cf.id))),
            loc("Cold-formed effective section", "Kaltprofil wirksamer Querschnitt"),
        )
        .annex(annex)
        .ndps(&action_ndps)
        .ndps(&rho_reads)
        .utilization(force_n(n_ed), force_n(n_eff))
        .explanation(loc(
            &format!("N_Ed={:.1} kN (gov. {}), N_eff,Rd={:.1} kN (ρ={:.3}, λ_p={:.3}).", n_ed / 1000.0, gov, n_eff / 1000.0, rho, lp),
            &format!("Kaltprofil N_Ed={} kN (maßgebend {}), N_eff,Rd={} kN (ρ={}, λ_p={}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed / 1000.0)), gov, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_eff / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", rho)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", lp))),
        ));
        if n_ed > n_eff {
            let t_req = cf.thickness * (n_ed / n_eff.max(1e-9)).sqrt();
            b = b.remedy(Remedy::at_least(
                SubjectRef::new(&cf.id, &format!("coldFormedMembers[id={}].thickness", cf.id), loc("Thickness", "Dicke")),
                length_m(cf.thickness),
                length_m(t_req),
                loc(
                    &format!("Increase thickness from {:.2} mm to at least {:.2} mm.", cf.thickness * 1000.0, t_req * 1000.0),
                    &format!("Dicke von {} mm auf mindestens {} mm erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", cf.thickness * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", t_req * 1000.0))),
                ),
            ));
            let gr_req = n_ed / rho.max(1e-9);
            b = b.remedy(Remedy::at_least(
                SubjectRef::new(&cf.id, &format!("coldFormedMembers[id={}].grossResistance", cf.id), loc("Gross resistance", "Bruttotragfähigkeit")),
                force_n(cf.gross_resistance),
                force_n(gr_req),
                loc(
                    &format!("Or raise gross resistance to ≥ {:.1} kN.", gr_req / 1000.0),
                    &format!("Oder Bruttotragfähigkeit auf ≥ {} kN anheben.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", gr_req / 1000.0))),
                ),
            ));
        }
        report.push(forgotten_entries::held_open(
            forgotten_entries::open(b, n_ed <= n_eff, &[forgotten_entries::cold_formed_actions(cf)]).build(),
            "only the section is checked; the buckling of a compressed sheet or member over its span (EN 1993-1-3, 6.2) is not checked here",
            "nur der Querschnitt ist nachgewiesen; das Knicken eines gedrückten Blechs oder Stabes über seine Stützweite (EN 1993-1-3, 6.2) wird hier nicht nachgewiesen",
        ));
        if cf.psi == 0.0 && n_ed <= n_eff && n_ed > record_ndp_reads(|| part_1_3::reduction_factor(lp, 1.0)).0 * cf.gross_resistance {
            if let Some(check) = report.checks.last_mut() {
                stand_ins::disclose(check, &[stand_ins::stress_ratio(&cf.id)]);
            }
        }
        super::special_parts_checks::check_cold_formed(document, annex, params, cf, n_ed, &[action_ndps.as_slice(), rho_reads.as_slice()].concat(), n_eff, report);
    }

    for material in document.materials.iter().filter(|m| m.kind == semio_s_artifact_norm_en1993_model::MaterialKind::Stainless && scope.admits("stainlessMaterials", &m.id)) {
        for member in document.members.iter().filter(|m| m.material_id == material.id) {
            let Some(section) = find_section(document, &member.section_id) else { continue };
            let ((m_rd, gamma_m0), factor_reads) = record_ndp_reads(|| (part_1_4::bending_resistance_nm(section.w_pl_y, material.fy), part_1_4::gamma_m0()));
            let combinations = combine_member_actions(document, &member.id);
            if let Some(gov) = governing_row(&combinations, "uls", |r| r.action.my.abs()) {
                let mut b = CheckResult::assess(
                    format!("en1993.1-4.ss.{}", member.id),
                    "DIN EN 1993-1-4",
                    ClauseId::new("EN 1993-1-4", "6", "6"),
                    subject_member(member, &format!("members[id={}].id", member.id)),
                    loc("Stainless bending", "Nichtrostender Stahl Biegung"),
                )
                .annex(annex)
                .ndps(&gov.ndps)
                .ndps(&factor_reads)
                .utilization(moment_nm(gov.action.my.abs()), moment_nm(m_rd))
                .explanation(loc(
                    &format!("M_Ed={:.1} kNm (gov. {}), M_Rd={:.1} kNm (γ_M={gamma_m0}).", gov.action.my.abs() / 1000.0, gov.combination_id, m_rd / 1000.0),
                    &format!("Edelstahl Biegung M_Ed={} kNm (maßgebend {}), M_Rd={} kNm (γ_M={}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", gov.action.my.abs() / 1000.0)), gov.combination_id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", m_rd / 1000.0)), german(gamma_m0)),
                ));
                if gov.action.my.abs() > m_rd {
                    let grades = ["1.4404", "1.4462"].iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
                    b = b.remedy(Remedy::one_of(
                        subject_member(member, &format!("materials[id={}].grade", material.id)),
                        grades.clone(),
                        loc(
                            &format!("Increase stainless grade; options: {}.", grades.join(", ")),
                            &format!("Edelstahlgüte erhöhen; Optionen: {}.", grades.join(", ")),
                        ),
                    ));
                }
                report.push(b.build());
                forgotten_entries::note_zero_actions(report, report.checks.len() - 1, document, &member.id, |_| true);
            }
        }
    }

    for panel in document.plated_panels.iter().filter(|e| scope.admits("platedPanels", &e.id)) {
        let forces: Vec<(String, f64)> = panel.actions.iter().map(|a| (a.load_case_id.clone(), a.force)).collect();
        let combos = combine_scalar_forces(document, &forces);
        let ((lp, compression_rd), rho_reads) = record_ndp_reads(|| {
            let lp = part_1_5::lambda_p(panel.b, panel.thickness, panel.fy, panel.k_sigma);
            (lp, part_1_5::local_buckling_stress_rd(panel.fy, lp, params))
        });
        let tension_rd = panel.fy / params.gamma_m0;
        let (Peak { value: sigma_ed, combination_id: gov, ndps: action_ndps }, tension) = governing_direction(&combos, compression_rd, tension_rd);
        let rd = if tension { tension_rd } else { compression_rd };
        let mut b = CheckResult::assess(
            format!("en1993.1-5.plate.{}", panel.id),
            "DIN EN 1993-1-5",
            ClauseId::new("EN 1993-1-5", "4", "4.1"),
            SubjectRef::new(&panel.id, &format!("platedPanels[id={}].thickness", panel.id), loc(&format!("Plate {}", panel.id), &format!("Beulblech {}", panel.id))),
            loc("Plate buckling", "Plattenbeulen"),
        )
        .annex(annex)
        .ndps(&action_ndps)
        .ndp(AnnexParams::GAMMA_M0)
        .ndps(&rho_reads)
        .utilization(stress_pa(sigma_ed), stress_pa(rd))
        .explanation(loc(
            &format!("σ_Ed={:.1} MPa (gov. {}), σ_c,Rd={:.1} MPa (λ_p={:.3}).", sigma_ed / 1e6, gov, rd / 1e6, lp),
            &format!("Plattenbeulen σ_Ed={} MPa (maßgebend {}), σ_c,Rd={} MPa (λ_p={}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma_ed / 1e6)), gov, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", rd / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", lp))),
        ));
        if sigma_ed > rd {
            let t_req = panel.thickness * (sigma_ed / rd.max(1e-9)).sqrt();
            b = b.remedy(Remedy::at_least(
                SubjectRef::new(&panel.id, &format!("platedPanels[id={}].thickness", panel.id), loc("Thickness", "Dicke")),
                length_m(panel.thickness),
                length_m(t_req),
                loc(
                    &format!("Increase plate thickness to at least {:.1} mm.", t_req * 1000.0),
                    &format!("Blechdicke auf mindestens {} mm erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", t_req * 1000.0))),
                ),
            ));
            b = b.remedy(Remedy::at_most(
                SubjectRef::new(&panel.id, &format!("platedPanels[id={}].b", panel.id), loc("Panel width", "Blechbreite")),
                length_m(panel.b),
                length_m(panel.b * (rd / sigma_ed.max(1e-9)).sqrt()),
                loc(
                    &format!("Or reduce panel width b."),
                    &format!("Oder Blechbreite b verringern."),
                ),
            ));
        }
        report.push(forgotten_entries::open(b, sigma_ed <= rd, &[forgotten_entries::plate_actions(panel)]).build());
        super::special_parts_checks::check_plated(annex, params, panel, report);
    }
}

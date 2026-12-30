//! 🌡️ DIN 4108-6 and EN ISO 6946 of the compliance checks: the bridged U-value and the U-value checks. See [`super`].

//#region 🔖️ComplianceHelpers
// #region 🔖️Part6
use crate::*;

/// 📉️ Bridged U' = U + Σ(ψ·l)/A [W/(m²K)].
pub fn u_with_bridges(u: f64, psi_l: f64, area_m2: f64) -> f64 {
    if area_m2 <= 0.0 {
        return f64::INFINITY;
    }
    u + psi_l / area_m2
}

/// ✅️ EN ISO 6946 U including §6.7 and Annex F / fastener / inverted-roof ΔU against the U-value of a component with the Table 3 resistance and its surface resistances: a derived comparison without a known clause, so its result is never a verdict; only an impossible entry fails.
pub fn check_u_value(element: &EnvelopeElement, usage: &str, t_int_c: f64) -> CheckResult {
    let subject = SubjectRef::new(
        &element.id,
        entity_path("elements", &element.id),
        loc(&format!("Element {}", element.id), &format!("Bauteil {}", element.id)),
    );
    if element.kind == "window" || element.kind == "door" || element.layers.is_empty() {
        return CheckResult::assess(
            format!("din4108-6.u.{}", element.id),
            "EN ISO 6946",
            ClauseId::new("EN ISO 6946", "§6", "6.1"),
            subject,
            loc("Thermal transmittance U with ΔU corrections", "Wärmedurchgangskoeffizient U mit ΔU-Korrekturen"),
        )
        .not_applicable(no_comparison_reason(element, loc("No opaque ISO 6946 stack.", "Kein opaker ISO-6946-Aufbau.")))
        .annex(AnnexChoice::De)
        .build();
    }
    if let Some(gap) = delta_u_gap(element) {
        return gap.check(format!("din4108-6.u.{}", element.id), "EN ISO 6946", ClauseId::new("EN ISO 6946", "§6", "6.1"), loc("Thermal transmittance U with ΔU corrections", "Wärmedurchgangskoeffizient U mit ΔU-Korrekturen"));
    }
    let inhomogeneous = element.layers.iter().any(|layer| !layer.segments.is_empty());
    let delta = element.delta_u_g + element.delta_u_f + element.delta_u_r;
    let (zero_note, zero_note_de) = zero_correction_note(element);
    if !inhomogeneous && delta.abs() < 1e-12 {
        return CheckResult::assess(
            format!("din4108-6.u.{}", element.id),
            "EN ISO 6946",
            ClauseId::new("EN ISO 6946", "§6", "6.1"),
            subject,
            loc("Thermal transmittance U with ΔU corrections", "Wärmedurchgangskoeffizient U mit ΔU-Korrekturen"),
        )
        .not_applicable(loc(
            &format!("Homogeneous stack without ΔU_g/ΔU_f/ΔU_r — covered by DIN 4108-2 Table 3 R_min.{zero_note}"),
            &format!("Homogener Aufbau ohne ΔU_g/ΔU_f/ΔU_r — durch DIN 4108-2 Tabelle 3 R_min abgedeckt.{zero_note_de}"),
        ))
        .annex(AnnexChoice::De)
        .build();
    }
    if let Some(gap) = resistance_gap(element) {
        return gap.check(format!("din4108-6.u.{}", element.id), "EN ISO 6946", ClauseId::new("EN ISO 6946", "§6", "6.1"), loc("Thermal transmittance U with ΔU corrections", "Wärmedurchgangskoeffizient U mit ΔU-Korrekturen"));
    }
    let (r_si, r_se) = surface_resistances_inclined(&element.kind, &element.adjacent, element.inclination_deg);
    let r = total_resistance(&element.layers, r_si, r_se);
    let u = u_value(r) + delta;
    let mass = part_2::surface_mass_kg_m2(&element.layers);
    let (r_min, rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_2::table3_r_min(&element.kind, &element.adjacent, usage, t_int_c, mass));
    let u_max = if r_min > 0.0 { u_value(r_si + r_se + r_min) } else { f64::INFINITY };
    let (zero_note, zero_note_de) = if u <= u_max { (zero_note, zero_note_de) } else { (String::new(), String::new()) };
    let clause = if inhomogeneous { "6.7" } else { "6.1" };
    let (note_en, note_de) = combined_method_warning(&element.layers, r_si, r_se).map_or_else(Default::default, |note| (note.en, note.de));
    let (derived, derived_de) = derived_comparison_note(u > u_max);
    let mut builder = CheckResult::assess(
        format!("din4108-6.u.{}", element.id),
        "EN ISO 6946",
        ClauseId::new("EN ISO 6946", "§6", clause),
        subject.clone(),
        loc("Thermal transmittance U with ΔU corrections", "Wärmedurchgangskoeffizient U mit ΔU-Korrekturen"),
    )
    .utilization(Quantity::u_value_w_m2k(u), Quantity::u_value_w_m2k(u_max))
    .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
    .annex(AnnexChoice::De)
    .ndps(&rows)
    .explanation(loc(
        &format!(
            "U+ΔU = {u:.3} (ΔU_g={:.3}/f={:.3}/r={:.3}, orient={:.0}°, incl={:.0}°, zone={}) vs U_max = {u_max:.3}.{derived}{note_en}{zero_note}",
            element.delta_u_g, element.delta_u_f, element.delta_u_r, element.orientation_deg, element.inclination_deg, element.zone_id
        ),
        &format!("U+ΔU = {} (ΔU_g={}/f={}/r={}, Orient={:.0}°, Neigung={:.0}°, Zone={}) gegenüber U_max = {}.{derived_de}{note_de}{zero_note_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{u:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", element.delta_u_g)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", element.delta_u_f)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", element.delta_u_r)), element.orientation_deg, element.inclination_deg, element.zone_id, semio_s_plugin_norm_compliance::german_number(format_args!("{u_max:.3}"))),
    ));
    if u > u_max {
        let r_need = u_value(u_max - delta).max(r_si + r_se + r_min);
        if let Some((idx, d_req)) = required_insulation_thickness(&element.layers, r_si, r_se, r_need).filter(|_| delta < u_max) {
            let layer = &element.layers[idx];
            builder = builder.remedy(Remedy::at_least(
                SubjectRef::new(
                    &element.id,
                    layer_field_path(&element.id, &layer.id, "thicknessM"),
                    loc(&format!("Insulation {}", layer.id), &format!("Dämmung {}", layer.id)),
                ),
                Quantity::length_m(layer.thickness_m),
                Quantity::length_m(d_req),
                loc(
                    &format!("Increase insulation '{}' to ≥ {:.0} mm so U+ΔU ≤ {u_max:.3} W/(m²K).", layer.id, d_req * 1000.0),
                    &format!("Dämmstärke '{}' auf ≥ {:.0} mm erhöhen, damit U+ΔU ≤ {} W/(m²K).", layer.id, d_req * 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{u_max:.3}"))),
                ),
            ));
        }
    }
    builder.build()
}

/// ✅️ Building bridges allocated onto each opaque element: U′ = U + Σ(ψ·l)/A_opaque_total·share, against the U-value of a component with the Table 3 resistance and its surface resistances: a derived comparison without a known clause, so its result is never a verdict; only an impossible entry fails.
pub fn check_u_prime(element: &EnvelopeElement, bridges: &[ThermalBridge], elements: &[EnvelopeElement], usage: &str, t_int_c: f64) -> CheckResult {
    let subject = SubjectRef::new(
        &element.id,
        entity_path("elements", &element.id),
        loc(&format!("Element {}", element.id), &format!("Bauteil {}", element.id)),
    );
    if element.kind == "window" || element.kind == "door" || element.layers.is_empty() || bridges.is_empty() {
        return CheckResult::assess(
            format!("din4108-6.u-prime.{}", element.id),
            "DIN 4108 Bbl.2",
            no_clause(),
            subject,
            loc("Element U′ with thermal bridges", "Bauteil-U′ mit Wärmebrücken"),
        )
        .not_applicable(no_comparison_reason(element, loc("No opaque layer stack or no thermal bridges.", "Kein opaker Schichtaufbau oder keine Wärmebrücken.")))
        .annex(AnnexChoice::De)
        .build();
    }
    if let Some(gap) = resistance_gap(element).or_else(|| area_gap(element)).or_else(|| delta_u_gap(element)).or_else(|| bridge_gap(bridges)).or_else(|| envelope_area_gap(elements)) {
        return gap.check(format!("din4108-6.u-prime.{}", element.id), "DIN 4108 Bbl.2", no_clause(), loc("Element U′ with thermal bridges", "Bauteil-U′ mit Wärmebrücken"));
    }
    let (r_si, r_se) = surface_resistances_inclined(&element.kind, &element.adjacent, element.inclination_deg);
    let u = u_value(total_resistance(&element.layers, r_si, r_se)) + element.delta_u_g + element.delta_u_f + element.delta_u_r;
    let opaque_area_m2 = opaque_envelope_area(elements);
    if let Some(gap) = heat_gain_gap(bridges, u * opaque_area_m2) {
        return gap.check(format!("din4108-6.u-prime.{}", element.id), "DIN 4108 Bbl.2", no_clause(), loc("Element U′ with thermal bridges", "Bauteil-U′ mit Wärmebrücken"));
    }
    let share = element.area_m2 / opaque_area_m2;
    let psi_l = psi_l_sum(bridges) * share;
    let u_prime = u_with_bridges(u, psi_l, element.area_m2);
    let mass = part_2::surface_mass_kg_m2(&element.layers);
    let (r_min, rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_2::table3_r_min(&element.kind, &element.adjacent, usage, t_int_c, mass));
    let u_max = if r_min > 0.0 { u_value(r_si + r_se + r_min) } else { f64::INFINITY };
    let (note, note_de) = derived_comparison_note(u_prime > u_max);
    let assessment = CheckResult::assess(
        format!("din4108-6.u-prime.{}", element.id),
        "DIN 4108 Bbl.2",
        no_clause(),
        subject.clone(),
        loc("Element U′ with thermal bridges", "Bauteil-U′ mit Wärmebrücken"),
    )
    .utilization(Quantity::u_value_w_m2k(u_prime), Quantity::u_value_w_m2k(u_max))
    .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
    .annex(AnnexChoice::De)
    .ndps(&rows);
    let explanation = loc(
        &format!("U′ = {u_prime:.3} W/(m²K) (share={share:.2}) vs U_max = {u_max:.3}.{note}"),
        &format!("U′ = {} W/(m²K) (Anteil={}) gegenüber U_max = {}.{note_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{u_prime:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{share:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{u_max:.3}"))),
    );
    let mut builder = keep_open(assessment, explanation, &zero_psi_entries(bridges), ZeroMeaning::MeantOrForgotten);
    if u_prime > u_max {
        let bridge_add = psi_l / element.area_m2;
        let delta = element.delta_u_g + element.delta_u_f + element.delta_u_r;
        let u_cap = (u_max - bridge_add - delta).max(1e-6);
        let r_need = 1.0 / u_cap;
        let mut remedied = false;

        if let Some(idx) = insulation_layer_index(&element.layers) {
            let layer = &element.layers[idx];
            let mut d = required_insulation_thickness(&element.layers, r_si, r_se, r_need)
                .map(|(_, d_req)| d_req.max(layer.thickness_m))
                .unwrap_or(layer.thickness_m);
            let mut guard = 0u32;
            while guard < 512 && !u_prime_utilization_clears(u_prime_at_insulation_thickness(element, idx, d, r_si, r_se, bridge_add), u_max) {
                d = f64::from_bits(d.to_bits().saturating_add(1));
                guard += 1;
            }
            if d > layer.thickness_m
                && u_prime_utilization_clears(u_prime_at_insulation_thickness(element, idx, d, r_si, r_se, bridge_add), u_max)
            {
                builder = builder.remedy(Remedy::at_least(
                    SubjectRef::new(
                        &element.id,
                        layer_field_path(&element.id, &layer.id, "thicknessM"),
                        loc(&format!("Insulation {}", layer.id), &format!("Dämmung {}", layer.id)),
                    ),
                    Quantity::length_m(layer.thickness_m),
                    Quantity::length_m(d),
                    loc(
                        &format!("Increase insulation '{}' to ≥ {:.0} mm so U′ ≤ {u_max:.3} W/(m²K).", layer.id, d * 1000.0),
                        &format!("Dämmstärke '{}' auf ≥ {:.0} mm erhöhen, damit U′ ≤ {} W/(m²K).", layer.id, d * 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{u_max:.3}"))),
                    ),
                ));
                remedied = true;
            }
        }

        if let Some((bridge, psi_req)) = clearing_psi(bridges, |sum| u_prime_utilization_clears(u_with_bridges(u, sum * share, element.area_m2), u_max)) {
            builder = builder.remedy(Remedy::at_most(
                SubjectRef::new(
                    &bridge.id,
                    bridge_field_path(&bridge.id, "psi"),
                    loc(&format!("Bridge {}", bridge.id), &format!("Wärmebrücke {}", bridge.id)),
                ),
                Quantity::new(QuantityKind::ThermalConductivity, bridge.psi),
                Quantity::new(QuantityKind::ThermalConductivity, psi_req),
                loc(
                    &format!("Reduce ψ of '{}' from {:.3} to ≤ {:.3} W/(m·K).", bridge.id, bridge.psi, psi_req),
                    &format!("ψ von '{}' von {} auf ≤ {} W/(m·K) senken.", bridge.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", bridge.psi)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", psi_req))),
                ),
            ));
            remedied = true;
        }

        if let Some(bridge) = bridges
            .iter()
            .filter(|b| b.psi > 0.0 && b.length_m > 0.0)
            .max_by(|a, b| {
                (a.psi * a.length_m)
                    .partial_cmp(&(b.psi * b.length_m))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        {
            let other_psi_l = psi_l_sum(bridges) - bridge.psi * bridge.length_m;
            let psi_l_allow = ((u_max - u).max(0.0) * opaque_area_m2).max(0.0);
            let mut length_req = ((psi_l_allow - other_psi_l) / bridge.psi).max(0.0);
            if length_req >= bridge.length_m {
                length_req = bridge.length_m;
            }
            let mut guard = 0u32;
            while guard < 512 {
                let u_prime_cand = u + (other_psi_l + bridge.psi * length_req) / opaque_area_m2;
                if u_prime_utilization_clears(u_prime_cand, u_max) {
                    break;
                }
                length_req = f64::from_bits(length_req.to_bits().saturating_sub(1));
                guard += 1;
            }
            let u_prime_cand = u + (other_psi_l + bridge.psi * length_req) / opaque_area_m2;
            if length_req < bridge.length_m && u_prime_utilization_clears(u_prime_cand, u_max) {
                builder = builder.remedy(Remedy::at_most(
                    SubjectRef::new(
                        &bridge.id,
                        bridge_field_path(&bridge.id, "lengthM"),
                        loc(&format!("Bridge {}", bridge.id), &format!("Wärmebrücke {}", bridge.id)),
                    ),
                    Quantity::length_m(bridge.length_m),
                    Quantity::length_m(length_req),
                    loc(
                        &format!(
                            "Shorten thermal bridge '{}' from {:.2} m to ≤ {:.2} m so U′ ≤ {u_max:.3} W/(m²K).",
                            bridge.id, bridge.length_m, length_req
                        ),
                        &format!("Wärmebrücke '{}' von {} m auf ≤ {} m verkürzen, damit U′ ≤ {} W/(m²K).", bridge.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", bridge.length_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", length_req)), semio_s_plugin_norm_compliance::german_number(format_args!("{u_max:.3}"))),
                    ),
                ));
                remedied = true;
            }
        }

        if u < u_max {
            let mut opaque_after = opaque_area_m2;
            let mut area_req = element.area_m2;
            let mut guard = 0u32;
            while guard < 512 {
                opaque_after = opaque_area_m2 - element.area_m2 + area_req;
                let u_prime_cand = if opaque_after > 0.0 {
                    u + psi_l_sum(bridges) / opaque_after
                } else {
                    f64::INFINITY
                };
                if u_prime_utilization_clears(u_prime_cand, u_max) {
                    break;
                }
                area_req = f64::from_bits(area_req.to_bits().saturating_add(1));
                guard += 1;
            }
            let u_prime_cand = if opaque_after > 0.0 {
                u + psi_l_sum(bridges) / opaque_after
            } else {
                f64::INFINITY
            };
            if area_req > element.area_m2 && u_prime_utilization_clears(u_prime_cand, u_max) {
                builder = builder.remedy(Remedy::at_least(
                    SubjectRef::new(
                        &element.id,
                        entity_field_path("elements", &element.id, "areaM2"),
                        loc(&format!("Element {}", element.id), &format!("Bauteil {}", element.id)),
                    ),
                    Quantity::area_m2(element.area_m2),
                    Quantity::area_m2(area_req),
                    loc(
                        &format!(
                            "Increase opaque area of '{}' from {:.1} m² to ≥ {:.1} m² so U′ ≤ {u_max:.3} W/(m²K).",
                            element.id, element.area_m2, area_req
                        ),
                        &format!("Opake Fläche von '{}' von {} m² auf ≥ {} m² erhöhen, damit U′ ≤ {} W/(m²K).", element.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", element.area_m2)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", area_req)), semio_s_plugin_norm_compliance::german_number(format_args!("{u_max:.3}"))),
                    ),
                ));
                remedied = true;
            }
        }

        if !remedied {
            if let Some(idx) = insulation_layer_index(&element.layers) {
                let layer = &element.layers[idx];
                let mut d = layer.thickness_m;
                let mut guard = 0u32;
                while guard < 512 {
                    d = f64::from_bits(d.to_bits().saturating_add(1));
                    if u_prime_utilization_clears(u_prime_at_insulation_thickness(element, idx, d, r_si, r_se, bridge_add), u_max) {
                        break;
                    }
                    guard += 1;
                }
                if d > layer.thickness_m
                    && u_prime_utilization_clears(u_prime_at_insulation_thickness(element, idx, d, r_si, r_se, bridge_add), u_max)
                {
                    builder = builder.remedy(Remedy::at_least(
                        SubjectRef::new(
                            &element.id,
                            layer_field_path(&element.id, &layer.id, "thicknessM"),
                            loc(&format!("Insulation {}", layer.id), &format!("Dämmung {}", layer.id)),
                        ),
                        Quantity::length_m(layer.thickness_m),
                        Quantity::length_m(d),
                        loc(
                            &format!("Increase insulation '{}' to ≥ {:.0} mm so U′ ≤ {u_max:.3} W/(m²K).", layer.id, d * 1000.0),
                            &format!("Dämmstärke '{}' auf ≥ {:.0} mm erhöhen, damit U′ ≤ {} W/(m²K).", layer.id, d * 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{u_max:.3}"))),
                        ),
                    ));
                }
            }
        }
    }
    builder.build()
}
// #endregion 🔖️Part6
//#endregion 🔖️ComplianceHelpers

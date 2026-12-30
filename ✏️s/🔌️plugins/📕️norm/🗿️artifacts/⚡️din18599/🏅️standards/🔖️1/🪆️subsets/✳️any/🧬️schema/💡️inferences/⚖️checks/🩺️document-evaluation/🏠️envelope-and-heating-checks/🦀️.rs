//! 🏠️ Envelope and heating checks: the GEG transmission loss, the monthly heating demand and the ventilation heat recovery of the document evaluation. See [`super`].

use super::*;

/// 🌉️ Says that a verdict rests on a low thermal-bridge surcharge without evidence.
pub(super) fn unproven_bridge_relief(doc: &Din18599Snapshot, symbol: &str, entered: &str, strict: &str, limit: &str) -> LocalizedCopy {
    let (own, flat) = (doc.delta_u_wb_w_m2k.to_string(), format!("{UNVERIFIED_DELTA_U_WB_WITHOUT_PROOF:.2}"));
    let de = |value: &str| value.replace('.', ",");
    copy(
        &format!("{symbol} = {entered} with the recorded ΔU_WB {own}, but {strict} with the flat value {flat} for unproven details; limit {limit}. Document the thermal bridges. The flat value was not compared with the printed standard."),
        &format!("{symbol} = {} mit dem erfassten ΔU_WB {}, aber {} mit dem Pauschalwert {} für nicht nachgewiesene Anschlüsse; Grenzwert {}. Wärmebrücken nachweisen. Der Pauschalwert wurde nicht mit dem gedruckten Normtext verglichen.", de(entered), de(&own), de(strict), de(&flat), de(limit)),
    )
}

/// 🏚️ Says that a limit for new buildings is exceeded but does not decide for an existing building.
fn beyond_new_building_limit(value: f64, limit: &str) -> LocalizedCopy {
    copy(
        &format!("The value {value:.3} W/(m²·K) exceeds the limit {limit} W/(m²·K) for new buildings. This is an existing building, so that limit does not decide. Establish the requirement for the planned work."),
        &format!("Der Wert {} W/(m²·K) überschreitet den Grenzwert {} W/(m²·K) für Neubauten. Dies ist ein Bestandsgebäude, daher entscheidet dieser Grenzwert nicht. Die Anforderung für die geplante Maßnahme ist zu klären.", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.3}")), semio_s_plugin_norm_compliance::german_number(limit)),
    )
}

/// 🧱 Checks the GEG transmission heat loss coefficient or the mean U value.
pub(super) fn check_transmission_loss(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    match doc.building_category {
        BuildingCategory::Residential => {
            let check = CheckResult::assess(
                "din18599.geg.ht-prime",
                "GEG § 16 / Annex 1",
                ClauseId::new("GEG", "§ 16", "Anlage 1"),
                SubjectRef::new("", "deltaUWbWM2k", copy("Thermal-bridge surcharge ΔU_WB", "Wärmebrückenzuschlag ΔU_WB")),
                copy("Specific transmission heat loss H′T", "Spezifischer Transmissionswärmeverlust H′T"),
            ).annex(annex);
            let unusable: Vec<_> = doc.elements.iter().filter(|e| e.adjacency != Adjacency::Heated && !has_usable_envelope_inputs(e)).collect();
            if !unusable.is_empty() || !(doc.delta_u_wb_w_m2k >= 0.0) {
                let list = |own: &str, pick: fn(&EnvelopeElement) -> &str| unusable.iter().map(|e| pick(e)).chain((!(doc.delta_u_wb_w_m2k >= 0.0)).then_some(own)).collect::<Vec<_>>().join(", ");
                report.push(check.status(CheckStatus::UnverifiedBasis).explanation(copy(
                    &format!("Areas, U-values and the thermal-bridge surcharge must not be negative. Correct: {}.", list("ΔU_WB", |e| &e.label_en)),
                    &format!("Flächen, U-Werte und Wärmebrückenzuschlag dürfen nicht negativ sein. Zu berichtigen: {}.", list("ΔU_WB", |e| &e.label_de)),
                )).build());
                return;
            }
            let Some(limit) = geg_ht_prime_limit(doc) else {
                report.push(check.status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "The Annex 1 comparison requires a positive heat-transferring envelope area.",
                    "Der Vergleich nach Anlage 1 erfordert eine positive wärmeübertragende Umfassungsfläche.",
                )).build());
                return;
            };
            let computed = h_t_prime(doc);
            let within = within_limit(computed / limit);
            let mut b = check.utilization(heat_transfer(computed), heat_transfer(limit)).explanation(copy(
                &format!("Specific transmission heat loss is {computed:.3} W/(m²·K). The Annex 1 reference with the same envelope geometry gives the § 16 limit of {limit:.3} W/(m²·K)."),
                &format!("Der spezifische Transmissionswärmeverlust beträgt {} W/(m²·K). Das Referenzgebäude nach Anlage 1 mit gleicher Hüllgeometrie ergibt den Grenzwert nach § 16 von {} W/(m²·K).", semio_s_plugin_norm_compliance::german_number(format_args!("{computed:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.3}"))),
            ));
            let sources: Vec<_> = doc.elements.iter().filter(|e| e.adjacency != Adjacency::Heated).map(|e| reference_u_row(e).1).collect();
            b = b.ndps(&["ndp.din18599.gmodg.section16.ratio", "ndp.din18599.gmodg.annex1.delta-u-wb"]).ndps(&sources.iter().flatten().copied().collect::<Vec<_>>());
            let strict = without_unproven_bridge_relief(doc);
            let rests_on_factors = if computed <= limit + 1e-9 { ht_prime_excess(strict.as_ref().unwrap_or(doc)).1 > 1e-9 } else { ht_prime_excess(doc).0 <= 1e-9 };
            let open = if sources.contains(&None) {
                Some(copy(
                    &format!("H′T = {computed:.3} W/(m²·K); indicative limit {limit:.3} W/(m²·K). Annex 1 names no reference value for a curtain wall in a residential building, so the limit uses the window value."),
                    &format!("H′T = {} W/(m²·K); überschlägiger Grenzwert {} W/(m²·K). Anlage 1 nennt keinen Referenzwert für eine Vorhangfassade im Wohngebäude; der Grenzwert verwendet den Fensterwert.", semio_s_plugin_norm_compliance::german_number(format_args!("{computed:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.3}"))),
                ))
            } else if let Some(lower) = bridge_surcharge_below_category(doc).map(|own| computed - effective_thermal_bridge_surcharge(doc) + own).filter(|lower| !within && within_limit(*lower / limit)) {
                let german = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.3}"));
                Some(copy(
                    &format!("H′T = {computed:.3} W/(m²·K) with the ΔU of the selected thermal-bridge category exceeds the limit {limit:.3} W/(m²·K). With the recorded negative Ψ values it would be {lower:.3} W/(m²·K). A detailed calculation of all thermal bridges decides."),
                    &format!("H′T = {} W/(m²·K) mit dem ΔU der gewählten Wärmebrückenkategorie überschreitet den Grenzwert {} W/(m²·K). Mit den erfassten negativen Ψ-Werten wären es {} W/(m²·K). Eine detaillierte Berechnung aller Wärmebrücken entscheidet.", german(computed), german(limit), german(lower)),
                ))
            } else if rests_on_factors {
                b = b.ndps(&["ndp.din18599.f-x.ground", "ndp.din18599.f-x.unheated", "ndp.din18599.f-x.attic"]);
                Some(copy(
                    &format!("H′T = {computed:.3} W/(m²·K); limit {limit:.3} W/(m²·K). The verdict depends on the temperature factors F_x for ground, unheated rooms and attics, which were not compared with the printed standard."),
                    &format!("H′T = {} W/(m²·K); Grenzwert {} W/(m²·K). Das Ergebnis hängt von den Temperaturfaktoren F_x für Erdreich, unbeheizte Räume und Dachräume ab, die nicht mit dem gedruckten Normtext verglichen wurden.", semio_s_plugin_norm_compliance::german_number(format_args!("{computed:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.3}"))),
                ))
            } else {
                None
            };
            let decided = open.is_none();
            if let Some(reason) = open {
                b = b.status(CheckStatus::UnverifiedBasis).explanation(reason);
            }
            if let Some(strict) = strict.map(|strict| h_t_prime(&strict)).filter(|strict| within && !within_limit(*strict / limit)) {
                b = b.status(CheckStatus::UnverifiedBasis).explanation(unproven_bridge_relief(doc, "H′T", &format!("{computed:.3}"), &format!("{strict:.3}"), &format!("{limit:.3} W/(m²·K)")));
            }
            let lossless: Vec<_> = lossless_elements(doc).collect();
            if within && !lossless.is_empty() {
                b = b.status(CheckStatus::UnverifiedBasis).explanation(lossless_estimate("H′T", computed, limit, &lossless));
            }
            if let Some(reason) = withheld_pass(doc).filter(|_| within) {
                b = b.status(CheckStatus::UnverifiedBasis).explanation(within_but_open("H′T", computed, limit, &reason));
            }
            if computed > limit && doc.construction_state == ConstructionState::ExistingBuilding {
                b = b.status(CheckStatus::UnverifiedBasis).explanation(beyond_new_building_limit(computed, &format!("{limit:.3}")));
            } else if computed > limit && decided {
                for el in doc.elements.iter().filter(|el| el.adjacency != Adjacency::Heated) {
                    let target = reference_u(el);
                    if el.u_value_w_m2k > target + 1e-9 {
                        let path = element_u_path(el);
                        b = b.remedy(Remedy::at_most(
                            element_ref(el, &path),
                            heat_transfer(el.u_value_w_m2k),
                            heat_transfer(target),
                            copy(
                                &format!("Reduce U of {} from {:.3} to GEG reference {:.3} W/(m²·K).", el.label_en, el.u_value_w_m2k, target),
                                &format!("U-Wert von {} von {} auf GEG-Referenz {} W/(m²·K) senken.", el.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", el.u_value_w_m2k)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", target))),
                            ),
                        ));
                    }
                }
                if documented_bridge_surcharge(doc).is_none() && doc.delta_u_wb_w_m2k > GEG_ANLAGE1_DELTA_U_WB_REF + 1e-9 {
                    b = b.remedy(Remedy::at_most(
                        SubjectRef::new("", "deltaUWbWM2k", copy("Thermal-bridge surcharge ΔU_WB", "Wärmebrückenzuschlag ΔU_WB")),
                        heat_transfer(doc.delta_u_wb_w_m2k),
                        heat_transfer(GEG_ANLAGE1_DELTA_U_WB_REF),
                        copy(
                            "Lower ΔU_WB to the GEG reference surcharge 0.05 W/(m²·K).",
                            "ΔU_WB auf den GEG-Referenzzuschlag 0,05 W/(m²·K) senken.",
                        ),
                    ));
                }
            }
            report.push(b.build());
        }
        BuildingCategory::NonResidential => check_annex3_envelope(doc, report, annex),
    }
}

/// 🕳️ Says that the value stays within its limit only because components are recorded without loss.
fn lossless_estimate(symbol: &str, value: f64, limit: f64, lossless: &[&EnvelopeElement]) -> LocalizedCopy {
    let list = |pick: fn(&EnvelopeElement) -> &str| lossless.iter().map(|e| pick(e)).collect::<Vec<_>>().join(", ");
    copy(
        &format!("{symbol} = {value:.3} W/(m²·K) counts these components as free of loss, because their U-value is 0: {}. Enter it. Limit {limit:.3} W/(m²·K).", list(|e| &e.label_en)),
        &format!("{symbol} = {} W/(m²·K) zählt diese Bauteile als verlustfrei, weil ihr U-Wert 0 ist: {}. Den Wert eingeben. Grenzwert {} W/(m²·K).", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.3}")), list(|e| &e.label_de), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.3}"))),
    )
}

/// 🚧️ Says that the value stays within its limit but does not decide, and why.
fn within_but_open(symbol: &str, value: f64, limit: f64, reason: &LocalizedCopy) -> LocalizedCopy {
    let german = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.3}"));
    copy(
        &format!("{symbol} = {value:.3} W/(m²·K) is within the limit {limit:.3} W/(m²·K), but this does not decide. {}", reason.en),
        &format!("{symbol} = {} W/(m²·K) liegt innerhalb des Grenzwerts {} W/(m²·K), das entscheidet aber nicht. {}", german(value), german(limit), reason.de),
    )
}

fn check_annex3_envelope(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    let (groups, missing_basis) = annex3_envelope_groups(doc);
    for group in &groups {
        let (en, de) = group.class.labels();
        let title = copy(&format!("{en} at {} °C", group.setpoint_c), &format!("{de} bei {} °C", semio_s_plugin_norm_compliance::german_number(group.setpoint_c)));
        let check = CheckResult::assess(
            group.check_id(), "GModG §19 / Annex 3",
            ClauseId::new("GModG", "Anlage 3", group.class.clause()),
            whole_building(), title,
        ).annex(annex);
        let Some(mean) = group.mean_u() else {
            report.push(check.status(CheckStatus::UnverifiedBasis).explanation(copy(
                "Verify component areas and U-values. Record ground slabs as perimeter or interior parts using the 5 m distance from the outside edge.",
                "Bauteilflächen und U-Werte prüfen. Bodenplatten sind ab 5 m Abstand vom äußeren Rand in Rand- und Innenbereiche zu unterteilen.",
            )).build());
            continue;
        };
        let limit = group.limit();
        let within = within_limit(mean / limit);
        let mut check = check.utilization(heat_transfer(mean), heat_transfer(limit)).ndps(&group.ndps()).explanation(copy(
            &format!("The area-weighted mean is {mean:.3} W/(m²·K). Annex 3 limits this group to {limit:.2} W/(m²·K)."),
            &format!("Der flächengewichtete Mittelwert beträgt {} W/(m²·K). Anlage 3 begrenzt diese Gruppe auf {} W/(m²·K).", semio_s_plugin_norm_compliance::german_number(format_args!("{mean:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.2}"))),
        ));
        let lossless: Vec<_> = lossless_elements(doc).filter(|e| group.elements.iter().any(|member| std::ptr::eq(*member, *e))).collect();
        if within && !lossless.is_empty() {
            check = check.status(CheckStatus::UnverifiedBasis).explanation(lossless_estimate("U", mean, limit, &lossless));
        }
        if let Some(reason) = withheld_group_pass(doc, group, mean).filter(|_| within) {
            check = check.status(CheckStatus::UnverifiedBasis).explanation(within_but_open("U", mean, limit, &reason));
        }
        if mean > limit && doc.construction_state == ConstructionState::ExistingBuilding {
            check = check.status(CheckStatus::UnverifiedBasis).explanation(beyond_new_building_limit(mean, &format!("{limit:.2}")));
        } else if mean > limit {
            for element in group.elements.iter().filter(|element| element.u_value_w_m2k > 0.0) {
                let target = element.u_value_w_m2k * limit / mean;
                let path = element_u_path(element);
                check = check.remedy(Remedy::at_most(
                    element_ref(element, &path), heat_transfer(element.u_value_w_m2k), heat_transfer(target),
                    copy(
                        &format!("Reduce the U-value to {target:.3} W/(m²·K) with the proposed changes for this group."),
                        &format!("U-Wert mit den vorgeschlagenen Änderungen dieser Gruppe auf {} W/(m²·K) senken.", semio_s_plugin_norm_compliance::german_number(format_args!("{target:.3}"))),
                    ),
                ));
            }
        }
        report.push(check.build());
    }
    let unassessed = dropped_by_setpoint(doc).or_else(|| slab_without_edge(doc));
    if missing_basis || groups.is_empty() || unassessed.is_some() {
        let heated: Vec<_> = doc.zones.iter().filter(|zone| !(zone.theta_i_heat_c < 12.0)).collect();
        let names = zone_names(heated.iter().copied());
        let check = CheckResult::assess(
            "din18599.geg.mean-u.basis", "GModG §19 / Annex 3",
            ClauseId::new("GModG", "Anlage 3", "Anwendungsbereich"),
            whole_building(), copy("Envelope classification", "Einstufung der Gebäudehülle"),
        ).annex(annex);
        let check = if missing_basis {
            check.status(CheckStatus::UnverifiedBasis).explanation(copy(
                "Assign the heating setpoint and correct ground adjacency for the recorded envelope components.",
                "Für die erfassten Hüllbauteile Heizsolltemperatur und korrekten Erdreichkontakt angeben.",
            ))
        } else if !doc.elements.iter().any(|e| e.adjacency != Adjacency::Heated) {
            check.status(CheckStatus::UnverifiedBasis).explanation(copy(
                "No exterior component is recorded, so the envelope cannot be assessed.",
                "Es ist kein Außenbauteil erfasst; die Gebäudehülle kann nicht bewertet werden.",
            ))
        } else if groups.is_empty() && !heated.is_empty() {
            check.status(CheckStatus::UnverifiedBasis).explanation(copy(
                &format!("No exterior component that Annex 3 assesses is recorded for the zones heated to at least 12 °C: {}. Record their walls, roofs, windows and doors; interior ground slabs do not count.", names.en),
                &format!("Für die auf mindestens 12 °C beheizten Zonen ist kein nach Anlage 3 zu bewertendes Außenbauteil erfasst: {}. Wände, Dächer, Fenster und Türen erfassen; innere Bodenplattenbereiche zählen nicht.", names.de),
            ))
        } else if let Some(reason) = unassessed {
            check.status(CheckStatus::UnverifiedBasis).explanation(reason)
        } else {
            check.not_applicable(copy(
                "No represented exterior components serve zones heated to at least 12 °C.",
                "Die erfassten Außenbauteile grenzen an keine Zonen mit Heizsolltemperatur ab 12 °C.",
            ))
        };
        report.push(check.build());
    }
}

/// 🏘️ Report the selected residential heat gain rate or the missing classification in a detailed monthly balance.
pub(super) fn check_residential_internal_gains(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    if doc.building_category != BuildingCategory::Residential
        || doc.method != CalculationMethod::DetailedMonthly
        || !doc.zones.iter().any(|zone| zone.usage_profile == UsageProfile::WFH)
    {
        return;
    }

    let subject = SubjectRef::new("", "dhw.dwellingCount", copy("Number of dwellings", "Anzahl der Wohneinheiten"));
    let check = CheckResult::assess(
        "din18599.10.residential-internal-gains",
        RESIDENTIAL_GAINS_STANDARD,
        ClauseId::new(RESIDENTIAL_GAINS_STANDARD, "10", "5, Table 4"),
        subject,
        copy("Residential internal heat gains", "Interne Wärmegewinne im Wohngebäude"),
    ).annex(annex);

    let check = if let Some(daily) = residential_daily_gain_wh_m2(doc) {
        let power = daily / 24.0;
        check.status(CheckStatus::Info).explanation(copy(
            &format!("{RESIDENTIAL_GAINS_STANDARD} § 5, Table 4 applies {daily:.0} Wh/(m² NGF·day), equivalent to {power} W/m². Monthly internal heat gains use the residential zone’s net floor area and calendar days."),
            &format!("{RESIDENTIAL_GAINS_STANDARD} § 5, Tabelle 4 setzt {daily:.0} Wh/(m² NGF·Tag) an. Dies entspricht {} W/m². Die monatlichen internen Wärmegewinne ergeben sich aus Nettogrundfläche und Kalendertagen.", semio_s_plugin_norm_compliance::german_number(power)),
        ))
    } else {
        check.status(CheckStatus::UnverifiedBasis).explanation(copy(
            "Enter the number of dwellings to calculate residential internal gains under Table 4. The balance currently uses the entered gains for the residential zones.",
            "Für interne Wärmegewinne nach Tabelle 4 ist die Anzahl der Wohneinheiten erforderlich. Die Bilanz verwendet derzeit die eingegebenen Wärmegewinne der Wohnzonen.",
        ))
    };
    report.push(check.build());
}

/// 🔥 Reports the monthly heating demand beside that of the modelled reference building.
pub(super) fn check_monthly_heating_demand(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice, derived: &BalanceDerived) {
    let (q_h, reference) = (derived.q_h_nd_kwh, derived.q_h_ref_kwh);
    let check = beside(CheckResult::assess(
        "din18599.2.heating-demand",
        "DIN V 18599-2",
        ClauseId::new("DIN V 18599", "2", "5"),
        whole_building(),
        copy("Net heating demand beside the modelled reference", "Heizwärmebedarf neben der modellierten Referenz"),
    ), energy(q_h), energy(reference)).annex(annex);
    let check = if has_substituted_inputs(doc) {
        check.status(CheckStatus::UnverifiedBasis).explanation(substituted_estimate("Q_H,nd", q_h, reference))
    } else if lossless_elements(doc).next().is_some() {
        check.status(CheckStatus::UnverifiedBasis).explanation(zero_entry_estimate("Q_H,nd", q_h, reference, &open_zeros(doc)))
    } else if missing_transparent_area_basis(doc) {
        check.status(CheckStatus::UnverifiedBasis).explanation(copy(
            &format!("Indicative Q_H,nd = {q_h:.0} kWh/a; reference building of this model = {reference:.0} kWh/a. The transparent-area ratio is not recorded."),
            &format!("Überschlägiger Q_H,nd = {q_h:.0} kWh/a; Referenzgebäude dieses Modells = {reference:.0} kWh/a. Das Verhältnis der transparenten Fläche ist nicht erfasst."),
        ))
    } else {
        check.explanation(copy(
            &format!("Q_H,nd = {q_h:.0} kWh/a; the reference building of this model needs {reference:.0} kWh/a (H_T = {:.1} W/K, H_V = {:.1} W/K). No source for a limit on this demand is recorded, so this is information.", derived.h_t, derived.h_v),
            &format!("Q_H,nd = {q_h:.0} kWh/a; das Referenzgebäude dieses Modells benötigt {reference:.0} kWh/a (H_T = {} W/K, H_V = {} W/K). Für einen Grenzwert dieses Bedarfs ist keine Quelle erfasst, daher nur ein Hinweis.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", derived.h_t)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", derived.h_v))),
        ))
    };
    report.push(check.build());
}

/// 🌬 Reports the ventilation heat recovery the balance uses; the applicable project requirement is assessed separately.
pub(super) fn check_ventilation_heat_recovery(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice, derived: &BalanceDerived) {
    let eta = doc.ventilation.heat_recovery_eta;
    let check = CheckResult::assess(
        "din18599.6.heat-recovery",
        "DIN V 18599-6",
        ClauseId::new("DIN V 18599", "6", "6"),
        SubjectRef::new("", "ventilation.heatRecoveryEta", copy("Heat recovery η_WRG", "Wärmerückgewinnung η_WRG")),
        copy("Ventilation heat recovery", "Wärmerückgewinnung Lüftung"),
    ).annex(annex);
    let check = match crate::balance_model::heat_recovery_efficiency(eta) {
        Some(value) => check.informative(dimensionless(value)).explanation(copy(
            &format!("η_WRG = {eta:.2}; H_V = {:.1} W/K at {:.0} m³/h. Assess any applicable project requirement separately.", derived.h_v, doc.ventilation.airflow_m3_h),
            &format!("η_WRG = {}; H_V = {} W/K bei {:.0} m³/h. Eine gegebenenfalls geltende Projektanforderung ist gesondert zu prüfen.", semio_s_plugin_norm_compliance::german_number(format_args!("{eta:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", derived.h_v)), doc.ventilation.airflow_m3_h),
        )),
        None => check.status(CheckStatus::UnverifiedBasis).explanation(copy(
            "Enter a finite heat recovery efficiency between 0 and 1; the indicative balance uses zero until a valid value is provided.",
            "Einen endlichen Wärmerückgewinnungsgrad zwischen 0 und 1 eingeben; bis dahin verwendet die überschlägige Bilanz null.",
        )),
    };
    report.push(check.build());
}

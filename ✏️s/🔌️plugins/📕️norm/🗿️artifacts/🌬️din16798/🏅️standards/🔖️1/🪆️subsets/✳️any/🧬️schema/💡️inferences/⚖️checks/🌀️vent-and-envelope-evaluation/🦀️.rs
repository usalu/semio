//! 🌀️ DIN EN 16798 ventilation system and envelope airtightness evaluation.

use super::*;

#[path = "slovenia-monthly.rs"]
pub(super) mod slovenia_monthly;

pub(super) fn evaluate_vent(doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot, _vi: usize, vent: &VentSystemDocument, _annex: &annex_params::AnnexParams) -> Vec<CheckResult> {
    use part_3::*;
    let mut out = Vec::new();
    let path = |field: &str| format!("ventSystems[id={}].{field}", vent.id);
    push_unrecognised(&mut out, doc.annex, &loc(format!("Ventilation system «{}»", vent.name), format!("Lüftungsanlage «{}»", vent.name)), &vent_choices(vent), |field, label| SubjectRef::new(&vent.id, path(field), label));
    let served: Vec<&ZoneDocument> = doc.zones.iter().filter(|z| z.vent_system_id == vent.id).collect();
    let q_served: f64 = served.iter().map(|z| z.outdoor_air_supplied_m3_h).sum();
    let mut unresolved_effectiveness = false;
    let unresolved_residential_basis = served.iter().any(|zone| parse_usage(&zone.usage_type) == OccupancyType::Residential && match doc.annex {
        AnnexChoice::En => part_1::residential_room(&zone.usage_type).is_none(),
        AnnexChoice::De => part_1::required_outdoor_air_for_zone(doc.annex, zone).is_err(),
    });
    let mut corrected_zones = 0;
    let mut co2_emission = None;
    let mut q_confirmed = 0.0;
    let (q_capacity_required, capacity_reads): (f64, _) = record_ndp_reads(|| served.iter().map(|zone| {
        let usage = parse_usage(&zone.usage_type);
        let minimum = part_1::hygienic_outdoor_air_minimum_m3_h(zone.occupants, usage);
        let assigned = zone.outdoor_air_supplied_m3_h.max(minimum);
        match recorded_project_outdoor_air(doc, zone, || {
            part_1::required_outdoor_air_for_zone(doc.annex, zone).ok()
        }) {
            Ok(Some((factor, required))) => {
                corrected_zones += 1;
                let assigned = assigned.max(hygienic_outdoor_air_at_diffusers_m3_h(minimum, factor));
                let emission = part_1::co2_emission_ndp(VentMethod::parse(&zone.vent_method), zone.occupants);
                co2_emission = co2_emission.or(emission);
                let open = emission.is_some_and(|id| !semio_s_plugin_norm_compliance::ndp_is_verified_for(id, doc.annex));
                q_confirmed += if open { assigned } else { assigned.max(required) };
                assigned.max(required)
            }
            Ok(None) => {
                q_confirmed += assigned;
                assigned
            }
            Err(()) => {
                unresolved_effectiveness = true;
                q_confirmed += assigned;
                assigned
            }
        }
    }).sum());
    let q_design = vent.design_airflow_m3_h;

    {
        let mut bc = CheckResult::assess(
            format!("din16798-3.capacity.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§6", "q_design"),
            vent_subject(vent, path("designAirflowM3H")), loc("Design outdoor-air capacity in m³/h", "Auslegungs-Außenluftkapazität in m³/h"),
        ).annex(doc.annex);
        if served.is_empty() {
            bc = bc.not_applicable(loc(
                "No zones link this ventilation system.",
                "Keine Zone verweist auf diese Lüftungsanlage.",
            ));
        } else {
            let (mut en, mut de) = if corrected_zones == 0 && !unresolved_effectiveness {
                (
                    format!("Assigned outdoor air {q_served:.1} m³/h across {} zones. Capacity needed {q_capacity_required:.1} m³/h after applying each zone's hygienic minimum. Design capacity {q_design:.1} m³/h.", served.len()),
                    format!("Zugeordnete Außenluft {} m³/h für {} Zonen. Erforderliche Kapazität {} m³/h nach Berücksichtigung des hygienischen Mindestwerts jeder Zone. Auslegungskapazität {} m³/h.", semio_s_plugin_norm_compliance::german_number(format_args!("{q_served:.1}")), served.len(), semio_s_plugin_norm_compliance::german_number(format_args!("{q_capacity_required:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{q_design:.1}"))),
                )
            } else {
                (
                    format!("Assigned outdoor air {q_served:.1} m³/h across {} zones. Required documented capacity {q_capacity_required:.1} m³/h. Design capacity {q_design:.1} m³/h.", served.len()),
                    format!("Zugeordnete Außenluft {} m³/h für {} Zonen. Dokumentierter Kapazitätsbedarf {} m³/h. Auslegungskapazität {} m³/h.", semio_s_plugin_norm_compliance::german_number(format_args!("{q_served:.1}")), served.len(), semio_s_plugin_norm_compliance::german_number(format_args!("{q_capacity_required:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{q_design:.1}"))),
                )
            };
            if corrected_zones > 0 {
                en.push_str(" Includes the evidenced diffuser outdoor-air targets and the hygienic minimum per zone.");
                de.push_str(" Berücksichtigt die nachgewiesenen Außenluft-Sollwerte am Luftdurchlass und den hygienischen Mindestwert je Zone.");
            }
            if unresolved_effectiveness {
                en.push_str(" Resolve the outstanding ventilation-effectiveness evidence in the linked zones.");
                de.push_str(" Die offenen Nachweise zur Lüftungseffektivität der verknüpften Zonen klären.");
            }
            let co2_emission_open = q_confirmed <= q_design && co2_emission.is_some_and(|id| !semio_s_plugin_norm_compliance::ndp_is_verified_for(id, doc.annex));
            if co2_emission_open {
                en.push_str(" Unverified basis: the CO₂ emission rate per person awaits a check against EN 16798-1 Annex B.");
                de.push_str(" Ungeprüfte Grundlage: die CO₂-Emission je Person ist noch gegen EN 16798-1 Anhang B zu prüfen.");
            }
            en.push_str(" This compares recorded values; no clause with this limit is confirmed.");
            de.push_str(" Der Vergleich betrifft erfasste Werte; eine Norm-Stelle mit diesem Grenzwert ist nicht bestätigt.");
            let needed = hourly(q_capacity_required);
            let met = semio_s_plugin_norm_compliance::within_limit(q_capacity_required / q_design.max(1e-9));
            bc = if met { bc.informative(needed) } else { bc.utilization(needed, hourly(q_design.max(1e-9))) }
                .explanation(loc(en, de));
            if (unresolved_effectiveness || unresolved_residential_basis) && q_capacity_required <= q_design {
                bc = bc.status(CheckStatus::UnverifiedBasis);
            }
            if co2_emission_open {
                bc = bc.status(CheckStatus::UnverifiedBasis);
            } else if !met {
                bc = bc.remedy(Remedy::at_least(vent_subject(vent, path("designAirflowM3H")), hourly(q_design), hourly(q_capacity_required),
                    loc(
                        format!("Increase design outdoor-air capacity to at least {q_capacity_required:.1} m³/h."),
                        format!("Auslegungs-Außenluftkapazität auf mindestens {} m³/h erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{q_capacity_required:.1}"))),
                    )));
            }
        }
        out.push(bc.build().citing(&capacity_reads));
    }

    {
        let q_fan_m3_h = vent.fan_q_v_m3_s * 3600.0;
        out.push(CheckResult::assess(
            format!("din16798-5-1.fan-flow.{}", vent.id), "DIN EN 16798-5-1", ClauseId::new("EN 16798-5-1", "§6.1", "q_fan"),
            vent_subject(vent, path("fanQVM3S")), loc("Fan operating flow vs design in m³/h", "Ventilator-Betriebsvolumenstrom vs. Auslegung in m³/h"),
        ).annex(doc.annex).informative(hourly(q_fan_m3_h)).explanation(loc(
            format!("Fan flow {q_fan_m3_h:.1} m³/h; design flow {q_design:.1} m³/h. No clause limiting the operating flow is confirmed, so the values are shown without a verdict."),
            format!("Ventilatorvolumenstrom {} m³/h; Auslegung {} m³/h. Eine Norm-Stelle, die den Betriebsvolumenstrom begrenzt, ist nicht bestätigt; die Werte stehen daher ohne Bewertung.", semio_s_plugin_norm_compliance::german_number(format_args!("{q_fan_m3_h:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{q_design:.1}"))),
        )).build());
    }

    let bound = sfp_bound(vent.sfp_required_class);
    let mut bs = CheckResult::assess(
        format!("din16798-3.sfp.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§9.5", "SFP"),
        vent_subject(vent, path("sfpWM3S")), loc("Specific fan power", "Spezifische Ventilatorleistung"),
    ).annex(doc.annex).utilization(Quantity::new(QuantityKind::FanPower, vent.sfp_w_m3_s), Quantity::new(QuantityKind::FanPower, bound))
    .explanation(loc(format!("SFP={:.0} W/(m³/s); class {} bound {:.0}", vent.sfp_w_m3_s, vent.sfp_required_class, bound), format!("SFP={:.0} W/(m³/s); Klasse {} Grenze {:.0}", vent.sfp_w_m3_s, vent.sfp_required_class, bound)));
    if sfp_ndp(vent.sfp_required_class).is_none() {
        bs = bs.status(CheckStatus::UnverifiedBasis).explanation(loc(format!("SFP class {} does not exist; enter a class from 0 to 7.", vent.sfp_required_class), format!("SFP-Klasse {} gibt es nicht; eine Klasse von 0 bis 7 eingeben.", vent.sfp_required_class)));
    } else if vent.sfp_w_m3_s > bound {
        bs = bs.remedy(Remedy::at_most(vent_subject(vent, path("sfpWM3S")), Quantity::new(QuantityKind::FanPower, vent.sfp_w_m3_s), Quantity::new(QuantityKind::FanPower, bound),
            loc(format!("Reduce SFP to at most {bound:.0} W/(m³/s) (SFP class {}).", vent.sfp_required_class), format!("SFP auf höchstens {bound:.0} W/(m³/s) senken (SFP-Klasse {}).", vent.sfp_required_class))));
    }
    out.push(bs.build().citing(sfp_ndp(vent.sfp_required_class).as_slice()));

    match heat_recovery_eta_min(&vent.system_type) {
        None => out.push(CheckResult::assess(
            format!("din16798-3.hr.{}", vent.id), "Regulation (EU) No 1253/2014", ClauseId::new("EU 1253/2014", "Annex III", "η"),
            vent_subject(vent, path("heatRecoveryEta")), loc("Heat recovery efficiency", "Wärmerückgewinnungsgrad"),
        ).not_applicable(loc("Natural/hybrid systems have no HR efficiency requirement.", "Natürliche/hybride Systeme ohne WRG-Anforderung.")).annex(doc.annex).build()),
        Some(eta_min) => {
            out.push(CheckResult::assess(
                format!("din16798-3.hr.{}", vent.id), "Regulation (EU) No 1253/2014", ClauseId::new("EU 1253/2014", "Annex III", "η"),
                vent_subject(vent, path("heatRecoveryEta")), loc("Heat recovery efficiency", "Wärmerückgewinnungsgrad"),
            ).annex(doc.annex).ndp(HEAT_RECOVERY_NDP).informative(Quantity::new(QuantityKind::Dimensionless, vent.heat_recovery_eta)).explanation(loc(
                format!("Heat-recovery η={:.2}; assumed reference {eta_min:.2}. The reference is an assumption, so the values are shown without a verdict.", vent.heat_recovery_eta),
                format!("Wärmerückgewinnungsgrad η={}; angenommener Vergleichswert {}. Der Vergleichswert ist eine Annahme; die Werte stehen daher ohne Bewertung.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", vent.heat_recovery_eta)), semio_s_plugin_norm_compliance::german_number(format_args!("{eta_min:.2}"))),
            )).build());
        }
    }

    let (req_filter, req_rank) = required_filter_for_oda(&vent.oda_class);
    let have = filter_rank(&vent.filter_sup_class);
    let mut bf = CheckResult::assess(
        format!("din16798-3.filter.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§7", "filter"),
        vent_subject(vent, path("filterSupClass")), loc("SUP filter vs ODA class", "Zuluftfilter vs. ODA-Klasse"),
    ).annex(doc.annex).ndp(required_filter_ndp(&vent.oda_class));
    let class = FILTER_SUP_CLASS.named(&vent.filter_sup_class);
    if have == 0 {
        let listed = FILTER_SUP_CLASS.listed();
        let (missing_en, missing_de) = if vent.filter_sup_class.trim().is_empty() {
            ("No supply air filter class is entered.".to_owned(), "Es ist keine Zuluftfilterklasse eingetragen.".to_owned())
        } else if vent.filter_sup_class.trim() == "coarse" {
            ("A coarse filter has no rank in this comparison.".to_owned(), "Ein Grobstaubfilter hat in diesem Vergleich keinen Rang.".to_owned())
        } else {
            (format!("«{}» is not a known filter class.", class.en), format!("«{}» ist keine bekannte Filterklasse.", class.de))
        };
        bf = bf.evidence_only(CheckStatus::UnverifiedBasis).explanation(loc(missing_en, missing_de)).remedy(Remedy::one_of(vent_subject(vent, path("filterSupClass")), FILTER_SUP_CLASS.options(), loc(
            format!("Choose one of: {}.", listed.en),
            format!("Einen dieser Werte wählen: {}.", listed.de),
        )));
    } else {
        let steps = f64::from(have) - f64::from(req_rank);
        let required = FILTER_SUP_CLASS.named(req_filter);
        let outdoor = vent.oda_class.trim();
        bf = bf.informative(Quantity::new(QuantityKind::Dimensionless, steps)).explanation(loc(
            format!("{outdoor} with {}; assumed reference {}, difference {steps:+.0} filter steps. The reference is an assumption, so the values are shown without a verdict.", class.en, required.en),
            format!("{outdoor} mit {}; angenommener Vergleichswert {}, Abstand {steps:+.0} Filterstufen. Der Vergleichswert ist eine Annahme; die Werte stehen daher ohne Bewertung.", class.de, required.de),
        ));
    }
    out.push(bf.build());

    let years = vent.years_since_inspection;
    let (edition, clause, basis_en, basis_de) = match doc.annex {
        AnnexChoice::De => (
            "DIN EN 16798-17:2019-09", "NA.1",
            "Use the applicable national energy-saving rules to determine the due date. The national annex references DIN SPEC 15240 for inspection guidance.",
            "Für die Bestimmung der Fälligkeit gilt das anwendbare nationale Energieeinsparrecht. Der nationale Anhang verweist für die Inspektion auf DIN SPEC 15240.",
        ),
        AnnexChoice::En => (
            "EN 16798-17:2017", "§1",
            "Mandatory inspection frequency is set nationally. CEN/TR 16798-18 §5.2.1.1 provides guidance for planning.",
            "Die Häufigkeit vorgeschriebener Inspektionen wird national festgelegt. CEN/TR 16798-18, Abschnitt 5.2.1.1, gibt Hinweise zur Planung.",
        ),
    };
    out.push(CheckResult::assess(
        format!("din16798-17.inspection-age.{}", vent.id), edition, ClauseId::new(edition, clause, "inspection"),
        vent_subject(vent, path("yearsSinceInspection")), loc("Recorded inspection age", "Erfasste Zeit seit der Inspektion"),
    ).annex(doc.annex)
    .informative(Quantity::new(QuantityKind::Dimensionless, f64::from(years)))
    .explanation(loc(
        format!("Years since the recorded inspection: {years}. {basis_en}"),
        format!("Jahre seit der erfassten Inspektion: {years}. {basis_de}"),
    )).build());
    semio_s_artifact_norm_din16798_inspection::extend(vent, doc.annex, &mut out, |path| vent_subject(vent, path));

    let vent_kind = VentSystemType::parse(&vent.system_type);
    if matches!(vent_kind, VentSystemType::Natural) && vent.humidification_required_kg_h == 0.0 {
        out.push(CheckResult::assess(
            format!("din16798-3.humid.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§7.4", "humidification"),
            vent_subject(vent, path("humidificationProvidedKgH")), loc("Humidification capacity in kg/h", "Befeuchtungsleistung in kg/h"),
        ).not_applicable(loc(
            "Natural ventilation systems have no humidification requirement.",
            "Natürliche Lüftung ohne Befeuchtungsanforderung.",
        )).annex(doc.annex).build());
    } else if vent.humidification_required_kg_h == 0.0 {
        out.push(CheckResult::assess(
            format!("din16798-3.humid.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§7.4", "humidification"),
            vent_subject(vent, path("humidificationProvidedKgH")), loc("Humidification capacity in kg/h", "Befeuchtungsleistung in kg/h"),
        ).annex(doc.annex)
         .informative(hourly(vent.humidification_provided_kg_h))
         .not_applicable(loc(
            format!("No humidification required; provided {:.2} kg/h recorded", vent.humidification_provided_kg_h),
            format!("Keine Befeuchtung erforderlich; bereitgestellt {} kg/h erfasst", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", vent.humidification_provided_kg_h))),
         ))
         .build());
    } else {
        let mut bh = CheckResult::assess(
            format!("din16798-3.humid.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§7.4", "humidification"),
            vent_subject(vent, path("humidificationProvidedKgH")), loc("Humidification capacity in kg/h", "Befeuchtungsleistung in kg/h"),
        ).annex(doc.annex).explanation(loc(
            format!("Provided {:.2} kg/h; recorded demand {:.2} kg/h. This compares recorded values; no clause with this limit is confirmed.", vent.humidification_provided_kg_h, vent.humidification_required_kg_h),
            format!("Bereitgestellt {} kg/h; erfasster Bedarf {} kg/h. Der Vergleich betrifft erfasste Werte; eine Norm-Stelle mit diesem Grenzwert ist nicht bestätigt.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", vent.humidification_provided_kg_h)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", vent.humidification_required_kg_h))),
        ));
        let provided = hourly(vent.humidification_provided_kg_h);
        if vent.humidification_provided_kg_h >= vent.humidification_required_kg_h || semio_s_plugin_norm_compliance::within_limit(vent.humidification_required_kg_h / vent.humidification_provided_kg_h) {
            bh = bh.informative(provided);
        } else {
            bh = bh.minimum(provided, hourly(vent.humidification_required_kg_h)).remedy(Remedy::at_least(vent_subject(vent, path("humidificationProvidedKgH")), hourly(vent.humidification_provided_kg_h), hourly(vent.humidification_required_kg_h),
                loc(format!("Increase humidification capacity to at least {:.2} kg/h.", vent.humidification_required_kg_h), format!("Befeuchtungsleistung auf mindestens {} kg/h erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", vent.humidification_required_kg_h))))));
        }
        out.push(bh.build());
    }

    let mut bd = CheckResult::assess(
        format!("din16798-3.duct.{}", vent.id), "DIN EN 16798-3:2017", ClauseId::new("EN 16798-3", "§9.8.6.2", "Table 19"),
        vent_subject(vent, path("ductLeakageM3SM2")), loc("Ductwork leakage", "Kanalnetzleckage"),
    ).annex(doc.annex);
    let (lim, reads) = record_ndp_reads(|| duct_leakage_limit(&vent.duct_class, vent.duct_test_pressure_pa));
    if let Some(lim) = lim.filter(|_| vent.duct_leakage_m3_s_m2.is_finite() && vent.duct_leakage_m3_s_m2 >= 0.0) {
        bd = bd.utilization(hourly_leakage(vent.duct_leakage_m3_s_m2), hourly_leakage(lim))
            .explanation(loc(format!("f={:.8}; limit {:.8} m³/(s·m²) at {:.0} Pa, class {}. System leakage classification only; test basis requires EN 12599.", vent.duct_leakage_m3_s_m2, lim, vent.duct_test_pressure_pa, vent.duct_class), format!("f={}; Grenzwert {} m³/(s·m²) bei {:.0} Pa, Klasse {}. Nur Klassifikation der Systemleckage; Prüfgrundlage nach EN 12599 erforderlich.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.8}", vent.duct_leakage_m3_s_m2)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.8}", lim)), vent.duct_test_pressure_pa, vent.duct_class)));
        if vent.duct_leakage_m3_s_m2 > lim {
            bd = bd.remedy(Remedy::at_most(vent_subject(vent, path("ductLeakageM3SM2")), Quantity::new(QuantityKind::Dimensionless, vent.duct_leakage_m3_s_m2), Quantity::new(QuantityKind::Dimensionless, lim),
                loc(format!("Reduce duct leakage to at most {lim:.8} m³/(s·m²)."), format!("Kanalnetzleckage auf höchstens {} m³/(s·m²) senken.", semio_s_plugin_norm_compliance::german_number(format_args!("{lim:.8}"))))));
        }
    } else {
        bd = bd.status(CheckStatus::UnverifiedBasis).explanation(loc("Enter a supported leakage class, a finite positive test pressure and a finite nonnegative measured leakage.", "Unterstützte Dichtheitsklasse, endlichen positiven Prüfdruck und endliche nichtnegative gemessene Leckage eingeben."));
    }
    out.push(bd.build().citing(&reads));

    let fan_energy = CheckResult::assess(
        format!("din16798-5-1.fan.{}", vent.id), "DIN EN 16798-5-1:2017", ClauseId::new("EN 16798-5-1", "§6.1", "Fan input estimate"),
        vent_subject(vent, path("sfpWM3S")), loc("Annual fan electricity estimate", "Geschätzter jährlicher Ventilatorstrombedarf"),
    ).annex(doc.annex);
    out.push(match part_5_1::fan_energy_kwh(vent.sfp_w_m3_s, vent.fan_q_v_m3_s, vent.fan_t_run_h).filter(|energy| Quantity::energy_kwh(*energy).value.is_finite()) {
        Some(energy) => fan_energy.informative(Quantity::energy_kwh(energy)).status(CheckStatus::Info).explanation(loc(
            format!("{energy:.1} kWh/a at the recorded fan operating flow and constant specific fan power over the entered run hours."),
            format!("{} kWh/a bei erfasstem Ventilator-Betriebsvolumenstrom und konstanter spezifischer Ventilatorleistung über die eingetragene Laufzeit.", semio_s_plugin_norm_compliance::german_number(format_args!("{energy:.1}"))),
        )),
        None => fan_energy.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Enter finite nonnegative specific fan power, fan operating flow, and operating hours within one year.",
            "Endliche nichtnegative spezifische Ventilatorleistung, Ventilator-Betriebsvolumenstrom und Betriebsstunden innerhalb eines Jahres eingeben.",
        )),
    }.build());

    if let Some(e) = &vent.monthly_fan_evidence {
        let hours = e.monthly_hours();
        let monthly: [Option<f64>; 12] = std::array::from_fn(|index| slovenia_monthly::monthly_energy_kwh(&e.scope, &e.reference, e.year, index as u32 + 1, hours[index], e.supply_power_kw, e.extract_power_kw, e.control_factor));
        for (index, _) in hours.iter().enumerate().filter(|(_, input)| input.is_some()) {
            let month = index + 1;
            let check = CheckResult::assess(format!("din16798-5-2.si-monthly.{}.{month:02}", vent.id), "TSG-1-004:2022", ClauseId::new("TSG-1-004", "§8.3.2.1", "installed fan power"), vent_subject(vent, path(&format!("monthlyFanEvidence.m{month:02}Hours"))), loc("Slovenian monthly fan electricity", "Slowenischer monatlicher Ventilatorstrombedarf")).annex(doc.annex);
            out.push(match monthly[index] {
                Some(energy) => check.status(CheckStatus::Info).explanation(loc(format!("{energy:.2} kWh for {}-{month:02}; national simplified controller energy is zero. Full EN Method 2, defrost and system heat losses are not assessed.", e.year), format!("{} kWh für {}-{month:02}; der nationale vereinfachte Steuerungsenergiebedarf ist null. Die vollständige EN-Methode 2, Abtauung und Systemwärmeverluste sind nicht bewertet.", semio_s_plugin_norm_compliance::german_number(format_args!("{energy:.2}")), e.year))),
                None => check.status(CheckStatus::UnverifiedBasis).explanation(loc("Select the Slovenian simplified scope and provide a reference, valid year, bounded monthly run hours, both installed powers and a supported control factor.", "Slowenischen vereinfachten Anwendungsbereich wählen sowie Nachweis, gültiges Jahr, zulässige monatliche Laufzeit, beide installierten Leistungen und unterstützten Steuerungsfaktor angeben.")),
            }.build());
        }
        let total = slovenia_monthly::annual_energy_kwh(monthly);
        let annual = CheckResult::assess(format!("din16798-5-2.si-annual.{}", vent.id), "TSG-1-004:2022", ClauseId::new("TSG-1-004", "§8.3.2.1", "annual installed fan power"), vent_subject(vent, path("monthlyFanEvidence")), loc("Slovenian annual fan electricity", "Slowenischer jährlicher Ventilatorstrombedarf")).annex(doc.annex);
        out.push(match total {
            Some(energy) => annual.status(CheckStatus::Info).explanation(loc(format!("{energy:.2} kWh for {}; sum of all twelve documented months under the national simplified method. Full EN Method 2 is not assessed.", e.year), format!("{} kWh für {}; Summe aller zwölf dokumentierten Monate nach dem nationalen vereinfachten Verfahren. Die vollständige EN-Methode 2 ist nicht bewertet.", semio_s_plugin_norm_compliance::german_number(format_args!("{energy:.2}")), e.year))),
            None => annual.status(CheckStatus::UnverifiedBasis).explanation(loc("Annual energy requires valid documented hours for all twelve months and the national installed-power basis.", "Der Jahresenergiebedarf erfordert gültig dokumentierte Betriebsstunden für alle zwölf Monate und die nationale Grundlage der installierten Leistung.")),
        }.build());
    }

    out
}

pub(super) fn evaluate_envelope(doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot, _annex: &annex_params::AnnexParams) -> Vec<CheckResult> {
    let mut out = Vec::new();
    airflow_report::append_documented_airflow_inputs(doc, &mut out);
    steady_pressure_report::append_steady_pressure(doc, &mut out);
    out.push(CheckResult::assess(
        "din16798-7.n50", "DIN EN 16798-7", ClauseId::new("EN 16798-7", "Annex B B.3.3.15", "airtightness evidence"),
        SubjectRef::new("", "envelopeN50HInv", loc("Building envelope", "Gebäudehülle")),
        loc("Airtightness evidence", "Luftdichtheitsnachweis"),
    ).annex(doc.annex).informative(Quantity::new(QuantityKind::Dimensionless, doc.envelope_n50_h_inv)).status(CheckStatus::UnverifiedBasis).explanation(loc(
        "The recorded n50 alone does not establish an applicable airtightness limit or a valid measurement basis.",
        "Der erfasste n50-Wert allein belegt weder einen anwendbaren Luftdichtheitsgrenzwert noch eine gültige Messgrundlage.",
    )).build());
    out.push(CheckResult::assess(
        "din16798-7.infiltration", "DIN EN 16798-7", ClauseId::new("EN 16798-7", "§6.4.3", "infiltration"),
        SubjectRef::new("", "envelopeVolumeM3", loc("Building envelope volume", "Gebäudehüllvolumen")),
        loc("Infiltration calculation", "Infiltrationsberechnung"),
    ).annex(doc.annex).informative(Quantity::new(QuantityKind::Volume, doc.envelope_volume_m3)).status(CheckStatus::UnverifiedBasis).explanation(loc(
        "The selected calculation method, exposure and pressure evidence needed for infiltration are not documented.",
        "Das gewählte Berechnungsverfahren sowie die erforderlichen Nachweise zu Exposition und Druck für die Infiltration fehlen.",
    )).build());
    out.push(CheckResult::assess(
        "din16798-7.cellar", "DIN EN 16798-7", ClauseId::new("EN 16798-7", "own assumption", "cellar"),
        SubjectRef::new("", "cellarVentilationM3H", loc("Cellar", "Keller")),
        loc("Cellar ventilation in m³/h", "Kellerlüftung in m³/h"),
    ).annex(doc.annex).informative(hourly(doc.cellar_ventilation_m3_h)).status(CheckStatus::UnverifiedBasis).explanation(loc(
        "The cellar applicability and ventilation design basis are not documented; floor area alone does not establish a required airflow.",
        "Anwendbarkeit und Auslegungsgrundlage der Kellerlüftung sind nicht dokumentiert; die Fläche allein belegt keinen erforderlichen Luftvolumenstrom.",
    )).build());

    out.push(CheckResult::assess(
        "din16798-7.cellar-area", "DIN EN 16798-7", ClauseId::new("EN 16798-7", "own assumption", "cellar"),
        SubjectRef::new("", "cellarAreaM2", loc("Cellar", "Keller")),
        loc("Recorded cellar area", "Erfasste Kellerfläche"),
    ).annex(doc.annex).informative(Quantity::new(QuantityKind::Area, doc.cellar_area_m2)).explanation(loc(
        format!("Cellar area {:.1} m².", doc.cellar_area_m2),
        format!("Kellerfläche {} m².", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", doc.cellar_area_m2))),
    )).build());

    let mut bs = CheckResult::assess(
        "din16798-5-1.setback", "DIN EN 16798-5-1", ClauseId::new("EN 16798-5-1", "own assumption", "setback"),
        SubjectRef::new("", "nightSetbackK", loc("Building", "Gebäude")),
        loc("Night setback", "Nachtabsenkung"),
    ).annex(doc.annex);
    let Some((setback_ndp, sb_min)) = part_5_1::building_night_setback_min_k(&doc.zones) else {
        out.push(bs.informative(Quantity::new(QuantityKind::TemperatureDifference, doc.night_setback_k)).status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Add the zones of the building; their use determines the assumed reference for the night setback.",
            "Die Zonen des Gebäudes anlegen; ihre Nutzung bestimmt den angenommenen Vergleichswert der Nachtabsenkung.",
        )).build());
        return out;
    };
    bs = bs.ndp(setback_ndp).informative(Quantity::new(QuantityKind::TemperatureDifference, doc.night_setback_k)).explanation(loc(
        format!("Δθ_night={:.1} K; assumed reference {sb_min:.1} K, the strictest of all zones. The reference is an assumption, so the values are shown without a verdict.", doc.night_setback_k),
        format!("Δθ_Nacht={} K; angenommener Vergleichswert {} K, der strengste Wert aller Zonen. Der Vergleichswert ist eine Annahme; die Werte stehen daher ohne Bewertung.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", doc.night_setback_k)), semio_s_plugin_norm_compliance::german_number(format_args!("{sb_min:.1}"))),
    ));
    out.push(bs.build());
    out
}

/// 🌬️ A leakage per second as the m³/(m²h) a row of this kind is labelled with; remedies keep the stored value, which Apply writes as it is.
fn hourly_leakage(flow: f64) -> Quantity {
    Quantity::new(QuantityKind::AirPermeability, flow * 3600.0)
}

#[cfg(test)]
mod duct_leakage_tests {
    use super::*;
    use part_3::duct_leakage_limit;
    #[test]
    fn table_19_si_boundaries_and_invalid_basis() {
        let mut doc = semio_s_artifact_norm_din16798_model::Din16798Snapshot::compliant_office();
        for line in include_str!("duct-leakage.tsv").lines().skip(1) {
            let c: Vec<_> = line.split('\t').collect();
            doc.vent_systems[0].duct_class = c[0].into();
            doc.vent_systems[0].duct_test_pressure_pa = c[1].parse().unwrap();
            doc.vent_systems[0].duct_leakage_m3_s_m2 = c[2].parse().unwrap();
            let report = check_full_environment(&doc);
            let actual = report.checks.iter().find(|r| r.id.starts_with("din16798-3.duct.")).unwrap();
            let met = if actual.unverified_basis() { CheckStatus::UnverifiedBasis } else { CheckStatus::Pass };
            let expected = match c[3] { "pass" => met, "fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
            assert_eq!((actual.status, actual.limit.value > 0.0), (expected, c[3] != "unverified"), "{line}");
            if c[3] != "unverified" {
                assert!((actual.computed.value - 3600.0 * doc.vent_systems[0].duct_leakage_m3_s_m2).abs() < 1e-12, "{line}: the row shows m³/(m²h)");
            }
            assert!(c[3] != "unverified" || actual.remedies.iter().all(|remedy| !remedy.applicable), "{line}: an unusable measurement is never corrected by Apply");
            for remedy in actual.remedies.iter().filter(|remedy| remedy.applicable) {
                assert_eq!(remedy.required.value, duct_leakage_limit(c[0], c[1].parse().unwrap()).unwrap(), "{line}: Apply writes the stored unit");
            }
        }
        for value in [f64::NAN, f64::INFINITY] {
            assert!(duct_leakage_limit("C", value).is_none());
            doc.vent_systems[0].duct_class = "C".into();
            doc.vent_systems[0].duct_test_pressure_pa = 1.0;
            doc.vent_systems[0].duct_leakage_m3_s_m2 = value;
            assert_eq!(check_full_environment(&doc).checks.iter().find(|r| r.id.starts_with("din16798-3.duct.")).unwrap().status, CheckStatus::UnverifiedBasis);
        }
    }
}

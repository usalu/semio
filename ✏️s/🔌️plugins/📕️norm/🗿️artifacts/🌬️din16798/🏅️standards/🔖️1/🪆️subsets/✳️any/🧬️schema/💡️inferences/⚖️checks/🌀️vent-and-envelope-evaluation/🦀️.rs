//! 🌀️ DIN EN 16798 ventilation system and envelope airtightness evaluation.

use super::*;

#[path = "slovenia-monthly.rs"]
pub(super) mod slovenia_monthly;

pub(super) fn evaluate_vent(doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot, _vi: usize, vent: &VentSystemDocument, _annex: &annex_params::AnnexParams) -> Vec<CheckResult> {
    use part_3::*;
    let mut out = Vec::new();
    let path = |field: &str| format!("ventSystems[id={}].{field}", vent.id);
    let served: Vec<&ZoneDocument> = doc.zones.iter().filter(|z| z.vent_system_id == vent.id).collect();
    let q_served: f64 = served.iter().map(|z| z.outdoor_air_supplied_m3_h).sum();
    let q_capacity_required: f64 = served.iter().map(|z| {
        z.outdoor_air_supplied_m3_h.max(part_1::hygienic_outdoor_air_minimum_m3_h(z.occupants, parse_usage(&z.usage_type)))
    }).sum();
    let q_design = vent.design_airflow_m3_h;
    let q_design_m3_s = (q_design / 3600.0).max(1e-9);

    {
        let mut bc = CheckResult::assess(
            format!("din16798-3.capacity.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§6", "q_design"),
            vent_subject(vent, path("designAirflowM3H")), loc("Design outdoor-air capacity", "Auslegungs-Außenluftkapazität"),
        ).annex(doc.annex);
        if served.is_empty() {
            bc = bc.not_applicable(loc(
                "No zones link this ventilation system.",
                "Keine Zone verweist auf diese Lüftungsanlage.",
            ));
        } else {
            bc = bc.utilization(Quantity::new(QuantityKind::VentilationRate, q_capacity_required), Quantity::new(QuantityKind::VentilationRate, q_design.max(1e-9)))
                .explanation(loc(
                    format!("Assigned outdoor air {q_served:.1} m³/h across {} zones. Capacity needed {q_capacity_required:.1} m³/h after applying each zone's hygienic minimum. Design capacity {q_design:.1} m³/h.", served.len()),
                    format!("Zugeordnete Außenluft {q_served:.1} m³/h für {} Zonen. Erforderliche Kapazität {q_capacity_required:.1} m³/h nach Berücksichtigung des hygienischen Mindestwerts jeder Zone. Auslegungskapazität {q_design:.1} m³/h.", served.len()),
                ));
            if q_capacity_required > q_design {
                bc = bc.remedy(Remedy::at_least(vent_subject(vent, path("designAirflowM3H")), Quantity::new(QuantityKind::VentilationRate, q_design), Quantity::new(QuantityKind::VentilationRate, q_capacity_required),
                    loc(
                        format!("Increase design outdoor-air capacity to at least {q_capacity_required:.1} m³/h."),
                        format!("Auslegungs-Außenluftkapazität auf mindestens {q_capacity_required:.1} m³/h erhöhen."),
                    )));
            }
        }
        out.push(bc.build());
    }

    {
        let q_fan_m3_h = vent.fan_q_v_m3_s * 3600.0;
        let mut bf = CheckResult::assess(
            format!("din16798-5-1.fan-flow.{}", vent.id), "DIN EN 16798-5-1", ClauseId::new("EN 16798-5-1", "§6.1", "q_fan"),
            vent_subject(vent, path("fanQVM3S")), loc("Fan operating flow vs design", "Ventilator-Betriebsvolumenstrom vs. Auslegung"),
        ).annex(doc.annex);
        if q_fan_m3_h <= q_design * (1.0 + 1e-6) {
            bf = bf.status(CheckStatus::Pass)
                .utilization(Quantity::new(QuantityKind::VentilationRate, q_fan_m3_h.min(q_design)), Quantity::new(QuantityKind::VentilationRate, q_design.max(1e-9)))
                .explanation(loc(
                    format!("Fan flow {q_fan_m3_h:.1} m³/h vs design {q_design:.1} m³/h"),
                    format!("Ventilatorvolumenstrom {q_fan_m3_h:.1} m³/h gegenüber Auslegung {q_design:.1} m³/h"),
                ));
        } else {
            bf = bf.utilization(Quantity::new(QuantityKind::VentilationRate, q_fan_m3_h), Quantity::new(QuantityKind::VentilationRate, q_design.max(1e-9)))
                .explanation(loc(
                    format!("Fan flow {q_fan_m3_h:.1} m³/h exceeds design {q_design:.1} m³/h"),
                    format!("Ventilatorvolumenstrom {q_fan_m3_h:.1} m³/h überschreitet Auslegung {q_design:.1} m³/h"),
                ))
                .remedy(Remedy::at_most(vent_subject(vent, path("fanQVM3S")), Quantity::new(QuantityKind::VentilationRate, vent.fan_q_v_m3_s), Quantity::new(QuantityKind::VentilationRate, q_design_m3_s),
                    loc(
                        format!("Reduce fan operating flow to at most {q_design:.1} m³/h ({q_design_m3_s:.4} m³/s)."),
                        format!("Ventilator-Betriebsvolumenstrom auf höchstens {q_design:.1} m³/h ({q_design_m3_s:.4} m³/s) senken."),
                    )));
        }
        out.push(bf.build());
    }

    let bound = sfp_bound(vent.sfp_required_class);
    let mut bs = CheckResult::assess(
        format!("din16798-3.sfp.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "Table 10", "SFP"),
        vent_subject(vent, path("sfpWM3S")), loc("Specific fan power", "Spezifische Ventilatorleistung"),
    ).annex(doc.annex).utilization(Quantity::new(QuantityKind::Power, vent.sfp_w_m3_s), Quantity::new(QuantityKind::Power, bound))
    .explanation(loc(format!("SFP={:.0} W/(m³/s); class {} bound {:.0}", vent.sfp_w_m3_s, vent.sfp_required_class, bound), format!("SFP={:.0} W/(m³/s); Klasse {} Grenze {:.0}", vent.sfp_w_m3_s, vent.sfp_required_class, bound)));
    if vent.sfp_w_m3_s > bound {
        bs = bs.remedy(Remedy::at_most(vent_subject(vent, path("sfpWM3S")), Quantity::new(QuantityKind::Power, vent.sfp_w_m3_s), Quantity::new(QuantityKind::Power, bound),
            loc(format!("Reduce SFP to at most {bound:.0} W/(m³/s) (SFP class {}).", vent.sfp_required_class), format!("SFP auf höchstens {bound:.0} W/(m³/s) senken (SFP-Klasse {}).", vent.sfp_required_class))));
    }
    out.push(bs.build());

    match heat_recovery_eta_min(&vent.system_type) {
        None => out.push(CheckResult::assess(
            format!("din16798-3.hr.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§7.3", "η"),
            vent_subject(vent, path("heatRecoveryEta")), loc("Heat recovery efficiency", "Wärmerückgewinnungsgrad"),
        ).not_applicable(loc("Natural/hybrid systems have no HR efficiency requirement.", "Natürliche/hybride Systeme ohne WRG-Anforderung.")).annex(doc.annex).build()),
        Some(eta_min) => {
            let mut bh = CheckResult::assess(
                format!("din16798-3.hr.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§7.3", "η"),
                vent_subject(vent, path("heatRecoveryEta")), loc("Heat recovery efficiency", "Wärmerückgewinnungsgrad"),
            ).annex(doc.annex).minimum(Quantity::new(QuantityKind::Dimensionless, vent.heat_recovery_eta), Quantity::new(QuantityKind::Dimensionless, eta_min))
            .explanation(loc(format!("Heat-recovery η={:.2}; minimum {:.2}", vent.heat_recovery_eta, eta_min), format!("Wärmerückgewinnungsgrad η={:.2}; Mindestwert {:.2}", vent.heat_recovery_eta, eta_min)));
            if vent.heat_recovery_eta < eta_min {
                bh = bh.remedy(Remedy::at_least(vent_subject(vent, path("heatRecoveryEta")), Quantity::new(QuantityKind::Dimensionless, vent.heat_recovery_eta), Quantity::new(QuantityKind::Dimensionless, eta_min),
                    loc(format!("Increase heat-recovery efficiency to at least {eta_min:.2}."), format!("Wärmerückgewinnungsgrad auf mindestens {eta_min:.2} erhöhen."))));
            }
            out.push(bh.build());
        }
    }

    let (req_filter, req_rank) = required_filter_for_oda(&vent.oda_class);
    let have = filter_rank(&vent.filter_sup_class);
    let mut bf = CheckResult::assess(
        format!("din16798-3.filter.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§7", "filter"),
        vent_subject(vent, path("filterSupClass")), loc("SUP filter vs ODA class", "Zuluftfilter vs. ODA-Klasse"),
    ).annex(doc.annex);
    if have >= req_rank {
        bf = bf.utilization(Quantity::new(QuantityKind::Dimensionless, have as f64), Quantity::new(QuantityKind::Dimensionless, req_rank.max(1) as f64))
            .status(CheckStatus::Pass)
            .explanation(loc(format!("{} with {} OK (need ≥{})", vent.oda_class, vent.filter_sup_class, req_filter), format!("{} mit {} OK (mind. {})", vent.oda_class, vent.filter_sup_class, req_filter)));
    } else {
        let filter_remedy = Remedy {
            target: vent_subject(vent, path("filterSupClass")),
            current: Quantity::new(QuantityKind::Dimensionless, have as f64),
            required: Quantity::new(QuantityKind::Dimensionless, req_rank as f64),
            bound: RemedyBound::OneOf,
            options: vec![req_filter.to_string()],
            action: loc(
                format!("Set SUP filter class to {req_filter}."),
                format!("Zuluftfilterklasse auf {req_filter} setzen."),
            ),
            applicable: true,
        };
        bf = bf.status(CheckStatus::Fail).utilization(Quantity::new(QuantityKind::Dimensionless, (req_rank - have) as f64 + 1.0), Quantity::new(QuantityKind::Dimensionless, 1.0))
            .explanation(loc(format!("{} requires ≥{}; have {}", vent.oda_class, req_filter, vent.filter_sup_class), format!("{} erfordert ≥{}; vorhanden {}", vent.oda_class, req_filter, vent.filter_sup_class)))
            .remedy(filter_remedy);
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
    part_17_inspection_report::extend(vent, doc.annex, &mut out);

    let vent_kind = VentSystemType::parse(&vent.system_type);
    if matches!(vent_kind, VentSystemType::Natural) {
        out.push(CheckResult::assess(
            format!("din16798-3.humid.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§7.4", "humidification"),
            vent_subject(vent, path("humidificationProvidedKgH")), loc("Humidification capacity", "Befeuchtungsleistung"),
        ).not_applicable(loc(
            "Natural ventilation systems have no humidification requirement.",
            "Natürliche Lüftung ohne Befeuchtungsanforderung.",
        )).annex(doc.annex).build());
    } else if vent.humidification_required_kg_h <= 0.0 {
        out.push(CheckResult::assess(
            format!("din16798-3.humid.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§7.4", "humidification"),
            vent_subject(vent, path("humidificationProvidedKgH")), loc("Humidification capacity", "Befeuchtungsleistung"),
        ).annex(doc.annex)
         .status(CheckStatus::Pass)
         .utilization(
            Quantity::new(QuantityKind::Mass, vent.humidification_provided_kg_h),
            Quantity::new(QuantityKind::Mass, vent.humidification_provided_kg_h.abs().max(1e-9)),
         )
         .explanation(loc(
            format!("No humidification required; provided {:.2} kg/h recorded", vent.humidification_provided_kg_h),
            format!("Keine Befeuchtung erforderlich; bereitgestellt {:.2} kg/h erfasst", vent.humidification_provided_kg_h),
         ))
         .build());
    } else {
        let mut bh = CheckResult::assess(
            format!("din16798-3.humid.{}", vent.id), "DIN EN 16798-3", ClauseId::new("EN 16798-3", "§7.4", "humidification"),
            vent_subject(vent, path("humidificationProvidedKgH")), loc("Humidification capacity", "Befeuchtungsleistung"),
        ).annex(doc.annex).minimum(Quantity::new(QuantityKind::Mass, vent.humidification_provided_kg_h), Quantity::new(QuantityKind::Mass, vent.humidification_required_kg_h));
        if vent.humidification_provided_kg_h < vent.humidification_required_kg_h {
            bh = bh.remedy(Remedy::at_least(vent_subject(vent, path("humidificationProvidedKgH")), Quantity::new(QuantityKind::Mass, vent.humidification_provided_kg_h), Quantity::new(QuantityKind::Mass, vent.humidification_required_kg_h),
                loc(format!("Increase humidification capacity to at least {:.2} kg/h.", vent.humidification_required_kg_h), format!("Befeuchtungsleistung auf mindestens {:.2} kg/h erhöhen.", vent.humidification_required_kg_h))));
        }
        out.push(bh.build());
    }

    let mut bd = CheckResult::assess(
        format!("din16798-3.duct.{}", vent.id), "DIN EN 16798-3:2017", ClauseId::new("EN 16798-3", "§9.8.6.2", "Table 19"),
        vent_subject(vent, path("ductLeakageM3SM2")), loc("Ductwork leakage", "Kanalnetzleckage"),
    ).annex(doc.annex);
    if let Some(lim) = duct_leakage_limit(&vent.duct_class, vent.duct_test_pressure_pa).filter(|_| vent.duct_leakage_m3_s_m2.is_finite() && vent.duct_leakage_m3_s_m2 >= 0.0) {
        bd = bd.utilization(Quantity::new(QuantityKind::AirPermeability, vent.duct_leakage_m3_s_m2), Quantity::new(QuantityKind::AirPermeability, lim))
            .explanation(loc(format!("f={:.8}; limit {:.8} m³/(s·m²) at {:.0} Pa, class {}. System leakage classification only; test basis requires EN 12599.", vent.duct_leakage_m3_s_m2, lim, vent.duct_test_pressure_pa, vent.duct_class), format!("f={:.8}; Grenzwert {:.8} m³/(s·m²) bei {:.0} Pa, Klasse {}. Nur Klassifikation der Systemleckage; Prüfgrundlage nach EN 12599 erforderlich.", vent.duct_leakage_m3_s_m2, lim, vent.duct_test_pressure_pa, vent.duct_class)));
        if vent.duct_leakage_m3_s_m2 > lim {
            bd = bd.remedy(Remedy::at_most(vent_subject(vent, path("ductLeakageM3SM2")), Quantity::new(QuantityKind::AirPermeability, vent.duct_leakage_m3_s_m2), Quantity::new(QuantityKind::AirPermeability, lim),
                loc(format!("Reduce duct leakage to at most {lim:.8} m³/(s·m²)."), format!("Kanalnetzleckage auf höchstens {lim:.8} m³/(s·m²) senken."))));
        }
    } else {
        bd = bd.status(CheckStatus::UnverifiedBasis).explanation(loc("Enter a supported leakage class, a finite positive test pressure and a finite nonnegative measured leakage.", "Unterstützte Dichtheitsklasse, endlichen positiven Prüfdruck und endliche nichtnegative gemessene Leckage eingeben."));
    }
    out.push(bd.build());

    let fan_energy = CheckResult::assess(
        format!("din16798-5-1.fan.{}", vent.id), "DIN EN 16798-5-1:2017", ClauseId::new("EN 16798-5-1", "§6.1", "Fan input estimate"),
        vent_subject(vent, path("sfpWM3S")), loc("Annual fan electricity estimate", "Geschätzter jährlicher Ventilatorstrombedarf"),
    ).annex(doc.annex);
    out.push(match part_5_1::fan_energy_kwh(vent.sfp_w_m3_s, vent.fan_q_v_m3_s, vent.fan_t_run_h) {
        Some(energy) => fan_energy.status(CheckStatus::Info).explanation(loc(
            format!("{energy:.1} kWh/a at the recorded fan operating flow and constant specific fan power over the entered run hours."),
            format!("{energy:.1} kWh/a bei erfasstem Ventilator-Betriebsvolumenstrom und konstanter spezifischer Ventilatorleistung über die eingetragene Laufzeit."),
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
                Some(energy) => check.status(CheckStatus::Info).explanation(loc(format!("{energy:.2} kWh for {}-{month:02}; national simplified controller energy is zero. Full EN Method 2, defrost and system heat losses are not assessed.", e.year), format!("{energy:.2} kWh für {}-{month:02}; der nationale vereinfachte Steuerungsenergiebedarf ist null. Die vollständige EN-Methode 2, Abtauung und Systemwärmeverluste sind nicht bewertet.", e.year))),
                None => check.status(CheckStatus::UnverifiedBasis).explanation(loc("Select the Slovenian simplified scope and provide a reference, valid year, bounded monthly run hours, both installed powers and a supported control factor.", "Slowenischen vereinfachten Anwendungsbereich wählen sowie Nachweis, gültiges Jahr, zulässige monatliche Laufzeit, beide installierten Leistungen und unterstützten Steuerungsfaktor angeben.")),
            }.build());
        }
        let total = slovenia_monthly::annual_energy_kwh(monthly);
        let annual = CheckResult::assess(format!("din16798-5-2.si-annual.{}", vent.id), "TSG-1-004:2022", ClauseId::new("TSG-1-004", "§8.3.2.1", "annual installed fan power"), vent_subject(vent, path("monthlyFanEvidence")), loc("Slovenian annual fan electricity", "Slowenischer jährlicher Ventilatorstrombedarf")).annex(doc.annex);
        out.push(match total {
            Some(energy) => annual.status(CheckStatus::Info).explanation(loc(format!("{energy:.2} kWh for {}; sum of all twelve documented months under the national simplified method. Full EN Method 2 is not assessed.", e.year), format!("{energy:.2} kWh für {}; Summe aller zwölf dokumentierten Monate nach dem nationalen vereinfachten Verfahren. Die vollständige EN-Methode 2 ist nicht bewertet.", e.year))),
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
        "din16798-7.n50", "DIN EN 16798-7", ClauseId::new("EN 16798-7", "§6.1", "airtightness evidence"),
        SubjectRef::new("", "envelopeN50HInv", loc("Building envelope", "Gebäudehülle")),
        loc("Airtightness evidence", "Luftdichtheitsnachweis"),
    ).annex(doc.annex).status(CheckStatus::UnverifiedBasis).explanation(loc(
        "The recorded n50 alone does not establish an applicable airtightness limit or a valid measurement basis.",
        "Der erfasste n50-Wert allein belegt weder einen anwendbaren Luftdichtheitsgrenzwert noch eine gültige Messgrundlage.",
    )).build());
    out.push(CheckResult::assess(
        "din16798-7.infiltration", "DIN EN 16798-7", ClauseId::new("EN 16798-7", "§6.1", "infiltration"),
        SubjectRef::new("", "envelopeVolumeM3", loc("Building envelope volume", "Gebäudehüllvolumen")),
        loc("Infiltration calculation", "Infiltrationsberechnung"),
    ).annex(doc.annex).status(CheckStatus::UnverifiedBasis).explanation(loc(
        "The selected calculation method, exposure and pressure evidence needed for infiltration are not documented.",
        "Das gewählte Berechnungsverfahren sowie die erforderlichen Nachweise zu Exposition und Druck für die Infiltration fehlen.",
    )).build());
    out.push(CheckResult::assess(
        "din16798-7.cellar", "DIN EN 16798-7", ClauseId::new("EN 16798-7", "§6.2", "cellar"),
        SubjectRef::new("", "cellarVentilationM3H", loc("Cellar", "Keller")),
        loc("Cellar ventilation", "Kellerlüftung"),
    ).annex(doc.annex).status(CheckStatus::UnverifiedBasis).explanation(loc(
        "The cellar applicability and ventilation design basis are not documented; floor area alone does not establish a required airflow.",
        "Anwendbarkeit und Auslegungsgrundlage der Kellerlüftung sind nicht dokumentiert; die Fläche allein belegt keinen erforderlichen Luftvolumenstrom.",
    )).build());

    let usage = doc.zones.first().map(|z| parse_usage(&z.usage_type)).unwrap_or(OccupancyType::Office);
    let sb_min = part_5_1::night_setback_min_k(usage);
    let mut bs = CheckResult::assess(
        "din16798-5-1.setback", "DIN EN 16798-5-1", ClauseId::new("EN 16798-5-1", "§6.2", "setback"),
        SubjectRef::new("", "nightSetbackK", loc("Building", "Gebäude")),
        loc("Night setback", "Nachtabsenkung"),
    ).annex(doc.annex).minimum(Quantity::new(QuantityKind::Temperature, doc.night_setback_k), Quantity::new(QuantityKind::Temperature, sb_min))
    .explanation(loc(format!("Δθ_night={:.1} K; min {:.1} K", doc.night_setback_k, sb_min), format!("Δθ_Nacht={:.1} K; min. {:.1} K", doc.night_setback_k, sb_min)));
    if doc.night_setback_k < sb_min {
        bs = bs.remedy(Remedy::at_least(SubjectRef::new("", "nightSetbackK", loc("Building", "Gebäude")), Quantity::new(QuantityKind::Temperature, doc.night_setback_k), Quantity::new(QuantityKind::Temperature, sb_min),
            loc(format!("Increase night setback to at least {sb_min:.1} K."), format!("Nachtabsenkung auf mindestens {sb_min:.1} K erhöhen."))));
    }
    out.push(bs.build());
    out
}

#[cfg(test)]
mod duct_leakage_tests {
    use super::*;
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
            let expected = match c[3] { "pass" => CheckStatus::Pass, "fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
            assert_eq!(actual.status, expected, "{line}");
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

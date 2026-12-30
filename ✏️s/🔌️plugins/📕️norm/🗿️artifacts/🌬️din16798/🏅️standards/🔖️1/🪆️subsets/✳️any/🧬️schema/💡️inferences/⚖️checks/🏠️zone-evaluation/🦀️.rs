//! 🏠️ DIN EN 16798 zone evaluation: comfort, pollution, acoustics and thermal checks of one zone.

use super::*;

pub(super) fn evaluate_zone(doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot, _zi: usize, zone: &ZoneDocument, annex: &annex_params::AnnexParams) -> Vec<CheckResult> {
    use part_1::*;
    let mut out = Vec::new();
    let cat = parse_category(&zone.comfort_category);
    let usage = parse_usage(&zone.usage_type);
    let method = VentMethod::parse(&zone.vent_method);
    let path = |field: &str| format!("zones[id={}].{field}", zone.id);
    let linked = doc.vent_systems.iter().find(|v| v.id == zone.vent_system_id);
    push_unrecognised(&mut out, doc.annex, &loc(format!("Room «{}»", zone.name), format!("Raum «{}»", zone.name)), &zone_choices(zone), |field, label| SubjectRef::new(&zone.id, path(field), label));
    let linked_name = linked.map(|v| v.name.as_str()).unwrap_or("—");
    let linked_type = linked.map(|v| VentSystemType::parse(&v.system_type));
    check_zone_ventilation_link(doc, zone, &mut out, &path, linked, linked_name);
    check_zone_temperatures(doc, zone, &mut out, cat, usage, &path);
    check_zone_personal_fan(doc, zone, &mut out, &path);
    check_zone_clothing_insulation(doc, zone, &mut out, cat, &path);
    check_zone_air_quality(doc, zone, annex, &mut out, cat, usage, method, &path, linked_name, linked_type);
    check_zone_occupancy(doc, zone, &mut out, usage, &path);
    if let Some(result) = unoccupied_ventilation_report::check(zone, usage, doc.annex) {
        out.push(result);
    }
    check_zone_humidity(doc, zone, linked, &mut out, cat, &path);
    check_zone_light_noise_and_draught(doc, zone, &mut out, cat, usage, &path);
    if doc.annex == AnnexChoice::De && (zone.local_thermal_comfort.is_some() || ComfortModel::parse(&zone.comfort_model).is_fixed_hvac()) {
        local_comfort_report::extend(zone, &mut out);
    }
    out
}

/// 📜️ The clause `part` of EN 16798-1; a clause of the national annex (`NA.`) stands only in the German edition, so it cites that one.
fn part_1_clause(part: &str, section: &str) -> ClauseId {
    ClauseId::new(if part.contains("NA.") { "DIN EN 16798-1:2022-03" } else { "EN 16798-1" }, part, section)
}

/// 🧱️ Checks the ventilation system a zone links to.
fn check_zone_ventilation_link(
    doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot,
    zone: &ZoneDocument,
    out: &mut Vec<CheckResult>,
    path: &dyn Fn(&str) -> String,
    linked: Option<&semio_s_artifact_norm_din16798_model::VentSystemDocument>,
    linked_name: &str,
) {
    {
        let mut bi = CheckResult::assess(
            format!("din16798.zone.ventSystem.{}", zone.id), "DIN EN 16798 integrity", ClauseId::new("EN 16798-1", "§5", "input"),
            zone_subject(zone, path("ventSystemId")), loc("Linked ventilation system", "Verknüpfte Lüftungsanlage"),
        ).annex(doc.annex);
        if linked.is_some() {
            bi = bi.evidence_only(CheckStatus::Info).explanation(loc(
                format!("The room «{}» is linked to the ventilation system «{linked_name}».", zone.name),
                format!("Der Raum «{}» ist mit der Lüftungsanlage «{linked_name}» verknüpft.", zone.name),
            ));
        } else {
            let target = zone_subject(zone, path("ventSystemId"));
            let twin = |name: &str| doc.vent_systems.iter().filter(|vent| vent.name == name).count() > 1;
            let names: Vec<String> = doc.vent_systems.iter().map(|vent| if twin(&vent.name) || vent.name.trim().is_empty() { format!("«{}» ({})", vent.name, vent.id) } else { format!("«{}»", vent.name) }).collect();
            let (missing_en, missing_de) = match zone.vent_system_id.trim() {
                "" => (format!("The room «{}» is not linked to a ventilation system.", zone.name), format!("Der Raum «{}» ist mit keiner Lüftungsanlage verknüpft.", zone.name)),
                id => (
                    format!("The room «{}» is linked to a ventilation system with the identifier «{id}», which the document does not contain.", zone.name),
                    format!("Der Raum «{}» ist mit einer Lüftungsanlage der Kennung «{id}» verknüpft, die das Dokument nicht enthält.", zone.name),
                ),
            };
            bi = bi.status(CheckStatus::Fail).explanation(loc(missing_en, missing_de)).remedy(if names.is_empty() {
                Remedy::advisory(target, loc("Add a ventilation system and link the room to it.", "Eine Lüftungsanlage hinzufügen und den Raum damit verknüpfen."))
            } else {
                Remedy::one_of(target, doc.vent_systems.iter().map(|v| v.id.clone()).collect(), loc(
                    format!("Link the room to an existing ventilation system: {}.", names.join(", ")),
                    format!("Den Raum mit einer vorhandenen Lüftungsanlage verknüpfen: {}.", names.join(", ")),
                ))
            });
        }
        out.push(bi.build());
    }
}

/// 🪵️ Compares the zone's seasonal design temperatures with the relevant reference values.
fn check_zone_temperatures(
    doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot,
    zone: &ZoneDocument,
    out: &mut Vec<CheckResult>,
    cat: ComfortCategory,
    usage: OccupancyType,
    path: &dyn Fn(&str) -> String,
) {
    use part_1::*;
    let clause = if doc.annex == AnnexChoice::De { "Table NA.3" } else { "Table B.2" };
    let (limits, reads) = record_ndp_reads(|| seasonal_design_temperatures_for_zone(doc.annex, zone, cat));
    for (summer, season, measure, value, label) in [
        (true, "summer", "tOpSummerC", zone.t_op_summer_c, loc("Summer design temperature", "Auslegungstemperatur Sommer")),
        (false, "winter", "tOpWinterC", zone.t_op_winter_c, loc("Winter design temperature", "Auslegungstemperatur Winter")),
    ] {
        let target = zone_subject(zone, path(measure));
        let b = CheckResult::assess(
            format!("din16798-1.top.{season}.{}", zone.id), "DIN EN 16798-1", part_1_clause(clause, "θ_op"),
            target.clone(), label,
        ).annex(doc.annex);
        if summer && ComfortModel::parse(&zone.comfort_model) == ComfortModel::Adaptive {
            out.push(b.not_applicable(loc(
                "Use the selected adaptive comfort assessment for summer.",
                "Für den Sommer gilt die gewählte adaptive Komfortbewertung.",
            )).build());
            continue;
        }
        let Some((heating, cooling)) = limits else {
            let message = if doc.annex == AnnexChoice::De && usage == OccupancyType::Residential {
                ("Confirm a living room or bedroom in a dwelling unit over 250 m², category II, fixed HVAC, 1.2 met, summer clothing 0.5 clo and air speed below 0.1 m/s under NA.1 and NA.3.", "Wohn- oder Schlafzimmer in einer Wohneinheit über 250 m², Kategorie II, feste Heiz- und Kühlanlage, 1,2 met, Sommerbekleidung 0,5 clo und Luftgeschwindigkeit unter 0,1 m/s nach NA.1 und NA.3 bestätigen.")
            } else {
                ("Confirm a room use and design basis covered by the temperature table.", "Eine von der Temperaturtabelle erfasste Raumnutzung und Auslegungsgrundlage bestätigen.")
            };
            out.push(b.status(CheckStatus::UnverifiedBasis).explanation(loc(message.0, message.1)).build());
            continue;
        };
        let current = semio_s_plugin_norm_compliance::temperature_c(value);
        let confirmed = zone.comfort_model.trim() == "fixed_hvac_seasonal_operating" && zone.mechanical_cooling != semio_s_artifact_norm_din16798_model::MechanicalCooling::Absent;
        let needs_system_evidence = doc.annex == AnnexChoice::De && usage == OccupancyType::Residential && !confirmed;
        let result = if summer {
            let limit = semio_s_plugin_norm_compliance::temperature_c(cooling);
            let b = b.temperature_c_utilization(value, cooling).explanation(loc(
                format!("Summer design temperature {value:.1} °C. Reference cooling maximum {cooling:.1} °C."),
                format!("Auslegungstemperatur Sommer {} °C. Richtwert Kühlmaximum {} °C.", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{cooling:.1}"))),
            ));
            if needs_system_evidence {
                b.status(CheckStatus::UnverifiedBasis).explanation(loc(
                    format!("Summer design temperature {value:.1} °C; reference {cooling:.1} °C. Confirm mechanical cooling operates in summer and heating in winter."),
                    format!("Auslegungstemperatur Sommer {} °C; Richtwert {} °C. Mechanische Kühlung im Sommer und Heizung im Winter bestätigen.", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{cooling:.1}"))),
                ))
            } else if value > cooling {
                b.remedy(Remedy::at_most(target, current, limit, loc(
                    format!("Lower the summer design temperature to at most {cooling:.1} °C."),
                    format!("Auslegungstemperatur Sommer auf höchstens {} °C senken.", semio_s_plugin_norm_compliance::german_number(format_args!("{cooling:.1}"))),
                )))
            } else { b }
        } else {
            let limit = semio_s_plugin_norm_compliance::temperature_c(heating);
            let b = b.temperature_c_minimum(value, heating).explanation(loc(
                format!("Winter design temperature {value:.1} °C. Reference heating minimum {heating:.1} °C."),
                format!("Auslegungstemperatur Winter {} °C. Richtwert Heizminimum {} °C.", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{heating:.1}"))),
            ));
            if needs_system_evidence {
                b.status(CheckStatus::UnverifiedBasis).explanation(loc(
                    format!("Winter design temperature {value:.1} °C; reference {heating:.1} °C. Confirm heating operates in winter and mechanical cooling in summer."),
                    format!("Auslegungstemperatur Winter {} °C; Richtwert {} °C. Heizung im Winter und mechanische Kühlung im Sommer bestätigen.", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{heating:.1}"))),
                ))
            } else if value < heating {
                b.remedy(Remedy::at_least(target, current, limit, loc(
                    format!("Raise the winter design temperature to at least {heating:.1} °C."),
                    format!("Auslegungstemperatur Winter auf mindestens {} °C erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{heating:.1}"))),
                )))
            } else { b }
        };
        let result = if doc.annex == AnnexChoice::De && usage == OccupancyType::Residential && !needs_system_evidence {
            result.explanation(loc(
                format!("{season} design temperature {value:.1} °C; reference {} °C. NA.3 assumes 40% winter and 60% summer relative humidity, winter clothing 1.0 clo and the confirmed seasonal systems.", if summer { cooling } else { heating }),
                format!("Auslegungstemperatur {} {} °C; Richtwert {} °C. NA.3 setzt 40 % relative Luftfeuchte im Winter und 60 % im Sommer, Winterbekleidung 1,0 clo sowie die bestätigten saisonalen Anlagen voraus.", if summer { "Sommer" } else { "Winter" }, semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}")), semio_s_plugin_norm_compliance::german_number(if summer { cooling } else { heating })),
            ))
        } else { result };
        let cited: Vec<_> = reads.iter().copied().filter(|id| id.ends_with(if summer { "summer-max" } else { "winter-min" })).collect();
        out.push(result.build().citing(&cited));
    }
}

/// 🌀️ Reports the documented workplace-fan correction without replacing annual comfort assessment.
fn check_zone_personal_fan(
    doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot,
    zone: &ZoneDocument,
    out: &mut Vec<CheckResult>,
    path: &dyn Fn(&str) -> String,
) {
    if zone.comfort_model.trim() != "fixed_hvac_personal_fan" { return; }
    let builder = CheckResult::assess(
        format!("din16798-1.personal-fan.{}", zone.id), "DIN EN 16798-1",
        ClauseId::new("DIN EN 16798-1:2022-03", "Table NA.5", "Δθ_o"),
        zone_subject(zone, path("airSpeedMS")), loc("Personally controlled fan correction", "Korrektur durch persönlich geregelten Ventilator"),
    ).annex(doc.annex);
    let (correction, reads) = record_ndp_reads(|| part_1::personal_fan_temperature_correction(doc.annex, zone));
    let result = if let Some(correction) = correction {
        builder.status(CheckStatus::Info).explanation(loc(
            format!("With documented personal fan control and adjustable clothing, the tabulated correction at {:.1} m/s is {correction:.1} K. This reference does not establish annual comfort compliance.", zone.air_speed_m_s),
            format!("Bei dokumentierter persönlicher Ventilatorregelung und anpassbarer Bekleidung beträgt die tabellierte Korrektur bei {} m/s {} K. Dieser Richtwert belegt nicht die jährliche Komforterfüllung.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", zone.air_speed_m_s)), semio_s_plugin_norm_compliance::german_number(format_args!("{correction:.1}"))),
        ))
    } else {
        builder.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Confirm German category II office use, a personally controlled workplace fan and adjustable clothing, summer temperature above 26 °C, 1.2 met, clothing between 0.3 and 1.0 clo, and a tabulated air speed of 0.6, 0.9 or 1.2 m/s.",
            "Deutsche Büronutzung der Kategorie II, persönlich regelbaren Arbeitsplatzventilator und anpassbare Bekleidung, Sommertemperatur über 26 °C, 1,2 met, Bekleidung zwischen 0,3 und 1,0 clo sowie eine tabellierte Luftgeschwindigkeit von 0,6, 0,9 oder 1,2 m/s bestätigen.",
        ))
    };
    out.push(result.build().citing(&reads));
}

/// 🔩️ Checks the clothing insulation and the seasonal comfort bands of a zone.
fn check_zone_clothing_insulation(
    doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot,
    zone: &ZoneDocument,
    out: &mut Vec<CheckResult>,
    cat: ComfortCategory,
    path: &dyn Fn(&str) -> String,
) {
    use part_1::*;
    let clo_summer = zone.clothing_clo;
    let clo_winter = 1.0;
    if ComfortModel::parse(&zone.comfort_model) == ComfortModel::Adaptive {
        for (suffix, title_en, title_de) in [
            ("pmv.summer", "Summer PMV (ISO 7730)", "Sommer-PMV (ISO 7730)"),
            ("ppd.summer", "Summer PPD (ISO 7730)", "Sommer-PPD (ISO 7730)"),
            ("pmv.winter", "Winter PMV (ISO 7730)", "Winter-PMV (ISO 7730)"),
            ("ppd.winter", "Winter PPD (ISO 7730)", "Winter-PPD (ISO 7730)"),
        ] {
            out.push(CheckResult::assess(
                format!("din16798-1.{suffix}.{}", zone.id), "DIN EN 16798-1", ClauseId::new("EN 16798-1", "§7.2", "PMV"),
                zone_subject(zone, path("comfortModel")), loc(title_en, title_de),
            ).annex(doc.annex)
            .not_applicable(loc(
                "Adaptive model selected; PMV/PPD (ISO 7730) are not evaluated under Annex B.2.",
                "Adaptives Modell gewählt; PMV/PPD (ISO 7730) werden unter Anhang B.2 nicht bewertet.",
            )).build());
        }
        if doc.annex == AnnexChoice::De {
            out.push(hourly_comfort_report::check(zone));
            return;
        }
        let target = zone_subject(zone, path("tOpSummerC"));
        let b = CheckResult::assess(
            format!("din16798-1.adaptive.{}", zone.id), "DIN EN 16798-1", ClauseId::new("EN 16798-1", "B.2.2 / Figure B.1", "θ_c"),
            target.clone(), loc("Adaptive comfort (running-mean)", "Adaptiver Komfort (Außenluftmittel)"),
        ).annex(doc.annex);
        let ((range, bounds), reads) = record_ndp_reads(|| (adaptive_running_mean_range_c(), adaptive_operative_bounds(doc.theta_rm_c, cat)));
        let Some((lower, upper)) = bounds else {
            out.push(b.status(CheckStatus::UnverifiedBasis).explanation(loc(
                format!("Figure B.1 defines categories I to III for a running-mean outdoor temperature strictly between {} and {} °C.", range.0, range.1),
                format!("Bild B.1 definiert Kategorien I bis III für gleitende Außenluftmittelwerte größer als {} und kleiner als {} °C.", semio_s_plugin_norm_compliance::german_number(range.0), semio_s_plugin_norm_compliance::german_number(range.1)),
            )).build().citing(&reads));
            return;
        };
        let t = zone.t_op_summer_c;
        let current = semio_s_plugin_norm_compliance::temperature_c(t);
        let minimum = semio_s_plugin_norm_compliance::temperature_c(lower);
        let maximum = semio_s_plugin_norm_compliance::temperature_c(upper);
        let explanation = loc(
            format!("Operative temperature {t:.1} °C. Category {:?} design range {lower:.1}–{upper:.1} °C at running mean {:.1} °C.", cat, doc.theta_rm_c),
            format!("Operative Temperatur {} °C. Auslegungsbereich für Kategorie {:?} {}–{} °C bei gleitendem Mittelwert {} °C.", semio_s_plugin_norm_compliance::german_number(format_args!("{t:.1}")), cat, semio_s_plugin_norm_compliance::german_number(format_args!("{lower:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{upper:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", doc.theta_rm_c))),
        );
        let assessment = if t < lower {
            b.temperature_c_minimum(t, lower).remedy(Remedy::at_least(target, current, minimum, loc(
                format!("Raise the operative temperature to at least {lower:.1} °C."),
                format!("Operative Temperatur auf mindestens {} °C erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{lower:.1}"))),
            )))
        } else if t > upper {
            b.temperature_c_utilization(t, upper).remedy(Remedy::at_most(target, current, maximum, loc(
                format!("Lower the operative temperature to at most {upper:.1} °C."),
                format!("Operative Temperatur auf höchstens {} °C senken.", semio_s_plugin_norm_compliance::german_number(format_args!("{upper:.1}"))),
            )))
        } else {
            b.temperature_c_utilization(t, upper)
        };
        out.push(assessment.explanation(explanation).build().citing(&reads));
    } else {
        if doc.annex == AnnexChoice::De && zone.hourly_comfort.is_some() {
            out.push(hourly_comfort_report::check(zone));
        } else {
            out.push(CheckResult::assess(
                format!("din16798-1.adaptive.{}", zone.id), "DIN EN 16798-1", ClauseId::new("EN 16798-1", "Annex B.2", "θ_c"),
                zone_subject(zone, path("comfortModel")),
                loc("Adaptive comfort (running-mean)", "Adaptiver Komfort (Außenluftmittel)"),
            ).annex(doc.annex)
            .not_applicable(loc(
                "Fixed HVAC comfort model selected; Annex B.2 adaptive comfort does not apply.",
                "Festes HVAC-Komfortmodell gewählt; adaptiver Komfort nach Anhang B.2 gilt nicht.",
            )).build());
        }

        let (lim, vote_reads) = record_ndp_reads(|| pmv_limit(cat));
        let (plim, share_reads) = record_ndp_reads(|| ppd_limit(cat));
        let pmv_s = pmv_iso7730(zone.t_op_summer_c, zone.rh_percent, zone.air_speed_m_s, zone.metabolic_rate_met, clo_summer);
        let mut bp_s = CheckResult::assess(
            format!("din16798-1.pmv.summer.{}", zone.id), "DIN EN 16798-1", ClauseId::new("EN 16798-1", "§7.2.2", "PMV"),
            zone_subject(zone, path("tOpSummerC")), loc("Summer PMV (ISO 7730)", "Sommer-PMV (ISO 7730)"),
        ).annex(doc.annex).utilization(Quantity::new(QuantityKind::Dimensionless, pmv_s.abs()), Quantity::new(QuantityKind::Dimensionless, lim))
        .explanation(loc(format!("Summer PMV={pmv_s:.3} at {clo_summer:.2} clo; |PMV| < {lim}"), format!("Sommer-PMV={} bei {} clo; |PMV| < {}", semio_s_plugin_norm_compliance::german_number(format_args!("{pmv_s:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{clo_summer:.2}")), semio_s_plugin_norm_compliance::german_number(lim))));
        if pmv_s.abs() >= lim {
            if let Some(t_req) = invert_t_op_for_pmv(zone.rh_percent, zone.air_speed_m_s, zone.metabolic_rate_met, clo_summer, lim * 0.55, pmv_s > 0.0) {
            bp_s = bp_s.remedy(Remedy::exactly(zone_subject(zone, path("tOpSummerC")), semio_s_plugin_norm_compliance::temperature_c(zone.t_op_summer_c), semio_s_plugin_norm_compliance::temperature_c(t_req),
                loc(format!("Set summer operative temperature to ≈{t_req:.1} °C so |PMV| < {lim}."), format!("Operative Sommertemperatur auf ≈{} °C setzen, damit |PMV| < {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{t_req:.1}")), semio_s_plugin_norm_compliance::german_number(lim)))));
            }
        }
        out.push(vote_basis(bp_s, pmv_s, pmv_s.abs(), lim).build().citing(&vote_reads));
        let ppd_s = ppd_from_pmv(pmv_s);
        let mut bppd_s = CheckResult::assess(
            format!("din16798-1.ppd.summer.{}", zone.id), "DIN EN 16798-1", ClauseId::new("EN 16798-1", "§7.2.2", "PPD"),
            zone_subject(zone, path("tOpSummerC")), loc("Summer PPD (ISO 7730)", "Sommer-PPD (ISO 7730)"),
        ).annex(doc.annex).utilization(Quantity::new(QuantityKind::Dimensionless, ppd_s), Quantity::new(QuantityKind::Dimensionless, plim))
        .explanation(loc(format!("Summer PPD={ppd_s:.1} %; must stay below {plim:.0} %"), format!("Sommer-PPD={} %; muss unter {plim:.0} % bleiben", semio_s_plugin_norm_compliance::german_number(format_args!("{ppd_s:.1}")))));
        if ppd_s >= plim {
            if let Some(t_req) = invert_t_op_for_pmv(zone.rh_percent, zone.air_speed_m_s, zone.metabolic_rate_met, clo_summer, lim * 0.55, pmv_s > 0.0) {
            bppd_s = bppd_s.remedy(Remedy::exactly(zone_subject(zone, path("tOpSummerC")), semio_s_plugin_norm_compliance::temperature_c(zone.t_op_summer_c), semio_s_plugin_norm_compliance::temperature_c(t_req),
                loc(format!("Adjust summer θ_op to ≈{t_req:.1} °C to keep PPD < {plim:.0} %."), format!("Operative Sommertemperatur auf ≈{} °C anpassen, damit PPD < {plim:.0} %.", semio_s_plugin_norm_compliance::german_number(format_args!("{t_req:.1}"))))));
            }
        }
        out.push(vote_basis(bppd_s, pmv_s, ppd_s, plim).build().citing(&share_reads));

        let pmv_w = pmv_iso7730(zone.t_op_winter_c, zone.rh_percent, zone.air_speed_m_s, zone.metabolic_rate_met, clo_winter);
        let mut bp_w = CheckResult::assess(
            format!("din16798-1.pmv.winter.{}", zone.id), "DIN EN 16798-1", ClauseId::new("EN 16798-1", "§7.2.2", "PMV"),
            zone_subject(zone, path("tOpWinterC")), loc("Winter PMV (ISO 7730)", "Winter-PMV (ISO 7730)"),
        ).annex(doc.annex).utilization(Quantity::new(QuantityKind::Dimensionless, pmv_w.abs()), Quantity::new(QuantityKind::Dimensionless, lim))
        .explanation(loc(format!("Winter PMV={pmv_w:.3} at an assumed {clo_winter:.2} clo; |PMV| < {lim}"), format!("Winter-PMV={} bei angenommenen {} clo; |PMV| < {}", semio_s_plugin_norm_compliance::german_number(format_args!("{pmv_w:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{clo_winter:.2}")), semio_s_plugin_norm_compliance::german_number(lim))));
        if pmv_w.abs() >= lim {
            if let Some(t_req) = invert_t_op_for_pmv(zone.rh_percent, zone.air_speed_m_s, zone.metabolic_rate_met, clo_winter, lim * 0.55, pmv_w > 0.0) {
            bp_w = bp_w.remedy(Remedy::exactly(zone_subject(zone, path("tOpWinterC")), semio_s_plugin_norm_compliance::temperature_c(zone.t_op_winter_c), semio_s_plugin_norm_compliance::temperature_c(t_req),
                loc(format!("Set winter operative temperature to ≈{t_req:.1} °C so |PMV| < {lim}."), format!("Operative Wintertemperatur auf ≈{} °C setzen, damit |PMV| < {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{t_req:.1}")), semio_s_plugin_norm_compliance::german_number(lim)))));
            }
        }
        out.push(vote_basis(bp_w, pmv_w, pmv_w.abs(), lim).build().citing(&vote_reads));
        let ppd_w = ppd_from_pmv(pmv_w);
        let mut bppd_w = CheckResult::assess(
            format!("din16798-1.ppd.winter.{}", zone.id), "DIN EN 16798-1", ClauseId::new("EN 16798-1", "§7.2.2", "PPD"),
            zone_subject(zone, path("tOpWinterC")), loc("Winter PPD (ISO 7730)", "Winter-PPD (ISO 7730)"),
        ).annex(doc.annex).utilization(Quantity::new(QuantityKind::Dimensionless, ppd_w), Quantity::new(QuantityKind::Dimensionless, plim))
        .explanation(loc(format!("Winter PPD={ppd_w:.1} %; must stay below {plim:.0} %"), format!("Winter-PPD={} %; muss unter {plim:.0} % bleiben", semio_s_plugin_norm_compliance::german_number(format_args!("{ppd_w:.1}")))));
        if ppd_w >= plim {
            if let Some(t_req) = invert_t_op_for_pmv(zone.rh_percent, zone.air_speed_m_s, zone.metabolic_rate_met, clo_winter, lim * 0.55, pmv_w > 0.0) {
            bppd_w = bppd_w.remedy(Remedy::exactly(zone_subject(zone, path("tOpWinterC")), semio_s_plugin_norm_compliance::temperature_c(zone.t_op_winter_c), semio_s_plugin_norm_compliance::temperature_c(t_req),
                loc(format!("Adjust winter θ_op to ≈{t_req:.1} °C to keep PPD < {plim:.0} %."), format!("Operative Wintertemperatur auf ≈{} °C anpassen, damit PPD < {plim:.0} %.", semio_s_plugin_norm_compliance::german_number(format_args!("{t_req:.1}"))))));
            }
        }
        out.push(vote_basis(bppd_w, pmv_w, ppd_w, plim).build().citing(&share_reads));
    }
}

/// 🧮️ Grades a predicted vote or its share of dissatisfied: met only strictly below the category limit, as the category table writes it. A vote without a finite, settled value stays unverified and shows no utilisation.
pub(super) fn vote_basis(check: CheckBuilder, vote: f64, value: f64, limit: f64) -> CheckBuilder {
    if vote.is_finite() {
        return check.status(if value < limit { CheckStatus::Pass } else { CheckStatus::Fail });
    }
    check.evidence_only(CheckStatus::UnverifiedBasis).explanation(loc(
        "Outside the range of our model: the calculation of the predicted mean vote does not settle for the recorded temperature, humidity, air speed, activity and clothing. Correct these inputs.",
        "Außerhalb des Bereichs unseres Modells: Die Berechnung des vorausgesagten mittleren Votums konvergiert für die erfassten Werte von Temperatur, Feuchte, Luftgeschwindigkeit, Aktivität und Bekleidung nicht. Diese Eingaben korrigieren.",
    ))
}

/// 🪑️ Reports the typical occupancy the usage category implies for the zone's floor area next to the declared occupancy.
fn check_zone_occupancy(
    doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot,
    zone: &ZoneDocument,
    out: &mut Vec<CheckResult>,
    usage: OccupancyType,
    path: &dyn Fn(&str) -> String,
) {
    let builder = CheckResult::assess(
        format!("din16798-1.occupancy.{}", zone.id), "DIN EN 16798-1", ClauseId::new("EN 16798-1", "Annex B", "occupancy"),
        zone_subject(zone, path("occupants")), loc("Typical occupancy of the usage category", "Typische Belegung der Nutzungsart"),
    ).annex(doc.annex);
    let Some((ndp_id, density)) = part_1::typical_occupancy_ndp(usage).and_then(|id| semio_s_plugin_norm_compliance::ndp_number_opt(id, doc.annex).map(|density| (id, density))) else {
        out.push(builder.not_applicable(loc(
            "The standard defines no typical occupancy for this usage category.",
            "Die Norm legt für diese Nutzungsart keine typische Belegung fest.",
        )).build());
        return;
    };
    let typical = zone.floor_area_m2 / density;
    let declared = zone.occupants;
    let (note_en, note_de) = if f64::from(declared) > typical * (1.0 + 1e-9) {
        (" The declared occupancy exceeds the typical one; confirm it as the project design occupancy.", " Die angegebene Belegung übersteigt die typische; sie ist als Projektauslegung zu bestätigen.")
    } else { ("", "") };
    let verified = semio_s_plugin_norm_compliance::ndp_is_verified_for(ndp_id, doc.annex);
    let (basis_en, basis_de) = if verified { ("", "") } else { (" Unverified basis: the density awaits a check against EN 16798-1 Annex B.", " Ungeprüfte Grundlage: die Dichte ist noch gegen EN 16798-1 Anhang B zu prüfen.") };
    let builder = builder.informative(Quantity::new(QuantityKind::Dimensionless, typical)).ndp(ndp_id);
    out.push(builder.explanation(loc(
        format!("Typical occupancy {typical:.1} persons at {density:.1} m² per person. Declared {declared} persons.{note_en}{basis_en}"),
        format!("Typische Belegung {} Personen bei {} m² je Person. Angegeben {declared} Personen.{note_de}{basis_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{typical:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{density:.1}"))),
    )).build());
}

/// ⚙️ Checks the ventilation method, the outdoor air flow and the carbon dioxide level of a zone.
#[allow(clippy::too_many_arguments, reason = "the extracted phase keeps the locals of its original function as explicit parameters")]
fn check_zone_air_quality(
    doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot,
    zone: &ZoneDocument,
    annex: &annex_params::AnnexParams,
    out: &mut Vec<CheckResult>,
    cat: ComfortCategory,
    usage: OccupancyType,
    method: VentMethod,
    path: &dyn Fn(&str) -> String,
    linked_name: &str,
    linked_type: Option<VentSystemType>,
) {
    use part_1::*;
    let (room_co2, co2_reads) = record_ndp_reads(|| match (annex.choice, usage) {
        (AnnexChoice::En, OccupancyType::Residential) => residential_co2_above_outdoor_ppm(&zone.usage_type, cat),
        (AnnexChoice::De, OccupancyType::Residential) => None,
        _ => Some(co2_above_outdoor_ppm(annex.choice, cat)),
    });
    let method_delta = room_co2.unwrap_or(0.0);
    let (q_design, mut vent_reads) = record_ndp_reads(|| required_outdoor_air_for_zone(annex.choice, zone));
    let project_airflow = part_3::recorded_project_outdoor_air(doc, zone, || q_design.ok());
    let q_method = match project_airflow {
        Ok(Some((_, required))) => required,
        Ok(None) => q_design.unwrap_or(0.0),
        Err(()) => 0.0,
    };
    let ((q_mixed, hygienic_rate), hygiene_reads) = record_ndp_reads(|| (hygienic_outdoor_air_minimum_m3_h(zone.occupants, usage), hygienic_outdoor_air_per_person_l_s()));
    if usage != OccupancyType::Residential {
        vent_reads.extend(hygiene_reads);
    }
    let q_hygiene = match project_airflow {
        Ok(Some((factor, _))) => part_3::hygienic_outdoor_air_at_diffusers_m3_h(q_mixed, factor),
        _ => q_mixed,
    };
    let q_req = q_method.max(q_hygiene);
    let hygiene_clause = match annex.choice {
        AnnexChoice::De => "NA.5.1.1",
        AnnexChoice::En => "B.3.1.1",
    };
    let q = zone.outdoor_air_supplied_m3_h;
    let method_clause = match (method, usage, annex.choice) {
        (VentMethod::Method3PredefinedRates, _, AnnexChoice::De)
            => ("NA.5.1.4", "Applicability of Method 3", "Anwendbarkeit von Verfahren 3"),
        (VentMethod::Method1PerceivedAirQuality, OccupancyType::Residential, AnnexChoice::De) if q_design.is_ok()
            => ("Tables NA.6/NA.7", "Method 1 large-dwelling supply", "Verfahren 1 Zuluft großer Wohneinheiten"),
        (_, OccupancyType::Residential, AnnexChoice::De)
            => ("NA.5.2", "Dwelling ventilation design basis", "Auslegungsgrundlage für Wohnungslüftung"),
        (VentMethod::Method1PerceivedAirQuality, OccupancyType::Residential, _)
            => ("Table B.11 (3)", "Method 1 residential supply", "Methode 1 Wohnraum-Zuluft"),
        (VentMethod::Method1PerceivedAirQuality, _, AnnexChoice::De)
            => ("Tables NA.6/NA.7", "Method 1 perceived air quality", "Methode 1 empfundene Luftqualität"),
        (VentMethod::Method1PerceivedAirQuality, _, AnnexChoice::En)
            => ("Tables B.6/B.7", "Method 1 perceived air quality", "Methode 1 empfundene Luftqualität"),
        (VentMethod::Method2LimitConcentration, _, AnnexChoice::De)
            => ("Table NA.9", "Method 2 CO₂ limit concentration", "Methode 2 CO₂-Grenzkonzentration"),
        (VentMethod::Method2LimitConcentration, OccupancyType::Residential, AnnexChoice::En)
            => ("Table B.12", "Method 2 residential CO₂ limit concentration", "Methode 2 CO₂-Grenzkonzentration für Wohnräume"),
        (VentMethod::Method2LimitConcentration, _, AnnexChoice::En)
            => ("Table B.9", "Method 2 CO₂ limit concentration", "Methode 2 CO₂-Grenzkonzentration"),
        (VentMethod::Method3PredefinedRates, OccupancyType::Residential, _)
            => ("Table B.11 (2)", "Method 3 residential supply per person", "Methode 3 Wohnraum-Zuluft je Person"),
        (VentMethod::Method3PredefinedRates, _, _)
            => ("Table B.10", "Method 3 predefined office rates", "Methode 3 vorgegebene Büro-Luftvolumenströme"),
    };
    let system_note = match linked_type {
        Some(VentSystemType::Natural) => ("natural ventilation system", "natürliche Lüftung"),
        Some(VentSystemType::DecentralMech) => ("decentral mechanical system", "dezentrale mechanische Lüftung"),
        Some(VentSystemType::CentralMech) => ("central mechanical system", "zentrale mechanische Lüftung"),
        None => ("unresolved system", "unaufgelöste Anlage"),
    };
    let governing_clause = if q_hygiene > q_method { hygiene_clause } else { method_clause.0 };
    let (mut explanation_en, mut explanation_de) = (
        format!("Supplied {q:.1} m³/h. Required {q_req:.1} m³/h. Served by «{linked_name}» ({}).", system_note.0),
        format!("Zugeführt {} m³/h. Erforderlich {} m³/h. Versorgt durch «{linked_name}» ({}).", semio_s_plugin_norm_compliance::german_number(format_args!("{q:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{q_req:.1}")), system_note.1),
    );
    if q_hygiene > 0.0 && q_design.is_ok() && project_airflow.is_ok() {
        explanation_en.push_str(&format!(" Design method {q_method:.1} m³/h. Hygienic minimum {q_mixed:.1} m³/h at {hygienic_rate} L/s per person with complete mixing ({hygiene_clause})."));
        explanation_de.push_str(&format!(" Auslegungsverfahren {} m³/h. Hygienischer Mindestwert {} m³/h bei {} l/s je Person und vollständiger Vermischung ({hygiene_clause}).", semio_s_plugin_norm_compliance::german_number(format_args!("{q_method:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{q_mixed:.1}")), semio_s_plugin_norm_compliance::german_number(hygienic_rate)));
        if q_hygiene > q_mixed {
            explanation_en.push_str(&format!(" The recorded mixing raises this minimum to {q_hygiene:.1} m³/h at the diffusers."));
            explanation_de.push_str(&format!(" Die erfasste Durchmischung erhöht diesen Mindestwert am Luftdurchlass auf {} m³/h.", semio_s_plugin_norm_compliance::german_number(format_args!("{q_hygiene:.1}"))));
        }
    }
    if let Err(gap) = q_design {
        let reason = match gap {
            OutdoorAirBasisGap::OutsideDefaultTable => (
                "The published default table does not define an airflow rate for these inputs. Use a verified project design basis.",
                "Die veröffentlichte Standardtabelle enthält für diese Angaben keinen Luftvolumenstrom. Eine verifizierte Projektauslegung verwenden.",
            ),
            OutdoorAirBasisGap::GermanMethod3 => (
                "The German national annex excludes Method 3. Use the design basis applicable to the building.",
                "Der deutsche Nationale Anhang schließt Verfahren 3 aus. Die für das Gebäude geltende Auslegungsgrundlage verwenden.",
            ),
            OutdoorAirBasisGap::GermanResidentialBasis => (
                "German dwelling design requires the entire unit's floor area. Apply DIN 1946-6 up to 250 m² and the non-residential design rules above 250 m².",
                "Die deutsche Wohnungslüftung erfordert die Fläche der gesamten Nutzeinheit. Bis 250 m² gilt DIN 1946-6, oberhalb gelten die Auslegungsregeln für Nichtwohngebäude.",
            ),
            OutdoorAirBasisGap::ResidentialRoomType => (
                "Select living room or bedroom to apply the residential supply-air design basis in Tables B.11 and B.12.",
                "Wohnzimmer oder Schlafzimmer wählen, um die Wohnraum-Zuluftgrundlage nach Tabellen B.11 und B.12 anzuwenden.",
            ),
            OutdoorAirBasisGap::ResidentialEmissionRate => (
                "Table B.12 sets the CO₂ increment for the room. Use Method 1 or Method 3 for the supply airflow until the occupant CO₂ emission rate is documented.",
                "Tabelle B.12 legt den CO₂-Anstieg für den Raum fest. Für den Zuluftvolumenstrom Verfahren 1 oder 3 verwenden, bis die CO₂-Emission je Person belegt ist.",
            ),
            OutdoorAirBasisGap::GermanVeryLowPollutionEvidence => (
                "NA.6.2 requires written client approval, product-selection documentation and an indoor-air acceptance plan for the very-low-pollution design class.",
                "Für die Auslegung als sehr schadstoffarm nach NA.6.2 sind die schriftliche Zustimmung des Bauherrn, die Dokumentation der Bauproduktauswahl und ein Abnahmeplan für die Raumluft erforderlich.",
            ),
            OutdoorAirBasisGap::NoPositiveCo2Gradient => (
                "The permitted indoor CO₂ concentration must be above the outdoor concentration for dilution to determine a flow.",
                "Die zulässige CO₂-Innenkonzentration muss über der Außenkonzentration liegen, damit sich ein Verdünnungsvolumenstrom bestimmen lässt.",
            ),
        };
        explanation_en = reason.0.into();
        explanation_de = reason.1.into();
        if q_hygiene > 0.0 {
            explanation_en.push_str(&format!(" Complete-mixing hygienic minimum {q_hygiene:.1} m³/h."));
            explanation_de.push_str(&format!(" Hygienischer Mindestwert bei vollständiger Vermischung {} m³/h.", semio_s_plugin_norm_compliance::german_number(format_args!("{q_hygiene:.1}"))));
        }
    }
    let (standard_part, clause) = match project_airflow {
        Ok(Some((factor, required))) => {
            explanation_en.push_str(&format!(" Documented ventilation effectiveness {factor:.3} gives {required:.1} m³/h outdoor air at the diffusers under DIN EN 16798-3:2017 §10.1.2."));
            explanation_de.push_str(&format!(" Die nachgewiesene Lüftungseffektivität {} ergibt nach DIN EN 16798-3:2017 §10.1.2 am Luftdurchlass {} m³/h Außenluft.", semio_s_plugin_norm_compliance::german_number(format_args!("{factor:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{required:.1}"))));
            if required >= q_hygiene {
                ("DIN EN 16798-3", ClauseId::new("EN 16798-3", "10.1.2", "q_V,ODA"))
            } else {
                ("DIN EN 16798-1", part_1_clause(governing_clause, "q"))
            }
        }
        Err(()) => {
            explanation_en.push_str(" The project ventilation-effectiveness correction needs a positive factor, its evidence reference, an applicable non-residential mechanical system and a verified breathing-zone target.");
            explanation_de.push_str(" Für die projektspezifische Korrektur sind ein positiver Faktor, der zugehörige Nachweis, eine geeignete mechanische Anlage im Nichtwohngebäude und ein nachgewiesener Volumenstrom im Atembereich erforderlich.");
            ("DIN EN 16798-1", part_1_clause(governing_clause, "q"))
        }
        Ok(None) => ("DIN EN 16798-1", part_1_clause(governing_clause, "q")),
    };
    let co2_emission = co2_emission_ndp(method, zone.occupants).filter(|_| q_design.is_ok());
    let co2_emission_open = q >= q_hygiene && co2_emission.is_some_and(|id| !semio_s_plugin_norm_compliance::ndp_is_verified_for(id, annex.choice));
    if co2_emission_open {
        explanation_en.push_str(" Unverified basis: the CO₂ emission rate per person awaits a check against EN 16798-1 Annex B.");
        explanation_de.push_str(" Ungeprüfte Grundlage: die CO₂-Emission je Person ist noch gegen EN 16798-1 Anhang B zu prüfen.");
    }
    let q_perceived = part_3::perceived_air_beside_dilution_m3_h(doc, zone).filter(|perceived| q_design.is_ok() && project_airflow.is_ok() && *perceived > q_method);
    if let Some(perceived) = q_perceived {
        explanation_en.push_str(&format!(" Method 2 counts only the CO₂ of the persons and asks for {q_method:.1} m³/h; method 1, which also counts the emissions of the building, asks for {perceived:.1} m³/h."));
        explanation_de.push_str(&format!(" Verfahren 2 zählt nur das CO₂ der Personen und verlangt {} m³/h; Verfahren 1 zählt auch die Emissionen des Gebäudes und verlangt {} m³/h.", semio_s_plugin_norm_compliance::german_number(format_args!("{q_method:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{perceived:.1}"))));
    }
    let building_open = q >= q_req && q_perceived.is_some_and(|perceived| q < perceived);
    if building_open {
        explanation_en.push_str(" Confirm that the building needs no more air, or supply the higher flow.");
        explanation_de.push_str(" Bestätigen, dass das Gebäude nicht mehr Luft benötigt, oder den höheren Volumenstrom zuführen.");
    }
    let mut bv = CheckResult::assess(
        format!("din16798-1.vent.{}", zone.id), standard_part, clause,
        zone_subject(zone, path("outdoorAirSuppliedM3H")), loc(format!("{}: outdoor air in m³/h", method_clause.1), format!("{}: Außenluft in m³/h", method_clause.2)),
    ).annex(doc.annex).minimum(hourly(q), hourly(q_req))
    .explanation(loc(explanation_en, explanation_de));
    if (q_design.is_err() || project_airflow.is_err()) && q >= q_req {
        bv = bv.status(CheckStatus::UnverifiedBasis);
    }
    if co2_emission_open || building_open {
        bv = bv.status(CheckStatus::UnverifiedBasis);
    } else if q < q_req {
        bv = bv.remedy(Remedy::at_least(zone_subject(zone, path("outdoorAirSuppliedM3H")), hourly(q), hourly(q_req),
            loc(
                format!("Raise outdoor air on this zone (system «{linked_name}») to at least {q_req:.1} m³/h."),
                format!("Außenluft dieser Zone (Anlage «{linked_name}») auf mindestens {} m³/h erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{q_req:.1}"))),
            )));
    }
    out.push(bv.build().citing(&vent_reads));

    let dco2 = (zone.co2_ppm - doc.outdoor_co2_ppm).max(0.0);
    let effective_limit_above = method_delta;
    let co2_clause = match (annex.choice, usage) {
        (AnnexChoice::De, OccupancyType::Residential) => "NA.5.2",
        (AnnexChoice::De, _) => "Table NA.9",
        (AnnexChoice::En, OccupancyType::Residential) => "Table B.12",
        (AnnexChoice::En, _) => "Table B.9",
    };
    let workplace_en = if annex.choice == AnnexChoice::De && usage != OccupancyType::Residential && zone.co2_ppm > 1000.0 {
        " For German workplaces, review the measurement-based actions in ASR A3.6."
    } else { "" };
    let workplace_de = if workplace_en.is_empty() { "" } else {
        " Für deutsche Arbeitsstätten die messwertbezogenen Maßnahmen der ASR A3.6 berücksichtigen."
    };
    let mut bc = CheckResult::assess(
        format!("din16798-1.co2.{}", zone.id), "DIN EN 16798-1", part_1_clause(co2_clause, "CO2"),
        zone_subject(zone, path("co2Ppm")), loc("CO₂ above outdoor", "CO₂ über Außenluft"),
    ).annex(doc.annex);
    if room_co2.is_some() {
        bc = bc.utilization(Quantity::new(QuantityKind::Dimensionless, dco2), Quantity::new(QuantityKind::Dimensionless, effective_limit_above))
            .explanation(loc(format!("ΔCO₂={dco2:.0} ppm; limit {effective_limit_above:.0} ppm (Cat {:?}, {}).{workplace_en}", cat, annex.choice.label()), format!("ΔCO₂={dco2:.0} ppm; Grenzwert {effective_limit_above:.0} ppm (Kat. {:?}, {}).{workplace_de}", cat, annex.choice.label())));
    }
    if annex.choice == AnnexChoice::De && usage == OccupancyType::Residential {
        bc = bc.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Confirm the dwelling-unit design basis under NA.5.2 before applying a design criterion.",
            "Vor Anwendung eines Auslegungskriteriums die Auslegungsgrundlage der Wohneinheit nach NA.5.2 bestätigen.",
        ));
    } else if room_co2.is_none() {
        bc = bc.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Select living room or bedroom to apply the corresponding residential CO₂ criterion in Table B.12.",
            "Wohnzimmer oder Schlafzimmer wählen, um das zugehörige CO₂-Kriterium für Wohnräume nach Tabelle B.12 anzuwenden.",
        ));
    } else if dco2 > effective_limit_above {
        let target_ppm = doc.outdoor_co2_ppm + effective_limit_above;
        let q_boost = if dco2 > 0.0 { q * (dco2 / effective_limit_above) } else { q_req };
        let q_needed = q_boost.max(q_req);
        bc = bc
            .remedy(Remedy::at_most(
                zone_subject(zone, path("co2Ppm")),
                Quantity::new(QuantityKind::Dimensionless, zone.co2_ppm),
                Quantity::new(QuantityKind::Dimensionless, target_ppm),
                loc(
                    format!("Reduce design CO₂ to at most {target_ppm:.0} ppm, or raise outdoor air on system «{linked_name}» to ≥{q_boost:.0} m³/h."),
                    format!("Auslegungs-CO₂ auf höchstens {target_ppm:.0} ppm senken oder Außenluft an Anlage «{linked_name}» auf ≥{q_boost:.0} m³/h erhöhen."),
                ),
            ))
            .remedy(Remedy::advisory(zone_subject(zone, path("outdoorAirSuppliedM3H")), loc(
                format!("Raise outdoor-air flow to at least {q_needed:.1} m³/h to dilute CO₂, then enter the CO₂ concentration that results."),
                format!("Außenluftvolumenstrom zur CO₂-Verdünnung auf mindestens {} m³/h erhöhen und danach die sich ergebende CO₂-Konzentration eintragen.", semio_s_plugin_norm_compliance::german_number(format_args!("{q_needed:.1}"))),
            )));
    }
    out.push(bc.build().citing(&co2_reads));
}

/// 💧 Reports the humidity control design values and checks the known humidification equipment.
fn check_zone_humidity(
    doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot,
    zone: &ZoneDocument,
    linked: Option<&VentSystemDocument>,
    out: &mut Vec<CheckResult>,
    cat: ComfortCategory,
    path: &dyn Fn(&str) -> String,
) {
    let clause = if doc.annex == AnnexChoice::De { "Table NA.10" } else { "Table B.16" };
    let subject = zone_subject(zone, path("rhPercent"));
    let mut brh = CheckResult::assess(
        format!("din16798-1.rh.{}", zone.id), "DIN EN 16798-1", part_1_clause(clause, "RH"),
        subject.clone(), loc("Humidity control design", "Auslegung der Luftfeuchteregelung"),
    ).annex(doc.annex);
    let (band, reads) = record_ndp_reads(|| part_1::humidity_band(doc.annex, cat));
    let Some((rh_min, rh_max)) = band else {
        out.push(brh.status(CheckStatus::Info).explanation(loc(
            "The table provides humidity-control design references for categories I through III.",
            "Die Tabelle enthält Auslegungsrichtwerte für die Luftfeuchteregelung für die Kategorien I bis III.",
        )).build());
        return;
    };
    let rh = zone.rh_percent;
    let humidifier = linked.is_some_and(|system| system.humidification_provided_kg_h > 0.0);
    let current = Quantity::new(QuantityKind::Dimensionless, rh);
    let minimum = Quantity::new(QuantityKind::Dimensionless, rh_min);
    let maximum = Quantity::new(QuantityKind::Dimensionless, rh_max);
    if rh <= rh_max && humidifier {
        brh = brh.minimum(current, minimum);
        if rh < rh_min {
            brh = brh.remedy(Remedy::at_least(subject, current, minimum, loc(
                format!("Raise the humidification design setpoint to at least {rh_min:.0} %."),
                format!("Auslegungssollwert der Befeuchtung auf mindestens {rh_min:.0} % erhöhen."),
            )));
        }
    } else {
        brh = brh.utilization(current, maximum).status(CheckStatus::Info);
    }
    out.push(brh.explanation(loc(
        format!("Design relative humidity {rh:.0} %. For installed humidity control, the humidification reference is {rh_min:.0} % and the dehumidification reference is {rh_max:.0} %."),
        format!("Relative Auslegungsfeuchte {rh:.0} %. Bei vorhandener Luftfeuchteregelung beträgt der Richtwert für Befeuchtung {rh_min:.0} % und für Entfeuchtung {rh_max:.0} %."),
    )).build().citing(&reads));
}

/// 🔅️ Checks the available illuminance, sound and draught inputs.
fn check_zone_light_noise_and_draught(
    doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot,
    zone: &ZoneDocument,
    out: &mut Vec<CheckResult>,
    cat: ComfortCategory,
    usage: OccupancyType,
    path: &dyn Fn(&str) -> String,
) {
    use part_1::*;
    let lighting_rule = if doc.annex == AnnexChoice::De { "NA.7 / DIN EN 12464-1" } else { "Table B.18" };
    let light_target = zone_subject(zone, path("illuminanceLx"));
    let mut bi = CheckResult::assess(
        format!("din16798-1.illuminance.{}", zone.id), "DIN EN 16798-1", part_1_clause(lighting_rule, "E_m"),
        light_target.clone(), loc("Maintained task illuminance", "Wartungswert der Beleuchtungsstärke"),
    ).annex(doc.annex);
    let (minimum, reads) = record_ndp_reads(|| illuminance_min_lx(usage));
    if let Some(minimum) = minimum {
        let reading = Quantity::new(QuantityKind::Dimensionless, zone.illuminance_lx);
        let required = Quantity::new(QuantityKind::Dimensionless, minimum);
        bi = bi.minimum(reading, required).explanation(loc(
            format!("Maintained task illuminance {:.0} lx. Reference minimum {minimum:.0} lx.", zone.illuminance_lx),
            format!("Wartungswert der Beleuchtungsstärke {:.0} lx. Referenzminimum {minimum:.0} lx.", zone.illuminance_lx),
        ));
        if zone.illuminance_lx < minimum {
            bi = bi.remedy(Remedy::at_least(light_target, reading, required, loc(
                format!("Raise the maintained task illuminance to at least {minimum:.0} lx."),
                format!("Wartungswert der Beleuchtungsstärke auf mindestens {minimum:.0} lx erhöhen."),
            )));
        }
    } else {
        bi = bi.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Select an applicable task-specific criterion for this room's lighting design.",
            "Ein zutreffendes tätigkeitsbezogenes Kriterium für die Lichtplanung dieses Raums wählen.",
        ));
    }
    out.push(bi.build().citing(&reads));

    let sound_rule = if doc.annex == AnnexChoice::De { "Table NA.11" } else { "Table B.20" };
    let sound_target = zone_subject(zone, path("noiseDb"));
    let mut bn = CheckResult::assess(
        format!("din16798-1.noise.{}", zone.id), "DIN EN 16798-1", part_1_clause(sound_rule, "L_Aeq,nT"),
        sound_target.clone(), loc("Indoor building-services noise", "Anlagenbedingter Innengeräuschpegel"),
    ).annex(doc.annex);
    let (maximum, reads) = record_ndp_reads(|| acoustic_limit_for_room(doc.annex, &zone.usage_type, cat));
    if let Some(maximum) = maximum {
        let reading = Quantity::new(QuantityKind::Dimensionless, zone.noise_db);
        let limit = Quantity::new(QuantityKind::Dimensionless, maximum);
        let profile = match usage {
            OccupancyType::Office => ("Small-office reference.", "Richtwert für kleine Büros."),
            OccupancyType::Residential if residential_room(&zone.usage_type) == Some("bedroom") => ("Bedroom reference.", "Richtwert für Schlafzimmer."),
            OccupancyType::Residential => ("Living-room reference.", "Richtwert für Wohnzimmer."),
            OccupancyType::Retail => ("Shop reference.", "Richtwert für Ladengeschäfte."),
            OccupancyType::Kitchen => ("Commercial kitchen reference.", "Richtwert für gewerbliche Küchen."),
            _ => ("", ""),
        };
        bn = bn.utilization(reading, limit).explanation(loc(
            format!("Equipment L_Aeq,nT {:.1} dB(A). Design maximum {maximum:.1} dB(A). {}", zone.noise_db, profile.0),
            format!("Anlagenbedingter L_Aeq,nT {} dB(A). Auslegungsmaximum {} dB(A). {}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", zone.noise_db)), semio_s_plugin_norm_compliance::german_number(format_args!("{maximum:.1}")), profile.1),
        ));
        if zone.noise_db > maximum {
            bn = bn.remedy(Remedy::at_most(sound_target, reading, limit, loc(
                format!("Reduce building-services noise to at most {maximum:.1} dB(A)."),
                format!("Anlagenbedingten Geräuschpegel auf höchstens {} dB(A) senken.", semio_s_plugin_norm_compliance::german_number(format_args!("{maximum:.1}"))),
            )));
        }
    } else {
        bn = bn.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "The building-services noise table specifies categories I through III.",
            "Die Tabelle für anlagenbedingte Geräuschpegel enthält die Kategorien I bis III.",
        ));
    }
    out.push(bn.build().citing(&reads));

    let subject = zone_subject(zone, path("airSpeedMS"));
    let clause = if doc.annex == AnnexChoice::De { "Table NA.4" } else { "Table B.3" };
    let mut bd = CheckResult::assess(
        format!("din16798-1.draught.{}", zone.id), "DIN EN 16798-1", part_1_clause(clause, "DR"),
        subject.clone(), loc("Draught rate (ISO 7730)", "Zugluftrate (ISO 7730)"),
    ).annex(doc.annex);
    let t = zone.local_air_temperature_c.unwrap_or(zone.t_op_summer_c);
    let speed = zone.air_speed_m_s;
    let turbulence = zone.turbulence_intensity_percent;
    let (limit, reads) = record_ndp_reads(|| draught_limit_percent(doc.annex, cat));
    let Some(limit) = limit else {
        out.push(bd.not_applicable(loc(
            "The local draught table contains limits for categories I through III.",
            "Die Tabelle für lokale Zugluft enthält Grenzwerte für die Kategorien I bis III.",
        )).build());
        return;
    };
    let recorded = zone.local_air_temperature_c.is_some();
    if !recorded {
        bd = bd.remedy(Remedy::advisory(zone_subject(zone, path("localAirTemperatureC")), loc(
            "Enter the air temperature at the occupants' place.",
            "Lufttemperatur am Aufenthaltsort der Personen eintragen.",
        )));
    }
    let Some(dr) = draught_rate_percent(t, speed, turbulence) else {
        out.push(bd.status(CheckStatus::UnverifiedBasis).explanation(loc(
            "The draught equation requires local air temperature between 20 and 26 °C, speed below 0.5 m/s and turbulence from 10 to 60 %.",
            "Die Zugluftgleichung erfordert eine örtliche Lufttemperatur von 20 bis 26 °C, Luftgeschwindigkeiten unter 0,5 m/s und einen Turbulenzgrad von 10 bis 60 %.",
        )).build());
        return;
    };
    bd = bd.utilization(Quantity::new(QuantityKind::Dimensionless, dr), Quantity::new(QuantityKind::Dimensionless, limit))
        .explanation(loc(
            if recorded { format!("DR {dr:.1} % at a local air temperature of {t:.1} °C, v={speed:.2} m/s and turbulence {turbulence:.0} %. Category limit {limit:.0} %.") } else { format!("The local air temperature is not recorded. Estimated DR {dr:.1} % at v={speed:.2} m/s and turbulence {turbulence:.0} % with the operative design temperature of {t:.1} °C. Category limit {limit:.0} %.") },
            if recorded { format!("Zugluftrate {} % bei einer örtlichen Lufttemperatur von {} °C, v={} m/s und Turbulenzgrad {turbulence:.0} %. Kategoriegrenzwert {limit:.0} %.", semio_s_plugin_norm_compliance::german_number(format_args!("{dr:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{t:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{speed:.2}"))) } else { format!("Die örtliche Lufttemperatur ist nicht erfasst. Geschätzte Zugluftrate {} % bei v={} m/s und Turbulenzgrad {turbulence:.0} % mit der operativen Auslegungstemperatur von {} °C. Kategoriegrenzwert {limit:.0} %.", semio_s_plugin_norm_compliance::german_number(format_args!("{dr:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{speed:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{t:.1}"))) },
        ));
    if !recorded {
        out.push(bd.status(CheckStatus::UnverifiedBasis).build().citing(&reads));
        return;
    }
    let winter = winter_draught_rate(zone).filter(|(_, rate)| dr <= limit && *rate > limit);
    if let Some((cold, rate)) = winter {
        let maximum_speed = maximum_air_speed_for_draught(cold, speed, turbulence, limit);
        bd = bd.status(CheckStatus::UnverifiedBasis).explanation(loc(
            format!("DR {dr:.1} % at the recorded local air temperature of {t:.1} °C, but {rate:.1} % in winter: the same air speed of {speed:.2} m/s at {cold:.1} °C, the winter design temperature or the nearest one the equation covers. Category limit {limit:.0} %."),
            format!("Zugluftrate {} % bei der erfassten örtlichen Lufttemperatur von {} °C, im Winter jedoch {} %: dieselbe Luftgeschwindigkeit von {} m/s bei {} °C, der Auslegungstemperatur im Winter oder der nächsten von der Gleichung erfassten. Kategoriegrenzwert {limit:.0} %.", semio_s_plugin_norm_compliance::german_number(format_args!("{dr:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{t:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{rate:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{speed:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{cold:.1}"))),
        )).remedy(Remedy::at_most(
            subject.clone(),
            Quantity::new(QuantityKind::Dimensionless, speed),
            Quantity::new(QuantityKind::Dimensionless, maximum_speed),
            loc(
                format!("Keep the local air speed at or below {maximum_speed:.3} m/s in winter too."),
                format!("Lokale Luftgeschwindigkeit auch im Winter auf höchstens {} m/s begrenzen.", semio_s_plugin_norm_compliance::german_number(format_args!("{maximum_speed:.3}"))),
            ),
        ));
    }
    if dr > limit {
        let maximum_speed = maximum_air_speed_for_draught(t, speed, turbulence, limit);
        bd = bd.remedy(Remedy::at_most(
            subject,
            Quantity::new(QuantityKind::Dimensionless, speed),
            Quantity::new(QuantityKind::Dimensionless, maximum_speed),
            loc(
                format!("Reduce local air speed to at most {maximum_speed:.3} m/s under the stated temperature and turbulence."),
                format!("Lokale Luftgeschwindigkeit bei der angegebenen Temperatur und Turbulenz auf höchstens {} m/s senken.", semio_s_plugin_norm_compliance::german_number(format_args!("{maximum_speed:.3}"))),
            ),
        ));
    }
    out.push(bd.build().citing(&reads));
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod unit;

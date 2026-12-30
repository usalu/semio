//! 🕳️ Names the input behind a verdict that would otherwise pass only because a value is missing, zero or impossible.

use super::*;

/// 🕳️ One unusable input: its field, why the verdict cannot rest on it and what to enter.
struct Gap {
    target: SubjectRef,
    reason: LocalizedCopy,
    action: LocalizedCopy,
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

/// 🚦️ Whether the verdict still claims a result, or is open only because it cites an unverified value; a failing, inapplicable or otherwise open check already says what is wrong.
fn claims_a_result(check: &CheckResult) -> bool {
    match check.status {
        CheckStatus::Pass | CheckStatus::Warning | CheckStatus::Info => true,
        CheckStatus::UnverifiedBasis => check.unverified_basis() && check.remedies.is_empty(),
        _ => false,
    }
}

pub(super) fn restated(check: &CheckResult) -> CheckBuilder {
    CheckResult::assess(check.id.clone(), check.part.clone(), check.clause.clone(), check.subject.clone(), check.title.clone()).annex(check.annex)
}

fn unverified(check: CheckResult, gaps: Vec<Gap>) -> CheckResult {
    let reasons = |text: fn(&Gap) -> &str| gaps.iter().map(text).collect::<Vec<_>>().join(" ");
    let explanation = loc(reasons(|gap| gap.reason.en.as_str()), reasons(|gap| gap.reason.de.as_str()));
    let restated = restated(&check).evidence_only(CheckStatus::UnverifiedBasis).explanation(explanation);
    gaps.into_iter().fold(restated, |row, gap| row.remedy(Remedy::advisory(gap.target, gap.action))).build()
}

/// 📐️ Whether the design airflow of the zone depends on its floor area.
fn area_enters(zone: &ZoneDocument) -> bool {
    let method = VentMethod::parse(&zone.vent_method);
    method == VentMethod::Method1PerceivedAirQuality || (method == VentMethod::Method3PredefinedRates && parse_usage(&zone.usage_type) != OccupancyType::Residential)
}

fn area_gap(zone: &ZoneDocument) -> Gap {
    Gap {
        target: zone_subject(zone, format!("zones[id={}].floorAreaM2", zone.id)),
        reason: loc(
            format!("The recorded floor area is {} m². The demand per floor area cannot be determined.", zone.floor_area_m2),
            format!("Die erfasste Grundfläche beträgt {} m². Der flächenbezogene Bedarf lässt sich nicht bestimmen.", semio_s_plugin_norm_compliance::german_number(zone.floor_area_m2)),
        ),
        action: loc("Enter the floor area of the zone, above 0 m².", "Grundfläche der Zone eintragen, größer als 0 m²."),
    }
}

/// 🌡️ The unusable climate inputs of a comfort verdict; a room at 0 m/s may be meant, so the text says so.
fn climate_gaps(zone: &ZoneDocument, fields: &[&str]) -> Vec<Gap> {
    let target = |field: &str| zone_subject(zone, format!("zones[id={}].{field}", zone.id));
    fields.iter().filter_map(|&field| {
        let (value, reason, action) = match field {
            "tOpSummerC" => (zone.t_op_summer_c, loc(
                format!("The recorded summer design temperature is {} °C. No occupied room is designed for it.", zone.t_op_summer_c),
                format!("Die erfasste Auslegungstemperatur im Sommer beträgt {} °C. Dafür wird kein belegter Raum ausgelegt.", semio_s_plugin_norm_compliance::german_number(zone.t_op_summer_c)),
            ), loc("Enter the summer design operative temperature.", "Operative Auslegungstemperatur im Sommer eintragen.")),
            "rhPercent" => (zone.rh_percent, loc(
                format!("The recorded relative humidity is {} %, which no occupied room reaches.", zone.rh_percent),
                format!("Die erfasste relative Feuchte beträgt {} %; das erreicht kein belegter Raum.", semio_s_plugin_norm_compliance::german_number(zone.rh_percent)),
            ), loc("Enter the relative humidity of the room.", "Relative Feuchte des Raums eintragen.")),
            "metabolicRateMet" => (zone.metabolic_rate_met, loc(
                format!("The recorded metabolic rate is {} met. Every person releases heat.", zone.metabolic_rate_met),
                format!("Die erfasste Stoffwechselrate beträgt {} met. Jede Person gibt Wärme ab.", semio_s_plugin_norm_compliance::german_number(zone.metabolic_rate_met)),
            ), loc("Enter the metabolic rate of the activity, 1.2 met for office work.", "Stoffwechselrate der Tätigkeit eintragen, 1,2 met für Büroarbeit.")),
            "clothingClo" => (zone.clothing_clo, loc(
                format!("The recorded summer clothing insulation is {} clo, which means no clothing.", zone.clothing_clo),
                format!("Die erfasste Bekleidungsisolation im Sommer beträgt {} clo; das bedeutet unbekleidet.", semio_s_plugin_norm_compliance::german_number(zone.clothing_clo)),
            ), loc("Enter the summer clothing insulation, 0.5 clo for light clothing.", "Bekleidungsisolation im Sommer eintragen, 0,5 clo für leichte Kleidung.")),
            _ => (zone.air_speed_m_s, loc(
                format!("The recorded air speed is {} m/s. Still air may be meant, or the entry is missing.", zone.air_speed_m_s),
                format!("Die erfasste Luftgeschwindigkeit beträgt {} m/s. Ruhende Luft kann gemeint sein, oder die Angabe fehlt.", semio_s_plugin_norm_compliance::german_number(zone.air_speed_m_s)),
            ), loc("Enter the air speed in the occupied zone, 0.05 m/s for still air.", "Luftgeschwindigkeit im Aufenthaltsbereich eintragen, 0,05 m/s für ruhende Luft.")),
        };
        (!positive(value)).then(|| Gap { target: target(field), reason, action })
    }).collect()
}

/// 📏️ The recorded inputs outside the range the predicted vote is defined for; a vote that seems met there proves nothing.
fn vote_range_gaps(zone: &ZoneDocument, winter: bool) -> Vec<Gap> {
    use part_1::{VOTE_AIR_SPEED_M_S, VOTE_CLOTHING_CLO, VOTE_METABOLIC_RATE_MET, VOTE_TEMPERATURE_C, VOTE_VAPOUR_PRESSURE_PA, vapour_pressure_pa};
    let german = |value: f64| semio_s_plugin_norm_compliance::german_number(value);
    let gap = |field: &str, reason: LocalizedCopy| Gap {
        target: zone_subject(zone, format!("zones[id={}].{field}", zone.id)),
        reason,
        action: loc("Correct the entry, or assess the room with a method made for this value.", "Angabe berichtigen oder den Raum mit einem dafür geeigneten Verfahren beurteilen."),
    };
    let (temperature_field, temperature) = if winter { ("tOpWinterC", zone.t_op_winter_c) } else { ("tOpSummerC", zone.t_op_summer_c) };
    let mut ranges = vec![
        (temperature_field, "temperature", "Temperatur", temperature, VOTE_TEMPERATURE_C, "°C"),
        ("airSpeedMS", "air speed", "Luftgeschwindigkeit", zone.air_speed_m_s, VOTE_AIR_SPEED_M_S, "m/s"),
        ("metabolicRateMet", "metabolic rate", "Stoffwechselrate", zone.metabolic_rate_met, VOTE_METABOLIC_RATE_MET, "met"),
    ];
    if !winter {
        ranges.push(("clothingClo", "clothing insulation", "Bekleidungsisolation", zone.clothing_clo, VOTE_CLOTHING_CLO, "clo"));
    }
    let mut gaps: Vec<_> = ranges.into_iter().filter(|(_, _, _, value, (low, high), _)| !(*low..=*high).contains(value)).map(|(field, en, de, value, (low, high), unit)| gap(field, loc(
        format!("The recorded {en} is {value} {unit}. ISO 7730 defines the predicted vote only from {low} to {high} {unit}."),
        format!("Erfasst: {de} {} {unit}. ISO 7730 definiert das vorausgesagte Votum nur von {} bis {} {unit}.", german(value), german(low), german(high)),
    ))).collect();
    let vapour = vapour_pressure_pa(temperature, zone.rh_percent);
    if zone.rh_percent > 100.0 {
        gaps.push(gap("rhPercent", loc(
            format!("The recorded relative humidity is {} %. Air holds at most 100 %.", zone.rh_percent),
            format!("Die erfasste relative Feuchte beträgt {} %. Luft erreicht höchstens 100 %.", german(zone.rh_percent)),
        )));
    } else if vapour > VOTE_VAPOUR_PRESSURE_PA {
        gaps.push(gap("rhPercent", loc(
            format!("The recorded humidity gives a water vapour pressure of {vapour:.0} Pa. ISO 7730 defines the predicted vote only up to {VOTE_VAPOUR_PRESSURE_PA:.0} Pa."),
            format!("Die erfasste Feuchte ergibt einen Wasserdampfdruck von {vapour:.0} Pa. ISO 7730 definiert das vorausgesagte Votum nur bis {VOTE_VAPOUR_PRESSURE_PA:.0} Pa."),
        )));
    }
    gaps
}

/// 🏃️ A vote met at the recorded air speed that is missed once the air speed includes the movement of the body.
fn movement_gap(zone: &ZoneDocument, check: &CheckResult, winter: bool) -> Option<Gap> {
    let (field, temperature, clothing) = if winter { ("tOpWinterC", zone.t_op_winter_c, 1.0) } else { ("tOpSummerC", zone.t_op_summer_c, zone.clothing_clo) };
    let speed = part_1::relative_air_speed_m_s(zone.air_speed_m_s, zone.metabolic_rate_met);
    let vote = part_1::pmv_iso7730(temperature, zone.rh_percent, speed, zone.metabolic_rate_met, clothing);
    let share = part_1::ppd_from_pmv(vote);
    let value = if check.id.contains(".ppd.") { share } else { vote.abs() };
    (value >= check.limit.value).then(|| Gap {
        target: zone_subject(zone, format!("zones[id={}].{field}", zone.id)),
        reason: loc(
            format!("The limit is met only for a person who does not move. At {} met the body adds its own movement to the air: {speed:.2} m/s instead of {:.2} m/s give PMV {vote:.2} and PPD {share:.1} %.", zone.metabolic_rate_met, zone.air_speed_m_s),
            format!("Der Grenzwert ist nur für eine unbewegte Person eingehalten. Bei {} met kommt die Eigenbewegung hinzu: {} m/s statt {} m/s ergeben PMV {} und PPD {} %.", semio_s_plugin_norm_compliance::german_number(zone.metabolic_rate_met), semio_s_plugin_norm_compliance::german_number(format_args!("{speed:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", zone.air_speed_m_s)), semio_s_plugin_norm_compliance::german_number(format_args!("{vote:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{share:.1}"))),
        ),
        action: loc("Raise the operative temperature or lower the air speed until the limit is met with body movement too.", "Operative Temperatur erhöhen oder Luftgeschwindigkeit senken, bis der Grenzwert auch mit Eigenbewegung eingehalten ist."),
    })
}

/// 🗳️ The gaps of one vote: first what is missing, then, where a vote was compared, what lies outside its range and what the movement of the body changes.
fn vote_gaps(zone: &ZoneDocument, check: &CheckResult, fields: &[&str], winter: bool) -> Vec<Gap> {
    let missing = climate_gaps(zone, fields);
    if !missing.is_empty() || check.rated_utilisation().is_none() {
        return missing;
    }
    let outside = vote_range_gaps(zone, winter);
    if outside.is_empty() { movement_gap(zone, check, winter).into_iter().collect() } else { outside }
}

/// 📐️ Whether the recorded unoccupied setback covers less floor than the zone itself has.
fn setback_area_too_small(zone: &ZoneDocument) -> bool {
    use semio_s_artifact_norm_din16798_model::UnoccupiedVentilationOperation as Operation;
    zone.unoccupied_ventilation.as_ref().is_some_and(|record| record.operation != Operation::NonResidentialPurge && record.assessed_area_m2 < zone.floor_area_m2 * (1.0 - 1e-9))
}

/// 🏠️ Reviews the verdicts of one zone.
pub(super) fn review_zone(doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot, zone: &ZoneDocument, checks: Vec<CheckResult>) -> Vec<CheckResult> {
    let target = |field: &str| zone_subject(zone, format!("zones[id={}].{field}", zone.id));
    checks.into_iter().map(|check| {
        if !claims_a_result(&check) {
            return check;
        }
        let gaps = match check.id.strip_suffix(zone.id.as_str()) {
            Some("din16798-1.pmv.summer." | "din16798-1.ppd.summer.") => vote_gaps(zone, &check, &["tOpSummerC", "airSpeedMS", "rhPercent", "metabolicRateMet", "clothingClo"], false),
            Some("din16798-1.pmv.winter." | "din16798-1.ppd.winter.") => vote_gaps(zone, &check, &["airSpeedMS", "rhPercent", "metabolicRateMet"], true),
            Some("din16798-1.adaptive.") if !(part_1::ADAPTIVE_METABOLIC_RATE_MET.0..=part_1::ADAPTIVE_METABOLIC_RATE_MET.1).contains(&zone.metabolic_rate_met) => vec![Gap {
                target: target("metabolicRateMet"),
                reason: loc(
                    format!("The recorded metabolic rate is {} met. The adaptive limits hold for mainly sedentary activity from {} to {} met.", zone.metabolic_rate_met, part_1::ADAPTIVE_METABOLIC_RATE_MET.0, part_1::ADAPTIVE_METABOLIC_RATE_MET.1),
                    format!("Die erfasste Stoffwechselrate beträgt {} met. Die adaptiven Grenzwerte gelten für überwiegend sitzende Tätigkeit von {} bis {} met.", semio_s_plugin_norm_compliance::german_number(zone.metabolic_rate_met), semio_s_plugin_norm_compliance::german_number(part_1::ADAPTIVE_METABOLIC_RATE_MET.0), semio_s_plugin_norm_compliance::german_number(part_1::ADAPTIVE_METABOLIC_RATE_MET.1)),
                ),
                action: loc("Correct the metabolic rate, or select the fixed comfort limits.", "Stoffwechselrate berichtigen oder die festen Komfortgrenzwerte wählen."),
            }],
            Some("din16798-1.top.summer.") => climate_gaps(zone, &["tOpSummerC"]),
            Some("din16798-1.draught.") => climate_gaps(zone, &["airSpeedMS"]),
            Some("din16798-1.rh.") => climate_gaps(zone, &["rhPercent"]),
            Some("din16798-1.co2.") if !positive(zone.co2_ppm) || !doc.outdoor_co2_ppm.is_finite() || zone.co2_ppm < doc.outdoor_co2_ppm => vec![Gap {
                target: target("co2Ppm"),
                reason: loc(
                    format!("The recorded indoor CO₂ concentration is {} ppm and the outdoor concentration {} ppm. An occupied room cannot lie below the outdoor air.", zone.co2_ppm, doc.outdoor_co2_ppm),
                    format!("Die erfasste CO₂-Konzentration beträgt innen {} ppm und außen {} ppm. Ein belegter Raum kann nicht unter der Außenluft liegen.", semio_s_plugin_norm_compliance::german_number(zone.co2_ppm), semio_s_plugin_norm_compliance::german_number(doc.outdoor_co2_ppm)),
                ),
                action: loc(
                    "Enter the indoor CO₂ concentration of the occupied room, not below the outdoor concentration.",
                    "CO₂-Konzentration des belegten Raums eintragen, nicht unter der Außenluftkonzentration.",
                ),
            }],
            Some("din16798-1.noise.") if !positive(zone.noise_db) => vec![Gap {
                target: target("noiseDb"),
                reason: loc(
                    format!("The recorded building-services noise is {} dB(A), which no room reaches.", zone.noise_db),
                    format!("Der erfasste anlagenbedingte Geräuschpegel beträgt {} dB(A); das erreicht kein Raum.", semio_s_plugin_norm_compliance::german_number(zone.noise_db)),
                ),
                action: loc("Enter the measured or designed sound level L_Aeq,nT.", "Gemessenen oder geplanten Schallpegel L_Aeq,nT eintragen."),
            }],
            Some("din16798-1.noise.") if parse_usage(&zone.usage_type) == OccupancyType::Residential && part_1::residential_room(&zone.usage_type).is_none() => vec![Gap {
                target: target("usageType"),
                reason: loc(
                    format!("The recorded {} dB(A) meet {} dB(A), the value for living rooms. Bedrooms have their own, lower value.", zone.noise_db, check.limit.value),
                    format!("Die erfassten {} dB(A) halten {} dB(A) ein, den Wert für Wohnzimmer. Für Schlafzimmer gilt ein eigener, niedrigerer Wert.", semio_s_plugin_norm_compliance::german_number(zone.noise_db), semio_s_plugin_norm_compliance::german_number(check.limit.value)),
                ),
                action: loc("Select living room or bedroom.", "Wohnzimmer oder Schlafzimmer wählen."),
            }],
            Some("din16798-1.vent.unoccupied.") if setback_area_too_small(zone) => vec![Gap {
                target: target("unoccupiedVentilation.assessedAreaM2"),
                reason: loc(
                    format!("The assessed floor area is smaller than the {} m² of the zone. The demand outside occupancy would be too low.", zone.floor_area_m2),
                    format!("Die bewertete Grundfläche ist kleiner als die {} m² der Zone. Der Bedarf bei Nichtbelegung wäre zu niedrig.", semio_s_plugin_norm_compliance::german_number(zone.floor_area_m2)),
                ),
                action: loc("Enter the floor area of the whole room, or of the whole dwelling.", "Grundfläche des ganzen Raums oder der ganzen Wohneinheit eintragen."),
            }],
            Some("din16798-1.vent.") if area_enters(zone) && !positive(zone.floor_area_m2) => vec![area_gap(zone)],
            Some("din16798-1.occupancy.") if !positive(zone.floor_area_m2) => vec![area_gap(zone)],
            Some("din16798-1.vent.") if !positive(check.limit.value) => vec![Gap {
                target: target("occupants"),
                reason: loc(
                    "No persons are recorded and the selected method sizes the outdoor air per person only. No demand can be determined.",
                    "Es sind keine Personen erfasst und das gewählte Verfahren bemisst die Außenluft nur je Person. Es lässt sich kein Bedarf bestimmen.",
                ),
                action: loc(
                    "Enter the design occupancy, or select a method that includes the floor area.",
                    "Auslegungsbelegung eintragen oder ein Verfahren wählen, das die Grundfläche einbezieht.",
                ),
            }],
            _ => Vec::new(),
        };
        if gaps.is_empty() { check } else { unverified(check, gaps) }
    }).collect()
}

/// 🌀️ Reviews the verdicts of one ventilation system; a natural system without a fan or ducts records 0 legitimately.
pub(super) fn review_vent(doc: &semio_s_artifact_norm_din16798_model::Din16798Snapshot, vent: &VentSystemDocument, checks: Vec<CheckResult>) -> Vec<CheckResult> {
    let natural = VentSystemType::parse(&vent.system_type) == VentSystemType::Natural;
    let target = |field: &str| vent_subject(vent, format!("ventSystems[id={}].{field}", vent.id));
    let fan = || loc("This natural ventilation system records no fan.", "Für diese natürliche Lüftungsanlage ist kein Ventilator erfasst.");
    let unsized_zone = doc.zones.iter().find(|zone| zone.vent_system_id == vent.id && zone.ventilation_effectiveness.is_some() && area_enters(zone) && !positive(zone.floor_area_m2));
    checks.into_iter().map(|check| {
        if !claims_a_result(&check) {
            return check;
        }
        let (value, none, gap) = match check.id.strip_suffix(vent.id.as_str()) {
            Some("din16798-3.sfp.") if !positive(vent.sfp_w_m3_s) => (vent.sfp_w_m3_s, Some(fan()), Gap {
                target: target("sfpWM3S"),
                reason: loc(
                    format!("The recorded specific fan power is {} W/(m³/s). A mechanical system cannot move air without power.", vent.sfp_w_m3_s),
                    format!("Die erfasste spezifische Ventilatorleistung beträgt {} W/(m³/s). Eine mechanische Anlage fördert keine Luft ohne Leistung.", semio_s_plugin_norm_compliance::german_number(vent.sfp_w_m3_s)),
                ),
                action: loc("Enter the specific fan power of the system.", "Spezifische Ventilatorleistung der Anlage eintragen."),
            }),
            Some("din16798-5-1.fan-flow.") if !positive(vent.fan_q_v_m3_s) => (vent.fan_q_v_m3_s, Some(fan()), Gap {
                target: target("fanQVM3S"),
                reason: loc(
                    format!("The recorded fan operating flow is {} m³/s. It cannot be compared with the design flow.", vent.fan_q_v_m3_s),
                    format!("Der erfasste Ventilator-Betriebsvolumenstrom beträgt {} m³/s. Er lässt sich nicht mit der Auslegung vergleichen.", semio_s_plugin_norm_compliance::german_number(vent.fan_q_v_m3_s)),
                ),
                action: loc("Enter the operating flow of the fan.", "Betriebsvolumenstrom des Ventilators eintragen."),
            }),
            Some("din16798-3.duct.") if !positive(vent.duct_leakage_m3_s_m2) => (vent.duct_leakage_m3_s_m2, Some(loc("This natural ventilation system records no duct leakage.", "Für diese natürliche Lüftungsanlage ist keine Kanalleckage erfasst.")), Gap {
                target: target("ductLeakageM3SM2"),
                reason: loc(
                    format!("The recorded duct leakage is {} m³/(s·m²). A leakage test always measures a value above 0.", vent.duct_leakage_m3_s_m2),
                    format!("Die erfasste Kanalleckage beträgt {} m³/(s·m²). Eine Dichtheitsprüfung misst immer einen Wert über 0.", semio_s_plugin_norm_compliance::german_number(vent.duct_leakage_m3_s_m2)),
                ),
                action: loc("Enter the leakage measured at the recorded test pressure.", "Beim erfassten Prüfdruck gemessene Leckage eintragen."),
            }),
            Some("din16798-3.humid.") if vent.humidification_required_kg_h.is_nan() || vent.humidification_required_kg_h < 0.0 => (vent.humidification_required_kg_h, None, Gap {
                target: target("humidificationRequiredKgH"),
                reason: loc(
                    format!("The recorded humidification demand is {} kg/h. A demand cannot be negative.", vent.humidification_required_kg_h),
                    format!("Der erfasste Befeuchtungsbedarf beträgt {} kg/h. Ein Bedarf kann nicht negativ sein.", semio_s_plugin_norm_compliance::german_number(vent.humidification_required_kg_h)),
                ),
                action: loc("Enter the humidification demand, or 0 kg/h where none is required.", "Befeuchtungsbedarf eintragen oder 0 kg/h, wenn keiner besteht."),
            }),
            Some("din16798-3.humid.") if natural => (vent.humidification_required_kg_h, None, Gap {
                target: target("systemType"),
                reason: loc(
                    format!("A humidification demand of {} kg/h is recorded for a natural ventilation system, which has no humidifier.", vent.humidification_required_kg_h),
                    format!("Für eine natürliche Lüftungsanlage ist ein Befeuchtungsbedarf von {} kg/h erfasst; sie hat keinen Befeuchter.", semio_s_plugin_norm_compliance::german_number(vent.humidification_required_kg_h)),
                ),
                action: loc("Correct the system type or the humidification demand.", "Anlagentyp oder Befeuchtungsbedarf berichtigen."),
            }),
            Some("din16798-5-1.fan.") if ![vent.sfp_w_m3_s, vent.fan_q_v_m3_s, vent.fan_t_run_h].into_iter().all(positive) => {
                let (field, value, unit) = [("sfpWM3S", vent.sfp_w_m3_s, "W/(m³/s)"), ("fanQVM3S", vent.fan_q_v_m3_s, "m³/s"), ("fanTRunH", vent.fan_t_run_h, "h")].into_iter().find(|(_, value, _)| !positive(*value)).unwrap_or(("fanTRunH", 0.0, "h"));
                (value, (field != "fanTRunH").then(fan), Gap {
                    target: target(field),
                    reason: loc(
                        format!("The estimate would be 0 kWh because one entry is {value} {unit}. The fan may stand still all year, or the entry is missing."),
                        format!("Die Schätzung ergäbe 0 kWh, weil eine Angabe {} {unit} beträgt. Der Ventilator kann das ganze Jahr stillstehen, oder die Angabe fehlt.", semio_s_plugin_norm_compliance::german_number(value)),
                    ),
                    action: loc("Enter the specific fan power, the operating flow and the annual run hours of the fan.", "Spezifische Ventilatorleistung, Betriebsvolumenstrom und jährliche Laufzeit des Ventilators eintragen."),
                })
            },
            Some("din16798-3.capacity.") if unsized_zone.is_some() => match unsized_zone {
                Some(zone) => (check.computed.value, None, area_gap(zone)),
                None => return check,
            },
            Some("din16798-3.capacity.") if !positive(check.computed.value) => match doc.zones.iter().find(|zone| zone.vent_system_id == vent.id) {
                Some(zone) => (check.computed.value, None, Gap {
                    target: zone_subject(zone, format!("zones[id={}].outdoorAirSuppliedM3H", zone.id)),
                    reason: loc(
                        "The linked zones record neither outdoor air nor persons. The capacity has no demand to meet.",
                        "Die verknüpften Zonen erfassen weder Außenluft noch Personen. Der Kapazität steht kein Bedarf gegenüber.",
                    ),
                    action: loc("Enter the outdoor air supplied to the linked zones.", "Zugeführte Außenluft der verknüpften Zonen eintragen."),
                }),
                None => return check,
            },
            _ => return check,
        };
        match none {
            Some(reason) if natural && value == 0.0 => restated(&check).not_applicable(reason).build(),
            _ => unverified(check, vec![gap]),
        }
    }).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

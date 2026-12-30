//! 💡️ Lighting, hot water and cooling checks: the lighting power, the heating system efficiency, the hot water, the cooling temperature and the cooling demand of the document evaluation. See [`super`].

use super::*;

/// 🕰️ Reports the selected non-residential occupancy profile of each zone; a residential building leaves it unverified.
pub(super) fn check_zone_occupancy_profiles(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice, scope: Scope<'_>) {
    for zone in doc.zones.iter().enumerate().filter(|(index, _)| scope.admits("occupancy", *index)).map(|(_, zone)| zone) {
        let Some(profile) = zone.occupancy_profile else { continue };
        let schedule = occupancy_schedule(profile);
        let check = CheckResult::assess(
            format!("din18599.10.occupancy.{}", zone.id), "DIN V 18599-10:2018-09",
            ClauseId::new("DIN V 18599-10:2018-09", "10", schedule.table),
            SubjectRef::new(&zone.id, format!("zones[id={}].occupancyProfile", zone.id), copy(&zone.label_en, &zone.label_de)),
            copy("Selected occupancy profile", "Gewähltes Nutzungszeitprofil"),
        ).annex(annex);
        let check = if doc.building_category == BuildingCategory::NonResidential {
            check.status(CheckStatus::Info).explanation(copy(
                &format!("{}: {:02}:00–{:02}:00, {} days and {} hours per year. Informational profile; balance defaults are unchanged.", schedule.label_en, schedule.start_hour, schedule.end_hour, schedule.days_per_year, schedule.annual_hours()),
                &format!("{}: {:02}:00–{:02}:00, {} Tage und {} Stunden pro Jahr. Informatorisches Profil; Bilanzvorgaben bleiben unverändert.", schedule.label_de, schedule.start_hour, schedule.end_hour, schedule.days_per_year, schedule.annual_hours()),
            ))
        } else {
            check.status(CheckStatus::UnverifiedBasis).explanation(copy(
                &format!("{} is a non-residential profile. Remove it or record the building as non-residential.", schedule.label_en),
                &format!("{} ist ein Nichtwohngebäudeprofil. Profil entfernen oder das Gebäude als Nichtwohngebäude erfassen.", schedule.label_de),
            ))
        };
        report.push(check.build());
    }
}

/// 💡 Checks the installed lighting power against the profile limit.
pub(super) fn check_lighting(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice, scope: Scope<'_>) {
    {
        for zone in doc.zones.iter().enumerate().filter(|(index, _)| scope.admits("lighting", *index)).map(|(_, zone)| zone) {
            if let Some(e) = &zone.facade_daylight {
                let check = CheckResult::assess(format!("din18599.4.facade-daylight.{}",zone.id),"DIN V 18599-4:2018-09",ClauseId::new("DIN V 18599-4:2018-09","4","daylight area"),SubjectRef::new(&zone.id,format!("zones[id={}].facadeDaylight",zone.id),copy(&zone.label_en,&zone.label_de)),copy("Daylight-served area","Tageslichtversorgte Fläche")).annex(annex);
                let check = match documented_facade_daylight(e,zone.area_m2) {
                    Some(value)=>check.status(CheckStatus::Info).explanation(copy(&format!("{:.3} m²; source: {}.",value.daylight_area_m2,e.reference.trim()),&format!("{} m²; Quelle: {}.",format!("{:.3}",value.daylight_area_m2).replace('.',","),e.reference.trim()))),
                    None=>check.status(CheckStatus::UnverifiedBasis).explanation(copy("Document a valid rectangular area within the zone and its measurement source.","Eine gültige rechteckige Fläche innerhalb der Zone und ihren Messnachweis erfassen.")),
                };
                report.push(check.build());
            }
            if let Some(e) = &zone.lighting_room_index {
                let check = CheckResult::assess(format!("din18599.4.lighting-room-index.{}",zone.id),"DIN V 18599-4:2018-09",ClauseId::new("DIN V 18599-4:2018-09","4","room index"),SubjectRef::new(&zone.id,format!("zones[id={}].lightingRoomIndex",zone.id),copy(&zone.label_en,&zone.label_de)),copy("Geometric room index","Geometrischer Raumindex")).annex(annex);
                let check = match documented_lighting_room_index(e,zone.area_m2) {
                    Some(value)=>check.status(CheckStatus::Info).explanation(copy(&format!("{value:.3}; {}",if value < 0.6 {"permits the 0.6 reference"} else {"geometric value"}),&format!("{}; {}",format!("{value:.3}").replace('.',","),if value < 0.6 {"Bezugswert 0,6 möglich"} else {"geometrischer Wert"}))),
                    None=>check.status(CheckStatus::UnverifiedBasis).explanation(copy("Document valid room dimensions, plane heights and a source.","Gültige Raummaße, Ebenenhöhen und einen Nachweis erfassen.")),
                };
                report.push(check.build());
            }
            let row = usage_profile_row(zone.usage_profile);
            let lpd = zone.lighting_power_w_m2;
            let comparison = row.lighting_lpd_comparison_w_m2;
            let path = format!("zones[id={}].lightingPowerWM2", zone.id);
            let check = beside(CheckResult::assess(
                format!("din18599.4.lighting-power.{}", zone.id),
                "DIN V 18599-4",
                ClauseId::new("DIN V 18599", "4", "5"),
                SubjectRef::new(&zone.id, &path, copy("Zone lighting power", "Zonenbeleuchtungsleistung")),
                copy("Lighting installed power density in W/m²", "Spezifische Beleuchtungsleistung in W/m²"),
            ), dimensionless(lpd), dimensionless(comparison));
            let cited = match zone.usage_profile {
                UsageProfile::WFH => "ndp.din18599.comparison.lighting.wfh",
                UsageProfile::Office => "ndp.din18599.comparison.lighting.office",
                UsageProfile::School => "ndp.din18599.comparison.lighting.school",
            };
            let profile = profile_name(zone.usage_profile);
            report.push(check.annex(annex).ndp(cited).explanation(copy(
                &format!("Zone {} LPD = {lpd:.1} W/m²; this model's own comparison value for profile {} is {comparison:.1} W/m²; t_L = {:.0} h/a. The standard sets no limit, so this is information.", zone.label_en, profile.en, row.lighting_hours_a),
                &format!("Zone {} LPD = {} W/m²; eigener Vergleichswert dieses Modells für Profil {}: {} W/m²; t_L = {:.0} h/a. Die Norm nennt keinen Grenzwert, daher nur ein Hinweis.", zone.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{lpd:.1}")), profile.de, semio_s_plugin_norm_compliance::german_number(format_args!("{comparison:.1}")), row.lighting_hours_a),
            )).build());
        }
    }
}

/// ⚙ Reports the heating system efficiency beside this model's comparison value.
pub(super) fn check_heating_system_efficiency(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice, derived: &BalanceDerived) {
    {
        let eff = heating_system_efficiency(doc);
        let comparison = OWN_HEATING_SYSTEM_EFFICIENCY;
        let check = beside(CheckResult::assess(
            "din18599.5.heating-efficiency",
            "DIN V 18599-5",
            ClauseId::new("DIN V 18599", "5", "6"),
            SubjectRef::new("", "heating.generationEfficiency", copy("Generation efficiency", "Erzeugungswirkungsgrad")),
            copy("Heating overall system efficiency", "Gesamtwirkungsgrad Heizung"),
        ), dimensionless(eff), dimensionless(comparison));
        report.push(check.annex(annex).ndp("ndp.din18599.comparison.heating-efficiency").explanation(copy(
            &format!("η_sys = {eff:.3}; this model's own comparison value is {comparison:.2}; Q_f,heat = {:.0} kWh/a. The standard sets no minimum, so this is information.", derived.q_f_heat_kwh),
            &format!("η_sys = {}; eigener Vergleichswert dieses Modells: {}; Q_f,Wärme = {:.0} kWh/a. Die Norm nennt keinen Mindestwert, daher nur ein Hinweis.", semio_s_plugin_norm_compliance::german_number(format_args!("{eff:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{comparison:.2}")), derived.q_f_heat_kwh),
        )).build());
    }
}

/// 🚿 Reports the residential hot-water profile and the system energy beside this model's comparison value.
pub(super) fn check_hot_water(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice, derived: &BalanceDerived) {
    {
        let residential = doc.building_category == BuildingCategory::Residential;
        let residential_profile = residential_dhw_profile_kwh_a(doc);
        let q_w = derived.q_w_kwh;
        let useful = derived.q_w_useful_kwh;
        let design = CheckResult::assess(
            "din18599.10.residential-dhw", "DIN V 18599-10",
            ClauseId::new("DIN V 18599", "10", "Tabelle 4"),
            SubjectRef::new("", "dhw.dwellingCount", copy("Number of dwellings", "Anzahl der Wohneinheiten")),
            copy("Residential useful hot-water demand", "Trinkwarmwasser-Nutzenergie im Wohngebäude"),
        ).annex(annex);
        let design = match (residential, residential_profile) {
            (_, Some(value)) => design.status(CheckStatus::Info).explanation(copy(
                &format!("Useful annual hot-water energy is {value:.1} kWh/a for {:.1} m² and {} dwellings. Monthly demand is weighted by the number of days.", doc.net_floor_area_m2, doc.dhw.dwelling_count),
                &format!("Die jährliche Trinkwarmwasser-Nutzenergie beträgt {} kWh/a für {} m² und {} Wohneinheiten. Der Monatsbedarf wird nach Kalendertagen gewichtet.", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", doc.net_floor_area_m2)), doc.dhw.dwelling_count),
            )),
            (true, None) => design.status(CheckStatus::UnverifiedBasis).explanation(copy(
                "Enter a positive net floor area and dwelling count to apply the residential profile.",
                "Für das Wohngebäudeprofil sind eine positive Nettogrundfläche und die Anzahl der Wohneinheiten erforderlich.",
            )),
            (false, None) => design.not_applicable(copy(
                "Non-residential buildings use their own usage profiles.",
                "Nichtwohngebäude verwenden eigene Nutzungsprofile.",
            )),
        };
        report.push(design.build());
        let comparison = dhw_comparison_kwh_a(doc);
        let entered = [doc.dhw.storage_loss_kwh_a, doc.dhw.distribution_loss_kwh_a, doc.dhw.specific_demand_kwh_person_a];
        let [storage, distribution, _] = entered.map(|value| value.max(0.0));
        let check = beside(CheckResult::assess(
            "din18599.8.dhw",
            "DIN V 18599-8",
            ClauseId::new("DIN V 18599", "8", "6"),
            SubjectRef::new("", "dhw.specificDemandKwhPersonA", copy("DHW specific demand", "TWW-spezifischer Bedarf")),
            copy("Domestic hot-water system energy", "Energie der Trinkwarmwasseranlage"),
        ), energy(q_w), energy(comparison)).annex(annex).ndps(&[
            "ndp.din18599.comparison.dhw.storage",
            "ndp.din18599.comparison.dhw.storage-floor",
            "ndp.din18599.comparison.dhw.distribution",
            "ndp.din18599.comparison.dhw.distribution-floor",
        ]).explanation(copy(
            &format!("Q_W = {q_w:.0} kWh/a (useful {useful:.0} + storage {storage:.0} + distribution {distribution:.0}); this model's own comparison value is {comparison:.0} kWh/a. The standard sets no limit, so this is information."),
            &format!("Q_W = {q_w:.0} kWh/a (Nutzenergie {useful:.0} + Speicher {storage:.0} + Verteilung {distribution:.0}); eigener Vergleichswert dieses Modells: {comparison:.0} kWh/a. Die Norm nennt keinen Grenzwert, daher nur ein Hinweis."),
        ));
        report.push(if (residential && residential_profile.is_none()) || !entered.iter().all(|value| *value >= 0.0) { check.status(CheckStatus::UnverifiedBasis) } else { check }.build());
    }
}

/// 🌡 Compares the cooling setpoint of each zone with its usage boundary condition; a deviation leaves the balance of a cooled building unverified.
pub(super) fn check_cooling_temperature(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice, derived: &BalanceDerived, scope: Scope<'_>) {
    let q_c = derived.q_c_nd_kwh;
    for zone in doc.zones.iter().enumerate().filter(|(index, _)| scope.admits("cooling-need", *index)).map(|(_, zone)| zone) {
        let (setpoint, profile) = (zone.theta_i_cool_c, profile_cooling_setpoint_c(zone.usage_profile));
        let status = if doc.cooling.is_installed() && (setpoint - profile).abs() > 1e-9 { CheckStatus::UnverifiedBasis } else { CheckStatus::Info };
        report.push(CheckResult::assess(
            format!("din18599.2.cooling-need.{}", zone.id),
            "DIN V 18599-10:2018-09",
            ClauseId::new("DIN V 18599-10:2018-09", "10", "θ_i,c,soll"),
            SubjectRef::new(&zone.id, format!("zones[id={}].thetaICoolC", zone.id), copy("Indoor cooling setpoint", "Kühlsolltemperatur")),
            copy("Cooling setpoint for Q_C,nd in °C", "Kühlsollwert für Q_C,nd in °C"),
        ).annex(annex).informative(dimensionless(setpoint)).status(status).explanation(copy(
            &format!("The balance uses θ_i,c = {setpoint:.1} °C; the usage boundary condition is {profile:.0} °C. A higher setpoint lowers the cooling demand. Q_C,nd of the whole building = {q_c:.0} kWh/a."),
            &format!("Die Bilanz verwendet θ_i,c = {} °C; die Nutzungsrandbedingung ist {profile:.0} °C. Ein höherer Sollwert senkt den Kühlbedarf. Q_C,nd des gesamten Gebäudes = {q_c:.0} kWh/a.", semio_s_plugin_norm_compliance::german_number(format_args!("{setpoint:.1}"))),
        )).build());
    }
}

/// 🧊 Reports the cooling demand beside this model's comparison value, a share of the heating demand.
pub(super) fn check_cooling_demand(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice, derived: &BalanceDerived) {
    if doc.cooling.is_installed() {
        let q_c = derived.q_c_nd_kwh;
        let comparison = derived.q_h_nd_kwh * OWN_COOLING_TO_HEATING_RATIO;
        let check = beside(CheckResult::assess(
            "din18599.7.cooling",
            "DIN V 18599-7",
            ClauseId::new("DIN V 18599", "7", "6"),
            whole_building(),
            copy("Net cooling demand Q_C,nd", "Kühlbedarf Q_C,nd"),
        ), energy(q_c), energy(comparison)).annex(annex).ndp("ndp.din18599.comparison.cooling-to-heating");
        let check = if has_substituted_inputs(doc) {
            check.status(CheckStatus::UnverifiedBasis).explanation(substituted_estimate("Q_C,nd", q_c, comparison))
        } else if !open_zeros(doc).is_empty() {
            check.status(CheckStatus::UnverifiedBasis).explanation(zero_entry_estimate("Q_C,nd", q_c, comparison, &open_zeros(doc)))
        } else if missing_transparent_area_basis(doc) {
            check.status(CheckStatus::UnverifiedBasis).explanation(copy(
                &format!("Indicative Q_C,nd = {q_c:.0} kWh/a; this model's own comparison value 0.5 · Q_H,nd = {comparison:.0} kWh/a. The transparent-area ratio is not recorded."),
                &format!("Überschlägiger Q_C,nd = {q_c:.0} kWh/a; eigener Vergleichswert dieses Modells 0,5 · Q_H,nd = {comparison:.0} kWh/a. Das Verhältnis der transparenten Fläche ist nicht erfasst."),
            ))
        } else {
            check.explanation(copy(
                &format!("Q_C,nd = {q_c:.0} kWh/a; this model's own comparison value 0.5 · Q_H,nd = {comparison:.0} kWh/a. The standard sets no limit, so this is information."),
                &format!("Q_C,nd = {q_c:.0} kWh/a; eigener Vergleichswert dieses Modells 0,5 · Q_H,nd = {comparison:.0} kWh/a. Die Norm nennt keinen Grenzwert, daher nur ein Hinweis."),
            ))
        };
        report.push(quoting_stated(doc, check).build());
    } else {
        report.push(
            CheckResult::assess(
                "din18599.7.cooling",
                "DIN V 18599-7",
                ClauseId::new("DIN V 18599", "7", "6"),
                whole_building(),
                copy("Net cooling demand Q_C,nd", "Kühlbedarf Q_C,nd"),
            )
            .not_applicable(copy("No cooling system present.", "Keine Kühlanlage vorhanden."))
            .annex(annex)
            .build(),
        );
    }
}

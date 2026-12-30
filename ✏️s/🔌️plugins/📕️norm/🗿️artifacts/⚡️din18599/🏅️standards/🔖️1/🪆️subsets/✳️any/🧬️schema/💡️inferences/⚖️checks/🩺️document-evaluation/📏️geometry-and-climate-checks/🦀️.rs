//! 📏️ Geometry and climate checks: the heated volume, the climate table, the net floor area and the element zone linkage of the document evaluation. See [`super`].

use super::*;

/// 📏 Checks the heated gross volume against the sum of the zone net volumes.
pub(super) fn check_heated_volume(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice, derived: &BalanceDerived) {
    {
        let v_e = doc.heated_volume_m3;
        let v_net: f64 = doc.zones.iter().map(|z| z.volume_m3).sum();
        let v_net_min = DIN_V_18599_1_NET_TO_GROSS_VOLUME_RATIO * v_e;
        let mut b = CheckResult::assess(
            "din18599.1.heated-volume",
            "DIN V 18599-1",
            ClauseId::new("DIN V 18599", "1", "6.1.1"),
            SubjectRef::new("", "heatedVolumeM3", copy("Heated gross volume V_e", "Beheiztes Bruttovolumen V_e")),
            copy("Heated volume V_e vs zone net volumes", "Bruttovolumen V_e gegenüber Nettovolumina"),
        )
        .annex(annex)
        .explanation(copy(
            &format!("V_e = {v_e:.1} m³; ΣV_zone = {v_net:.1} m³; A/V_e = {:.3} m⁻¹. The plausibility estimate is V ≈ 0.80·V_e.", derived.a_over_v_e),
            &format!("V_e = {} m³; ΣV_zone = {} m³; A/V_e = {} m⁻¹. Als Plausibilitätsansatz gilt V ≈ 0,80·V_e.", semio_s_plugin_norm_compliance::german_number(format_args!("{v_e:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{v_net:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", derived.a_over_v_e))),
        ));
        if v_net > v_e + 1e-6 {
            b = b
                .utilization(Quantity::new(QuantityKind::Volume, v_net), Quantity::new(QuantityKind::Volume, v_e))
                .status(CheckStatus::Fail)
                .explanation(copy(
                    &format!("The entries contradict each other: ΣV_zone = {v_net:.1} m³ is larger than V_e = {v_e:.1} m³, which contains the zones."),
                    &format!("Die Eingaben widersprechen sich: ΣV_zone = {} m³ ist größer als V_e = {} m³, das die Zonen enthält.", semio_s_plugin_norm_compliance::german_number(format_args!("{v_net:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{v_e:.1}"))),
                ))
                .remedy(Remedy::at_least(
                    SubjectRef::new("", "heatedVolumeM3", copy("Heated gross volume V_e", "Beheiztes Bruttovolumen V_e")),
                    Quantity::new(QuantityKind::Volume, v_e),
                    Quantity::new(QuantityKind::Volume, v_net),
                    copy(
                        &format!("Raise V_e to at least {v_net:.1} m³ so gross volume covers Σ zone net volumes."),
                        &format!("V_e auf mindestens {} m³ anheben, damit das Bruttovolumen Σ Nettovolumina abdeckt.", semio_s_plugin_norm_compliance::german_number(format_args!("{v_net:.1}"))),
                    ),
                ));
        } else if v_net + 1e-6 < v_net_min {
            b = b
                .informative(Quantity::new(QuantityKind::Volume, v_net))
                .status(CheckStatus::UnverifiedBasis)
                .explanation(copy(
                    &format!("ΣV_zone = {v_net:.1} m³ is below this model's own plausibility value of 80 % of V_e = {v_e:.1} m³. Check for missing zones or an overstated gross volume; the balance covers the recorded zones only."),
                    &format!("ΣV_zone = {} m³ liegt unter dem eigenen Plausibilitätswert dieses Modells von 80 % von V_e = {} m³. Fehlende Zonen oder ein zu großes Bruttovolumen prüfen; die Bilanz erfasst nur die angegebenen Zonen.", semio_s_plugin_norm_compliance::german_number(format_args!("{v_net:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{v_e:.1}"))),
                ));
        } else {
            b = b.informative(Quantity::new(QuantityKind::Volume, v_net));
        }
        report.push(b.build());
    }
}

/// 🌦 Assesses both the active reference-climate basis and its independently derived child handle.
pub(super) fn check_climate_table(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    use crate::reference_climate::{classify, month_names, ReferenceClimateBasis};
    let basis = classify(&doc.climate);
    let assessment = CheckResult::assess(
        "din18599.10.climate-reference-basis",
        "DIN V 18599-10:2018-09",
        ClauseId::new("DIN V 18599-10:2018-09", "10", "7.1, Table E.6"),
        SubjectRef::new("", "climate", copy("Monthly climate data", "Monatliche Klimadaten")),
        copy("Potsdam reference climate basis", "Potsdamer Referenzklima"),
    ).annex(annex);
    let assessment = match &basis {
        ReferenceClimateBasis::Reference => assessment.status(CheckStatus::Info).explanation(copy(
            "All twelve outdoor temperatures and horizontal irradiance values match the model's Potsdam reference series.",
            "Alle zwölf Außenlufttemperaturen und horizontalen Strahlungswerte stimmen mit der Potsdamer Bezugsreihe des Modells überein.",
        )),
        ReferenceClimateBasis::Project { temperature_months, irradiance_months } => {
            let (temperature, irradiance) = (month_names(temperature_months), month_names(irradiance_months));
            assessment.status(CheckStatus::UnverifiedBasis).explanation(copy(
                &format!("The project climate differs from the Potsdam reference. Outdoor temperature: {}. Irradiance: {}. The energy comparison uses the entered project climate.", temperature.0, irradiance.0),
                &format!("Das Projektklima weicht von der Potsdamer Bezugsreihe ab. Außentemperatur: {}. Strahlung: {}. Der Energievergleich verwendet das erfasste Projektklima.", temperature.1, irradiance.1),
            ))
        }
        ReferenceClimateBasis::Invalid => assessment.status(CheckStatus::UnverifiedBasis).explanation(copy(
            "Record finite outdoor temperatures at or above absolute zero and finite nonnegative horizontal irradiance for every month.",
            "Für jeden Monat endliche Außenlufttemperaturen ab dem absoluten Nullpunkt und endliche nichtnegative horizontale Strahlungswerte erfassen.",
        )),
    };
    report.push(assessment.build());

    let child_id = doc.climate_table.child_id.as_str();
    let target = &doc.climate_table.target;
    let composition = CheckResult::assess(
        "din18599.1.climate-composition",
        "DIN V 18599-10",
        ClauseId::new("DIN V 18599", "10", "climate"),
        SubjectRef::new("", "climateTable.childId", copy("Climate table", "Klimatabelle")),
        copy("Climate table derived from the monthly climate", "Klimatabelle aus dem Monatsklima abgeleitet"),
    ).annex(annex);
    if basis == ReferenceClimateBasis::Invalid {
        report.push(composition.status(CheckStatus::UnverifiedBasis).explanation(copy(
            "Valid monthly climate data are needed to verify the composed climate table.",
            "Zur Prüfung der abgeleiteten Klimatabelle werden gültige Monatsklimadaten benötigt.",
        )).build());
        return;
    }
    let derived = semio_s_artifact_norm_din18599_model::din18599_climate_table_child(&doc.climate);
    let composition = composition.explanation(copy(
        &format!("Climate table '{child_id}' → {}@{}/{}.", target.dialect.artifact_kind, target.dialect.standard, target.dialect.subset),
        &format!("Klimatabelle '{child_id}' → {}@{}/{}.", target.dialect.artifact_kind, target.dialect.standard, target.dialect.subset),
    ));
    let composition = if doc.climate_table == derived {
        composition.evidence_only(CheckStatus::Info)
    } else {
        composition.evidence_only(CheckStatus::Fail).remedy(Remedy::one_of(
            SubjectRef::new("", "climateTable.childId", copy("Climate table id", "Klimatabellen-ID")),
            vec![derived.child_id],
            copy(
                "Restore the s.stdio.semio@v1/table handle derived from the monthly climate.",
                "Den aus dem Monatsklima abgeleiteten s.stdio.semio@v1/table-Handle wiederherstellen.",
            ),
        ))
    };
    report.push(composition.build());
}

/// 📐 Checks the net floor area against the sum of the zone areas.
pub(super) fn check_net_floor_area(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    {
        let a_n = doc.net_floor_area_m2;
        let a_zones: f64 = doc.zones.iter().map(|z| z.area_m2).sum();
        let mut b = CheckResult::assess(
            "din18599.1.net-floor-area",
            "DIN V 18599-1",
            ClauseId::new("DIN V 18599", "1", "A_N"),
            SubjectRef::new("", "netFloorAreaM2", copy("Net floor area A_N", "Nettogrundfläche A_N")),
            copy("Net floor area vs zone areas", "Nettogrundfläche gegenüber Zonenflächen"),
        )
        .informative(Quantity::new(QuantityKind::Area, a_zones))
        .annex(annex)
        .explanation(copy(
            &format!("Net floor area A_N = {a_n:.1} m²; sum of zone areas ΣA_zone = {a_zones:.1} m²."),
            &format!("Nettogrundfläche A_N = {} m²; Summe der Zonenflächen ΣA_zone = {} m².", semio_s_plugin_norm_compliance::german_number(format_args!("{a_n:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{a_zones:.1}"))),
        ));
        if a_zones > a_n + 1e-6 {
            b = b.utilization(Quantity::new(QuantityKind::Area, a_zones), Quantity::new(QuantityKind::Area, a_n)).status(CheckStatus::Fail).explanation(copy(
                &format!("The entries contradict each other: ΣA_zone = {a_zones:.1} m² is larger than A_N = {a_n:.1} m², which contains the zones."),
                &format!("Die Eingaben widersprechen sich: ΣA_zone = {} m² ist größer als A_N = {} m², das die Zonen enthält.", semio_s_plugin_norm_compliance::german_number(format_args!("{a_zones:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{a_n:.1}"))),
            )).remedy(Remedy::at_least(
                SubjectRef::new("", "netFloorAreaM2", copy("Net floor area A_N", "Nettogrundfläche A_N")),
                Quantity::new(QuantityKind::Area, a_n),
                Quantity::new(QuantityKind::Area, a_zones),
                copy(
                    &format!("Set A_N to {a_zones:.1} m² to match Σ zone areas."),
                    &format!("A_N auf {} m² setzen, damit Σ Zonenflächen übereinstimmt.", semio_s_plugin_norm_compliance::german_number(format_args!("{a_zones:.1}"))),
                ),
            ));
        }
        if a_zones + 0.05 < a_n {
            b = b.status(CheckStatus::UnverifiedBasis).explanation(copy(
                &format!("ΣA_zone = {a_zones:.1} m² covers less than A_N = {a_n:.1} m². Hot water uses A_N while gains and lighting use the zone areas; record the missing zones or correct A_N."),
                &format!("ΣA_zone = {} m² deckt A_N = {} m² nicht ab. Trinkwarmwasser nutzt A_N, Wärmegewinne und Beleuchtung nutzen die Zonenflächen; fehlende Zonen erfassen oder A_N berichtigen.", semio_s_plugin_norm_compliance::german_number(format_args!("{a_zones:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{a_n:.1}"))),
            ));
        }
        report.push(b.build());
    }
}

/// 🔗 Checks that every envelope element links to a declared zone.
pub(super) fn check_element_zone_linkage(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice, scope: Scope<'_>) {
    {
        let zone_ids: Vec<String> = doc.zones.iter().map(|z| z.id.clone()).collect();
        for el in doc.elements.iter().enumerate().filter(|(index, _)| scope.admits("linkage", *index)).map(|(_, el)| el) {
            let path = format!("elements[id={}].zoneId", el.id);
            let ok = zone_ids.iter().any(|z| z == &el.zone_id);
            let mut b = CheckResult::assess(
                format!("din18599.1.element-zone.{}", el.id),
                "DIN V 18599-1",
                ClauseId::new("DIN V 18599", "1", "zone"),
                SubjectRef::new(&el.id, &path, copy("Element zone", "Bauteilzone")),
                copy("Envelope element zone assignment", "Zonenzuordnung Hüllbauteil"),
            )
            .annex(annex)
            .explanation(copy(
                &if ok { format!("Element {} assigned to zone '{}'.", el.label_en, el.zone_id) } else { format!("Element {} names zone '{}', which does not exist. The balance leaves this element out.", el.label_en, el.zone_id) },
                &if ok { format!("Bauteil {} der Zone '{}' zugeordnet.", el.label_de, el.zone_id) } else { format!("Bauteil {} nennt die Zone '{}', die es nicht gibt. Die Bilanz lässt dieses Bauteil aus.", el.label_de, el.zone_id) },
            ));
            if ok {
                b = b.evidence_only(CheckStatus::Info);
            } else if zone_ids.is_empty() {
                b = b.evidence_only(CheckStatus::UnverifiedBasis);
            } else {
                b = b
                    .evidence_only(CheckStatus::Fail)
                    .remedy(Remedy::one_of(
                        SubjectRef::new(&el.id, &path, copy("Element zone", "Bauteilzone")),
                        zone_ids.clone(),
                        copy(
                            &format!("Assign {} to an existing zone id.", el.label_en),
                            &format!("{} einer vorhandenen Zonen-ID zuordnen.", el.label_de),
                        ),
                    ));
            }
            report.push(b.build());
        }
    }
}

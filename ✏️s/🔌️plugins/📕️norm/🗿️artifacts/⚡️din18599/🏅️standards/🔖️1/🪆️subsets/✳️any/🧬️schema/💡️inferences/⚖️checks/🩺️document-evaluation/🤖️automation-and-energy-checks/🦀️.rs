//! 🤖️ Automation and energy checks: the building automation, the photovoltaic credit, the primary energy and the tabular method of the document evaluation. See [`super`].

use super::*;

/// 🤖 Reports the building automation class and the model factor the balance uses; no class is required here.
pub(super) fn check_automation(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    let class = doc.automation_class;
    let factor = automation_factor(class);
    report.push(CheckResult::assess(
        "din18599.11.automation",
        "DIN V 18599-11",
        ClauseId::new("DIN V 18599", "11", "5"),
        SubjectRef::new("", "automationClass", copy("Automation class", "Automationsklasse")),
        copy("Building automation class", "Gebäudeautomation"),
    ).annex(annex).informative(dimensionless(factor)).explanation(copy(
        &format!("Class {class:?} enters the indicative balance with the model factor {factor:.2} on final energy. The factor is a simplification of this model. Assess any automation requirement separately."),
        &format!("Klasse {class:?} geht mit dem Modellfaktor {} auf die Endenergie in die überschlägige Bilanz ein. Der Faktor ist eine Vereinfachung dieses Modells. Anforderungen an die Gebäudeautomation sind gesondert zu prüfen.", semio_s_plugin_norm_compliance::german_number(format_args!("{factor:.2}"))),
    )).build());
}

/// ⚡ Checks the primary energy against the reference and the photovoltaic credit.
pub(super) fn check_primary_energy(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice, derived: &BalanceDerived) {
    {
        let q_p = derived.q_p_kwh;
        let limit = derived.q_p_limit_kwh.max(1.0);
        let governing = governing_qp_factor(doc);
        let factor = format!("{governing:.2}");
        let factor_de = factor.replace('.', ",");
        let statutory = GEG_SECTION10_QP_FACTOR_DEFAULT;
        let statutory_de = statutory.to_string().replace('.', ",");
        let existing = doc.construction_state == ConstructionState::ExistingBuilding;
        let (capped_en, capped_de) = if existing {
            (format!(" This is an existing building: the recorded factor {factor} governs, as the statutory {statutory} addresses new buildings."), format!(" Dies ist ein Bestandsgebäude: Es gilt der erfasste Faktor {factor_de}, da der gesetzliche Wert {statutory_de} Neubauten betrifft."))
        } else if doc.geg_qp_factor > governing {
            let entered = doc.geg_qp_factor.to_string();
            (format!(" The recorded factor {entered} would relax the statutory {factor} for new buildings, so {factor} governs."), format!(" Der erfasste Faktor {} würde den gesetzlichen Wert {factor_de} für Neubauten lockern, daher gilt {factor_de}.", entered.replace('.', ",")))
        } else {
            Default::default()
        };
        let mut b = CheckResult::assess(
            "din18599.geg.qp",
            "GModG §§15, 18, 20, 21",
            ClauseId::new("GModG", if doc.building_category == BuildingCategory::Residential { "§§15, 20" } else { "§§18, 21" }, "Q_P"),
            SubjectRef::new("", "heating.energyCarrier", copy("Heating energy carrier", "Energieträger Heizung")),
            copy("Primary energy screening", "Vorprüfung der Primärenergie"),
        )
        .utilization(energy(q_p), energy(limit))
        .annex(annex)
        .status(CheckStatus::UnverifiedBasis)
        .explanation(copy(
            &format!("Indicative Q_P = {q_p:.0} kWh/a; Q_P,Ref = {:.0}; limit = {factor}·Q_P,Ref = {limit:.0} kWh/a. The reference plant of this model leaves out the solar hot-water system and the extract fan of Annex 1, so the comparison does not decide.{capped_en}", derived.q_p_ref_kwh),
            &format!("Überschlägiger Q_P = {q_p:.0} kWh/a; Q_P,Ref = {:.0}; Grenzwert = {factor_de}·Q_P,Ref = {limit:.0} kWh/a. Die Referenzanlage dieses Modells lässt die Solaranlage für Warmwasser und den Abluftventilator nach Anlage 1 aus, daher entscheidet der Vergleich nicht.{capped_de}", derived.q_p_ref_kwh),
        ));
        if !existing && governing == statutory {
            b = b.ndp("ndp.din18599.gmodg.section15.primary-energy-factor");
        }
        let automation = automation_factor(doc.automation_class);
        if automation != 1.0 {
            let automation_de = semio_s_plugin_norm_compliance::german_number(format_args!("{automation:.2}"));
            b = b.explanation(copy(
                &format!("Indicative Q_P = {q_p:.0} kWh/a; Q_P,Ref = {:.0}; limit = {factor}·Q_P,Ref = {limit:.0} kWh/a. Q_P contains this model's own automation factor {automation:.2}, which has no source.{capped_en}", derived.q_p_ref_kwh),
                &format!("Überschlägiger Q_P = {q_p:.0} kWh/a; Q_P,Ref = {:.0}; Grenzwert = {factor_de}·Q_P,Ref = {limit:.0} kWh/a. Q_P enthält den eigenen Automationsfaktor {automation_de} dieses Modells, für den keine Quelle vorliegt.{capped_de}", derived.q_p_ref_kwh),
            ));
        }
        let unresolved_carrier = [
            ("heating.energyCarrier", doc.heating.energy_carrier.as_str()),
            ("dhw.energyCarrier", doc.dhw.energy_carrier.as_str()),
            ("cooling.plant.energyCarrier", doc.cooling.energy_carrier()),
        ].into_iter().find(|(path, carrier)| {
            (*path != "cooling.plant.energyCarrier" || doc.cooling.is_installed()) && !has_direct_primary_energy_factor(carrier)
        });
        let factor_basis = CheckResult::assess(
            "din18599.geg.primary-energy-factor-basis", "GModG §22",
            ClauseId::new("GModG", "§22", "Anlage 4"),
            SubjectRef::new("", unresolved_carrier.map_or("heating.energyCarrier", |(path, _)| path), copy("Energy carrier", "Energieträger")),
            copy("Primary-energy factor basis", "Grundlage des Primärenergiefaktors"),
        ).annex(annex);
        let factor_basis = if let Some((_, carrier)) = unresolved_carrier {
            let (assumed, name) = (format!("{:.1}", primary_energy_factor(carrier)), carrier_name(carrier));
            factor_basis.status(CheckStatus::UnverifiedBasis).explanation(copy(
                &format!("Verify the supply or plant-specific primary-energy factor. The current balance is indicative and assumes {assumed} for {}.", name.en),
                &format!("Der Primärenergiefaktor der Versorgung oder Anlage ist nachzuweisen. Die aktuelle Bilanz ist überschlägig und nimmt für {} {} an.", name.de, assumed.replace('.', ",")),
            ))
        } else {
            factor_basis.status(CheckStatus::Info).explanation(copy(
                "The calculation uses the Annex 4 default factors for the entered energy carriers.",
                "Die Berechnung verwendet die Standardfaktoren aus Anlage 4 für die erfassten Energieträger.",
            ))
        };
        report.push(factor_basis.build());
        if doc.building_category == BuildingCategory::NonResidential {
            b = b.explanation(copy(
                &format!("Indicative Q_P = {q_p:.0} kWh/a and reference limit {limit:.0} kWh/a. Annex 2 envelope values are used where known. The reference plant and solar-control glazing require verification.{capped_en}"),
                &format!("Überschlägiger Q_P = {q_p:.0} kWh/a und Referenzgrenzwert {limit:.0} kWh/a. Bekannte Hüllwerte nach Anlage 2 werden verwendet. Referenzanlagentechnik und Sonnenschutzverglasung sind nachzuweisen.{capped_de}"),
            ));
        }
        let missing_solar = missing_transparent_area_basis(doc);
        if missing_solar {
            b = b.explanation(copy(
                &format!("Indicative Q_P = {q_p:.0} kWh/a; reference limit = {limit:.0} kWh/a. The transparent-area ratio is not recorded.{capped_en}"),
                &format!("Überschlägiger Q_P = {q_p:.0} kWh/a; Referenzgrenzwert = {limit:.0} kWh/a. Das Verhältnis der transparenten Fläche ist nicht erfasst.{capped_de}"),
            ));
        }
        let substituted = has_substituted_inputs(doc);
        if substituted {
            b = b.explanation(substituted_estimate("Q_P", q_p, limit));
        }
        let zeros = open_zeros(doc);
        let undecided_zero = !zeros.is_empty();
        if undecided_zero && !substituted {
            b = b.explanation(zero_entry_estimate("Q_P", q_p, limit, &zeros));
        }
        let plain = !missing_solar && !substituted && !undecided_zero && automation == 1.0 && doc.building_category == BuildingCategory::Residential;
        if plain && existing && q_p <= limit && q_p > statutory * derived.q_p_ref_kwh {
            b = b.explanation(copy(
                &format!("Q_P = {q_p:.0} kWh/a; Q_P,Ref = {:.0}; limit = {factor}·Q_P,Ref = {limit:.0} kWh/a.{capped_en} Q_P exceeds the value for new buildings. Verify that the recorded factor applies to the planned work.", derived.q_p_ref_kwh),
                &format!("Q_P = {q_p:.0} kWh/a; Q_P,Ref = {:.0}; Grenzwert = {factor_de}·Q_P,Ref = {limit:.0} kWh/a.{capped_de} Q_P überschreitet den Wert für Neubauten. Es ist nachzuweisen, dass der erfasste Faktor für die geplante Maßnahme gilt.", derived.q_p_ref_kwh),
            ));
        } else if plain && q_p <= limit {
            if let Some(strict) = without_unproven_bridge_relief(doc).map(|strict| derive_balance(&strict).q_p_kwh).filter(|strict| *strict > limit) {
                b = b.explanation(unproven_bridge_relief(doc, "Q_P", &format!("{q_p:.0}"), &format!("{strict:.0}"), &format!("{limit:.0} kWh/a")));
            }
        }
        if !missing_solar && !substituted && !undecided_zero && q_p > limit {
            let current = primary_energy_factor(&doc.heating.energy_carrier);
            let lower: Vec<String> = ["biomass", "district_heating", "natural_gas"].into_iter().filter(|carrier| primary_energy_factor(carrier) < current).map(Into::into).collect();
            if !lower.is_empty() {
                b = b.remedy(Remedy::one_of(
                    SubjectRef::new("", "heating.energyCarrier", copy("Heating energy carrier", "Energieträger Heizung")),
                    lower,
                    copy(
                        &format!("Review the heating carrier {} (f_p={:.2}) and consider verified alternatives.", carrier_name(&doc.heating.energy_carrier).en, primary_energy_factor(&doc.heating.energy_carrier)),
                        &format!("Energieträger Heizung {} (f_p={}) prüfen und verifizierte Alternativen erwägen.", carrier_name(&doc.heating.energy_carrier).de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", primary_energy_factor(&doc.heating.energy_carrier)))),
                    ),
                ));
            }
        }
        report.push(quoting_stated(doc, b).build());
    }
    let generated = derived.renewable_electricity_months.iter().map(|month| month.generation_kwh).sum::<f64>();
    let credit = derived.q_pv_kwh;
    let explicit_pv = doc.renewables.pv_monthly.is_some();
    let field = if explicit_pv { "renewables.pvMonthly" } else { "renewables.pvAreaM2" };
    let subject = SubjectRef::new("", field, copy("Renewable electricity credit", "Anrechnung erneuerbaren Stroms"));
    let b = CheckResult::assess(
        "din18599.geg.renewable-electricity", "GModG §23", ClauseId::new("GModG", "§23", "Strom"),
        subject, copy("Indicative monthly renewable electricity allocation", "Überschlägige monatliche Zuordnung erneuerbaren Stroms"),
    ).annex(annex).informative(energy(credit));
    let thermal = doc.renewables.solar_thermal_kwh_a;
    let basis = derived.pv_generation_basis;
    let b = if basis == PvGenerationBasis::Unverified {
        b.status(CheckStatus::UnverifiedBasis).explanation(copy(
            "Supply valid generation inputs for all twelve months before applying a photovoltaic credit.",
            "Für eine PV-Anrechnung gültige Erzeugungsdaten für alle zwölf Monate erfassen.",
        ))
    } else if basis != PvGenerationBasis::NoPv || thermal != 0.0 {
        let (source_en, source_de) = if basis == PvGenerationBasis::ModulePlane {
            ("Module-plane PV evidence", "PV-Nachweis in Modulebene")
        } else {
            ("Horizontal PV estimate", "PV-Schätzung auf horizontaler Basis")
        };
        b.status(CheckStatus::UnverifiedBasis).explanation(copy(
            &format!("{source_en} gives {generated:.0} kWh/a. Monthly demand limits the indicative electricity allocation to {credit:.0} kWh/a. A §23 assessment requires qualified equipment, Potsdam reference irradiation and the Annex B peak-power basis. Recorded solar thermal heat {thermal:.0} kWh/a requires allocation to thermal services."),
            &format!("{source_de} ergibt {generated:.0} kWh/a. Der monatliche Bedarf begrenzt die überschlägige Stromzuordnung auf {credit:.0} kWh/a. Für §23 sind qualifizierte Anlagen, Potsdamer Referenzstrahlung und die Nennleistungsgrundlage nach Anhang B erforderlich. Erfasste Solarwärme von {thermal:.0} kWh/a ist den thermischen Diensten zuzuordnen."),
        ))
    } else {
        b.not_applicable(copy("The building has no recorded renewable generation.", "Für das Gebäude ist keine erneuerbare Erzeugung erfasst."))
    };
    report.push(b.build());
}

/// 📊 Selects the reported scope of the residential tabular method.
pub(super) fn check_tabular_method(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    let subject = SubjectRef::new("", "method", copy("Calculation method", "Berechnungsverfahren"));
    let result = CheckResult::assess(
        "din18599.12.tabular", "DIN V 18599-12",
        ClauseId::new("DIN V 18599", "12", "Anwendungsbereich"),
        subject.clone(), copy("Residential tabular method", "Tabellenverfahren für Wohngebäude"),
    ).annex(annex);
    let result = match (doc.method, doc.building_category) {
        (CalculationMethod::DetailedMonthly, _) => result.not_applicable(copy(
            "The detailed monthly method is selected.",
            "Das detaillierte Monatsbilanzverfahren ist gewählt.",
        )),
        (CalculationMethod::Tabular, BuildingCategory::NonResidential) => result
            .status(CheckStatus::UnverifiedBasis)
            .explanation(copy(
                "Part 12 applies to residential buildings. Select the detailed monthly method for this building.",
                "Teil 12 gilt für Wohngebäude. Für dieses Gebäude ist das detaillierte Monatsbilanzverfahren zu wählen.",
            )).remedy(Remedy::one_of(
                subject, vec!["DetailedMonthly".into()],
                copy("Select the detailed monthly method.", "Detailliertes Monatsbilanzverfahren wählen."),
            )),
        (CalculationMethod::Tabular, BuildingCategory::Residential) => result
            .status(CheckStatus::UnverifiedBasis)
            .explanation(copy(
                "The residential tabular method requires the applicable building and system tables from the selected edition.",
                "Das Tabellenverfahren für Wohngebäude erfordert die auf Gebäude und Anlagentechnik anwendbaren Tabellen der gewählten Ausgabe.",
            )),
    };
    report.push(result.build());
}

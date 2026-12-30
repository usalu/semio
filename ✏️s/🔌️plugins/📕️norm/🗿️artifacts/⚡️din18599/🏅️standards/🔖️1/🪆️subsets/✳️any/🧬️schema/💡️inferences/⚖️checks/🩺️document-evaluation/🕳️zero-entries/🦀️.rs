//! 🕳️ Entries of 0 that remove a loss or a demand: a forgotten number is stored as 0, so the balance would become better than the building. Where a 0 can be true, the document can state it with a reason.

use super::*;

/// 🧱 The exterior components whose U-value is 0; no component is free of loss.
pub(super) fn lossless_elements(doc: &Din18599Snapshot) -> impl Iterator<Item = &EnvelopeElement> {
    doc.elements.iter().filter(|e| e.adjacency != Adjacency::Heated && e.area_m2 > 0.0 && e.u_value_w_m2k == 0.0)
}

fn entry(entity: &str, path: String, label: LocalizedCopy, action: LocalizedCopy) -> Remedy {
    Remedy::advisory(SubjectRef::new(entity, path, label), action)
}

fn hot_water_losses(doc: &Din18599Snapshot) -> Vec<SubjectRef> {
    [
        (doc.dhw.storage_loss_kwh_a, "dhw.storageLossKwhA", copy("Hot-water storage loss", "Speicherverlust Trinkwarmwasser")),
        (doc.dhw.distribution_loss_kwh_a, "dhw.distributionLossKwhA", copy("Hot-water distribution loss", "Verteilverlust Trinkwarmwasser")),
    ]
    .into_iter()
    .filter(|(value, ..)| *value == 0.0)
    .map(|(_, path, label)| SubjectRef::new("", path, label))
    .collect()
}

/// 🚫️ The entries where 0 is never a true value, with the entry to correct.
fn impossible_zeros(doc: &Din18599Snapshot) -> Vec<Remedy> {
    let mut found: Vec<Remedy> = lossless_elements(doc)
        .map(|e| entry(&e.id, element_u_path(e), copy(&format!("U-value of {}", e.label_en), &format!("U-Wert von {}", e.label_de)), copy("No component is free of loss. Enter its U-value.", "Kein Bauteil ist verlustfrei. Den U-Wert eingeben.")))
        .collect();
    if doc.cooling.is_installed() {
        for e in doc.elements.iter().filter(|e| e.kind.transmits_solar_radiation() && e.area_m2 > 0.0) {
            for (field, _) in [("gValue", e.g_value), ("fc", e.fc), ("transparentAreaRatio", e.transparent_area_ratio.unwrap_or(1.0))].into_iter().filter(|(_, value)| *value == 0.0) {
                found.push(entry(&e.id, format!("elements[id={}].{field}", e.id), copy(&format!("{field} of {}", e.label_en), &format!("{field} von {}", e.label_de)), copy("With 0 no sun enters and the cooling demand is too low. Enter the value of the glazing.", "Mit 0 fällt keine Sonne ein und der Kühlbedarf ist zu klein. Den Wert der Verglasung eingeben.")));
            }
        }
    }
    if doc.ventilation.fan_power_w == 0.0 && doc.ventilation.airflow_m3_h > 0.0 && doc.ventilation.heat_recovery_eta > 0.0 {
        found.push(entry("", "ventilation.fanPowerW".into(), copy("Fan power", "Ventilatorleistung"), copy("Heat recovery needs fans. Enter their electrical power.", "Wärmerückgewinnung braucht Ventilatoren. Deren elektrische Leistung eingeben.")));
    }
    if doc.building_category == BuildingCategory::Residential {
        return found;
    }
    if doc.lighting.control_factor == 0.0 {
        found.push(entry("", "lighting.controlFactor".into(), copy("Lighting control factor", "Regelfaktor der Beleuchtung"), copy("With 0 the lighting never runs. Enter the factor; 1 means no control.", "Mit 0 läuft die Beleuchtung nie. Den Faktor eingeben; 1 bedeutet ohne Regelung.")));
    }
    found
}

/// 0️⃣ The entries where 0 can also be a true value; without hot water each zone without people counts by itself.
fn possible_zeros(doc: &Din18599Snapshot) -> Vec<SubjectRef> {
    if doc.building_category == BuildingCategory::Residential {
        return hot_water_losses(doc);
    }
    let of_zones = |field: &'static str, en: &'static str, de: &'static str, zero: fn(&ThermalZone) -> bool| {
        doc.zones.iter().filter(move |zone| zero(zone)).map(move |zone| SubjectRef::new(&zone.id, format!("zones[id={}].{field}", zone.id), copy(&format!("{en} {}", zone.label_en), &format!("{de} {}", zone.label_de))))
    };
    let mut found = if doc.dhw.specific_demand_kwh_person_a == 0.0 {
        vec![SubjectRef::new("", "dhw.specificDemandKwhPersonA", copy("Hot-water demand", "Trinkwarmwasserbedarf"))]
    } else if doc.zones.iter().all(|zone| zone.occupants == 0) {
        of_zones("occupants", "Persons in", "Personen in", |zone| zone.occupants == 0).collect()
    } else {
        hot_water_losses(doc)
    };
    found.extend(of_zones("lightingPowerWM2", "Lighting power of", "Beleuchtungsleistung von", |zone| zone.lighting_power_w_m2 == 0.0));
    found
}

/// ⚖️ The possible zeros, split by whether the document states them with a reason.
fn split_possible(doc: &Din18599Snapshot) -> (Vec<SubjectRef>, Vec<SubjectRef>) {
    possible_zeros(doc).into_iter().partition(|entry| matches!(zero_basis(doc.stated(), doc.zero_paths(), &entry.path, || doc.zero_entries()), ZeroBasis::Stated(_)))
}

/// 📋 Every entry of 0 that makes the balance better and that nobody stated as meant.
pub(super) fn open_zeros(doc: &Din18599Snapshot) -> Vec<SubjectRef> {
    impossible_zeros(doc).into_iter().map(|remedy| remedy.target).chain(split_possible(doc).1).collect()
}

fn resting(doc: &Din18599Snapshot, check: CheckBuilder, entries: Vec<SubjectRef>) -> CheckBuilder {
    rests_on_zeros(check, entries, doc.stated(), doc.zero_paths(), || doc.zero_entries())
}

/// ✍️ Quotes the reason of every stated 0 the balance uses; a verdict never changes.
pub(super) fn quoting_stated(doc: &Din18599Snapshot, check: CheckBuilder) -> CheckBuilder {
    resting(doc, check, split_possible(doc).0)
}

fn named(found: &[SubjectRef]) -> LocalizedCopy {
    let (en, de): (Vec<_>, Vec<_>) = found.iter().map(|entry| (entry.label.en.clone(), entry.label.de.clone())).unzip();
    copy(&en.join(", "), &de.join(", "))
}

pub(super) fn zero_entry_estimate(symbol: &str, value_kwh: f64, comparison_kwh: f64, zeros: &[SubjectRef]) -> LocalizedCopy {
    let names = named(zeros);
    copy(
        &format!("Indicative {symbol} = {value_kwh:.0} kWh/a; comparison = {comparison_kwh:.0} kWh/a. An entry of 0 makes the balance too favourable: {}.", names.en),
        &format!("Überschlägiger {symbol} = {value_kwh:.0} kWh/a; Vergleichswert = {comparison_kwh:.0} kWh/a. Ein Eintrag von 0 macht die Bilanz zu günstig: {}.", names.de),
    )
}

/// 🕳️ Names every entry of 0 that removes a loss or a demand, and quotes the reasons of the stated ones.
pub(super) fn check_zero_entries(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    let (impossible, possible) = (impossible_zeros(doc), possible_zeros(doc));
    if impossible.is_empty() && possible.is_empty() {
        return;
    }
    let status = if impossible.is_empty() { CheckStatus::Info } else { CheckStatus::UnverifiedBasis };
    let check = CheckResult::assess(
        "din18599.2.zero-entries", "DIN V 18599-2:2018-09",
        ClauseId::new("DIN V 18599-2:2018-09", "2", "5"),
        whole_building(), copy("Entries of 0", "Einträge von 0"),
    ).annex(annex).status(status).explanation(copy("0 removes a loss or a demand from the balance.", "0 nimmt der Bilanz einen Verlust oder Bedarf."));
    let check = resting(doc, impossible.into_iter().fold(check, CheckBuilder::remedy), possible);
    let open = open_zeros(doc);
    let check = if open.is_empty() {
        check
    } else {
        let names = named(&open);
        check.explanation(copy(
            &format!("0 removes a loss or a demand from the balance: {}. A forgotten entry looks the same, so check these entries.", names.en),
            &format!("0 nimmt der Bilanz einen Verlust oder Bedarf: {}. Ein vergessener Eintrag sieht genauso aus, daher diese Einträge prüfen.", names.de),
        ))
    };
    report.push(check.build());
}

/// 🏷️ The name of an entry a stated zero can point to, with its zone where the path has one.
pub(super) fn stated_entry_name(path: &str) -> semio_s_plugin_norm_compliance::LocalizedCopy {
    let zone = path.split_once("zones[id=").and_then(|(_, rest)| rest.split_once(']')).map(|(id, _)| id);
    let (en, de) = match path.rsplit('.').next().unwrap_or(path) {
        "storageLossKwhA" => ("hot-water storage loss", "Speicherverlust Warmwasser"),
        "distributionLossKwhA" => ("hot-water distribution loss", "Verteilverlust Warmwasser"),
        "specificDemandKwhPersonA" => ("hot-water demand per person", "Warmwasserbedarf je Person"),
        "occupants" => ("number of occupants", "Personenzahl"),
        "lightingPowerWM2" => ("lighting power", "Beleuchtungsleistung"),
        _ => ("this entry", "diesem Eintrag"),
    };
    let zone_of = |word: &str| zone.map_or_else(String::new, |id| format!(" ({word} {id})"));
    semio_s_plugin_norm_compliance::LocalizedCopy::new(format!("{en}{}", zone_of("zone")), format!("{de}{}", zone_of("Zone")))
}

/// 🚫️ One failed row for each statement the document contradicts.
pub(super) fn check_stated_zeros(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    let statements = doc.stated();
    if statements.is_empty() {
        return;
    }
    for (index, fault) in statement_faults(statements, doc.zero_paths(), &doc.zero_entries()) {
        let path = &statements[index].path;
        let name = stated_entry_name(path);
        let subject = SubjectRef::new("statedZeros", path.clone(), copy(&format!("Stated 0 at {}", name.en), &format!("Bestätigte 0 bei {}", name.de)));
        report.push(CheckResult::assess(
            format!("din18599.1.statedZero.{}", index + 1), "DIN V 18599 integrity",
            ClauseId::new("DIN V 18599", "1", "statedZeros"),
            subject.clone(), copy("Stated 0", "Bestätigte 0"),
        ).annex(annex).status(CheckStatus::Fail).explanation(fault_copy(fault, &name)).remedy(Remedy::advisory(
            subject,
            copy("Withdraw the statement, or correct the entry.", "Bestätigung zurücknehmen oder den Eintrag berichtigen."),
        )).build());
    }
}

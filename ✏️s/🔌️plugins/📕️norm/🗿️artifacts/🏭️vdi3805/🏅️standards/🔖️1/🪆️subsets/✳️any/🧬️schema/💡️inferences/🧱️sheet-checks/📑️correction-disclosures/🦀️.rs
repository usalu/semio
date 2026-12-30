//! 📑️ Disclosures of dated VDI 3805 corrections whose code or designation meaning is published while its field encoding, code list or application is not: each one needs the current edition, a valid correction month and a native record whose marker names its family.
//!
//! 🔗️ <https://www.vdi3805.eu/vdi-richtlinienarbeit/korrekturen-zur-vdi-3805/>

use super::*;
use super::part18_fitting::{classify, Designation};

struct Disclosure {
    check: &'static str,
    section: &'static str,
    title: LocalizedCopy,
    status: CheckStatus,
    explanation: LocalizedCopy,
}

fn air_direction(code: &str) -> Option<Disclosure> {
    let explanation = match code.parse::<u8>().ok()? {
        1 => copy("Correction 05-0005, direction code 1: air flows from the outlet to the room.", "Berichtigung 05-0005, Richtungskennzahl 1: Die Luft strömt vom Luftdurchlass in den Raum."),
        2 => copy("Correction 05-0005, direction code 2: air flows from the room to the outlet.", "Berichtigung 05-0005, Richtungskennzahl 2: Die Luft strömt vom Raum in den Luftdurchlass."),
        3 => copy("Correction 05-0005, direction code 3: the curve applies to both directions, from the outlet to the room and from the room to the outlet.", "Berichtigung 05-0005, Richtungskennzahl 3: Die Kennlinie gilt für beide Richtungen, vom Luftdurchlass in den Raum und vom Raum in den Luftdurchlass."),
        _ => return None,
    };
    Some(Disclosure { check: "vdi3805.5.airDirection", section: "5.2.3", title: copy("Air direction of the pressure-drop curve", "Luftrichtung der Druckverlustkennlinie"), status: CheckStatus::Info, explanation })
}

fn fitting_diameter(document: &Vdi3805Snapshot, sheet: u16, family: &str, designation: Option<&str>) -> Option<Disclosure> {
    let date = &document.correction_as_of;
    let (status, explanation) = match classify(sheet, selects_current_edition(document, 18), date.year, date.month, family, designation) {
        Designation::Scope => return None,
        Designation::Nominal => (CheckStatus::Info, copy("Correction 18-0017, field 6: DN states the nominal diameter; field 7 is kept as supplied.", "Berichtigung 18-0017, Feld 6: DN bezeichnet den Nenndurchmesser; Feld 7 bleibt wie geliefert erhalten.")),
        Designation::Outside => (CheckStatus::Info, copy("Correction 18-0017, field 6: DA states the reference outside pipe diameter; field 7 is kept as supplied.", "Berichtigung 18-0017, Feld 6: DA bezeichnet den Referenz-Rohraußendurchmesser; Feld 7 bleibt wie geliefert erhalten.")),
        Designation::Unverified => (CheckStatus::UnverifiedBasis, copy("Correction 18-0017 describes DN and DA for field 6. The supplied designation is missing or different; whether other values are permitted has not been verified.", "Berichtigung 18-0017 beschreibt DN und DA für Feld 6. Die gelieferte Kennung fehlt oder weicht ab; ob andere Werte zulässig sind, wurde nicht geprüft.")),
    };
    Some(Disclosure { check: "vdi3805.18.fittingDiameter", section: "5.2.3", title: copy("Diameter designation of the fitting", "Durchmesserkennung der Verschraubung"), status, explanation })
}

fn storage_connection() -> Disclosure {
    Disclosure {
        check: "vdi3805.22.storageConnectionBasis",
        section: "4.2.5",
        title: copy("Connections to an external storage", "Anschlüsse an einen externen Speicher"),
        status: CheckStatus::UnverifiedBasis,
        explanation: copy(
            "Correction 22-0012 adds VSP (storage flow) and RSP (storage return) for connections to an external storage. The connection-field encoding and complete permitted designation set have not been verified.",
            "Berichtigung 22-0012 ergänzt VSP (Speichervorlauf) und RSP (Speicherrücklauf) für Anschlüsse an einen externen Speicher. Feldkodierung und vollständige zulässige Kennungsliste wurden nicht geprüft.",
        ),
    }
}

fn performance_temperature() -> Disclosure {
    Disclosure {
        check: "vdi3805.22.temperatureBasis",
        section: "5.2.3",
        title: copy("Reference temperature of the performance data", "Bezugstemperatur der Leistungsdaten"),
        status: CheckStatus::UnverifiedBasis,
        explanation: copy(
            "Correction 22-0004 reads field 4 as the flow temperature for fluid systems and as the inlet air temperature of the indoor unit for air systems. Which of the two applies to this record has not been verified.",
            "Berichtigung 22-0004 versteht Feld 4 bei Flüssigkeitssystemen als Vorlauftemperatur und bei Luftsystemen als Lufteintrittstemperatur der Inneneinheit. Welche Bedeutung für diesen Datensatz gilt, wurde nicht geprüft.",
        ),
    }
}

fn actuator_connection() -> Disclosure {
    Disclosure {
        check: "vdi3805.24.connectionDesignationBasis",
        section: "p. 34",
        title: copy("Actuator connection designations", "Anschlussbezeichnungen des Stellantriebs"),
        status: CheckStatus::UnverifiedBasis,
        explanation: copy(
            "Correction 24-0005 renames AD to ADP (adaptation between valve and actuator) and MA to MSA (measuring connection). The connection-field encoding and complete permitted designation set have not been verified.",
            "Berichtigung 24-0005 benennt AD in ADP (Adaption zwischen Ventil und Antrieb) und MA in MSA (Messanschluss) um. Feldkodierung und vollständige zulässige Kennungsliste wurden nicht geprüft.",
        ),
    }
}

/// 📑️ The disclosures of the native records of one product, in record order.
pub(super) fn check_records(document: &Vdi3805Snapshot, product: &CatalogueProduct) -> Vec<CheckResult> {
    let sheet = product.sheet.0;
    product.records.iter().enumerate().filter(|(_, record)| record.fields.first() == Some(&record.family.0)).filter_map(|(index, record)| {
        let field = |position: usize| record.fields.get(position - 1).map(|value| value.trim()).filter(|value| !value.is_empty());
        let family = record.family.0.as_str();
        let Disclosure { check, section, title, status, explanation } = match (sheet, family) {
            (5, "710.06") if current_correction(document, 5, 202103) => air_direction(field(3)?)?,
            (18, "710.12") => fitting_diameter(document, sheet, family, field(6))?,
            (22, "970.01") if current_correction(document, 22, 202601) => storage_connection(),
            (22, "710.09") if current_correction(document, 22, 202201) && field(4).is_some() => performance_temperature(),
            (24, "970.01") if current_correction(document, 24, 202010) => actuator_connection(),
            _ => return None,
        };
        Some(CheckResult::assess(format!("{check}.{}.{index}", product.id), part_label(sheet), clause(&sheet.to_string(), section), subject_product(product), title).annex(ANNEX).status(status).explanation(explanation).build())
    }).collect()
}

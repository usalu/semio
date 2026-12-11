//! 🧱️ VDI 3805 sheet checks: attribute and record synchronisation, the part 1 structure check and the per-sheet product checks for valves, radiators, pumps and heat generators.

use super::*;
use semio_s_artifact_norm_vdi3805_checks::{part27_identity_scope, published_record_fields};

#[path = "🌡️air-to-air-heat-pump/🦀️.rs"]
mod air_to_air_heat_pump;

//#region 🔖️ComplianceReport
fn published_record_field_remedy(product: &CatalogueProduct, index: usize) -> Remedy {
    let mut remedy = Remedy::exactly(
        SubjectRef::new(&product.id, format!("catalog.products[id={}].records[{index}]", product.id), copy("Product record", "Produktdatensatz")),
        Quantity::new(QuantityKind::Dimensionless, 0.0),
        Quantity::new(QuantityKind::Dimensionless, 1.0),
        copy("Review the indicated positions against the applicable correction and re-import the supplier record.", "Die angegebenen Felder anhand der gültigen Berichtigung prüfen und den Herstellerdatensatz erneut importieren."),
    );
    remedy.applicable = false;
    remedy
}

fn check_published_fields(
    document: &Vdi3805Snapshot,
    product: &CatalogueProduct,
    section: &str,
) -> Vec<CheckResult> {
    let date = document.correction_as_of.key();
    let sheet = product.sheet.0;
    product.records.iter().enumerate().filter_map(|(index, record)| {
        let family = record.family.0.as_str();
        let fields = published_record_fields(sheet, family, &record.fields, date)?;
        let label = match (sheet, family) {
            (18, "710.21") => copy("Performance-data insulation and covering references (fields 22 and 23)", "Dämmungs- und Überdeckungsverweise der Leistungsdaten (Felder 22 und 23)"),
            (18, "400") => copy("Operating mode: hydraulic or electric", "Betriebsart: hydraulisch oder elektrisch"),
            (18, "710.07") => copy("Register-element corrected fields 14–18", "Berichtigte Registerelement-Felder 14–18"),
            (18, "700") => copy("Calculation, cooling and system-extension flags (fields 16–19)", "Berechnungs-, Kühl- und Systemerweiterungskennzeichen (Felder 16–19)"),
            (18, "710.09") => copy("Wall-mat index and corrected capabilities", "Wandmattenindex und berichtigte Eigenschaften"),
            (20, "300") => copy("Storage installation position", "Aufstellung des Speichers"),
            (20, "400") => copy("Storage construction type", "Bauart des Speichers"),
            _ => copy(format!("Published correction fields in record {family}"), format!("Veröffentlichte Berichtigungsfelder in Datensatz {family}")),
        };
        let check = CheckResult::assess(
            format!("{}.{}.{index}", fields.check_id, product.id),
            part_label(sheet),
            clause(&sheet.to_string(), match (sheet, family) {
                (23, "110") => "5.2.1",
                (24, "710.12") => "p. 18",
                (24, "710.02") => "p. 20",
                (24, "710.03") => "p. 23",
                (24, "710.04") => "p. 30",
                (32, "710.04" | "710.05" | "710.41" | "710.51" | "710.52") => "5.2.3",
                (32, "710.08") => "p. 29",
                (32, "710.23") => "p. 19",
                _ => section,
            }),
            subject_product(product),
            label,
        ).annex(ANNEX);
        Some(if fields.invalid.is_empty() {
            check.status(CheckStatus::Pass).explanation(copy(
                format!("Fields {:?} satisfy the checked requirements in {}.", fields.positions, fields.correction),
                format!("Die Felder {:?} erfüllen die geprüften Anforderungen in {}.", fields.positions, fields.correction),
            )).build()
        } else {
            check.status(CheckStatus::Fail).explanation(copy(
                format!("Fields {:?} are missing or invalid for {}.", fields.invalid, fields.correction),
                format!("Die Felder {:?} fehlen oder sind für {} ungültig.", fields.invalid, fields.correction),
            )).remedy(published_record_field_remedy(product, index)).build()
        })
    }).collect()
}

fn check_retired_pipe_records(document: &Vdi3805Snapshot, product: &CatalogueProduct) -> Vec<CheckResult> {
    if document.correction_as_of.key() < 202604 {
        return Vec::new();
    }
    product.records.iter().enumerate()
        .filter(|(_, record)| record.family.0 == "710.22")
        .map(|(index, _)| CheckResult::assess(
            format!("vdi3805.29.retired.71022.{}.{index}", product.id),
            part_label(29),
            clause("29", "5.2.3"),
            subject_product(product),
            copy("Retired fitting-layer record", "Aufgegebener Datensatz für Formstückschichten"),
        ).annex(ANNEX).status(CheckStatus::Fail).explanation(copy(
            "Correction 29-0007 withdraws record 710.22 from April 2026.",
            "Berichtigung 29-0007 zieht Satzart 710.22 ab April 2026 zurück.",
        )).remedy(published_record_field_remedy(product, index)).build())
        .collect()
}

fn check_attributes_records_sync(product: &CatalogueProduct) -> Vec<CheckResult> {
    let article = product.id.as_str();
    let derived = attributes_from_records(product.sheet, &product.records);
    let configured = &product.configuration.attributes;
    let ok = match (configured, &derived) {
        (SheetAttributes::ValveHeating(a), SheetAttributes::ValveHeating(b)) => {
            a.dn == b.dn
                && (a.kvs_m3_s - b.kvs_m3_s).abs() < 1e-12
                && a.pressure_class == b.pressure_class
                && a.connection_type == b.connection_type
                && (a.authority_min - b.authority_min).abs() < 1e-12
                && (a.authority_max - b.authority_max).abs() < 1e-12
        }
        (SheetAttributes::Radiator(a), SheetAttributes::Radiator(b)) => {
            (a.standard_output_w - b.standard_output_w).abs() < 1e-9
                && (a.heat_exponent_n - b.heat_exponent_n).abs() < 1e-9
                && (a.length_m - b.length_m).abs() < 1e-9
                && (a.height_m - b.height_m).abs() < 1e-9
                && (a.depth_m - b.depth_m).abs() < 1e-9
                && a.connection_type == b.connection_type
        }
        (SheetAttributes::PumpHeating(a), SheetAttributes::PumpHeating(b)) => {
            a.dn_suction == b.dn_suction
                && a.dn_discharge == b.dn_discharge
                && (a.nominal_flow_m3_s - b.nominal_flow_m3_s).abs() < 1e-12
                && (a.nominal_head_m - b.nominal_head_m).abs() < 1e-9
                && (a.motor_power_w - b.motor_power_w).abs() < 1e-6
                && (a.hydraulic_efficiency - b.hydraulic_efficiency).abs() < 1e-12
                && a.qh_curve_ref == b.qh_curve_ref
        }
        (SheetAttributes::HeatGenerator(a), SheetAttributes::HeatGenerator(b)) => {
            (a.nominal_heat_output_w - b.nominal_heat_output_w).abs() < 1e-9
                && a.fuel_type == b.fuel_type
                && (a.flow_temp_max_c - b.flow_temp_max_c).abs() < 1e-9
                && (a.return_temp_min_c - b.return_temp_min_c).abs() < 1e-9
        }
        (SheetAttributes::Generic(a), SheetAttributes::Generic(b)) => {
            a.entries.iter().all(|e| b.entries.iter().any(|f| f.key.eq_ignore_ascii_case(&e.key) && f.value == e.value))
        }
        _ => false,
    };
    let typed_sheet = matches!(product.sheet.0, 2 | 3 | 4 | 6);
    let configured_typed = matches!(
        configured,
        SheetAttributes::ValveHeating(_) | SheetAttributes::Radiator(_) | SheetAttributes::PumpHeating(_) | SheetAttributes::HeatGenerator(_)
    );
    let derived_typed = matches!(
        derived,
        SheetAttributes::ValveHeating(_) | SheetAttributes::Radiator(_) | SheetAttributes::PumpHeating(_) | SheetAttributes::HeatGenerator(_)
    );
    let mut out = Vec::new();
    if typed_sheet || configured_typed || derived_typed || matches!(configured, SheetAttributes::Generic(_)) {
        let mut b = CheckResult::assess(
            format!("vdi3805.{}.sync.{}", product.sheet.0, article),
            part_label(product.sheet.0),
            clause(&product.sheet.0.to_string(), "4.0"),
            subject_product(product),
            copy("Attributes ↔ records sync", "Attribute ↔ Datensätze Synchronität"),
        )
        .annex(ANNEX);
        if ok && !(typed_sheet && !configured_typed && derived_typed) {
            b = b
                .status(CheckStatus::Pass)
                .explanation(copy(
                    "Typed attributes match native 210 records.",
                    "Typisierte Attribute stimmen mit nativen 210-Sätzen überein.",
                ));
        } else {
            b = b
                .status(CheckStatus::Fail)
                .explanation(copy(
                    "configuration.attributes diverge from native records — align the typed attribute leaf; sync regenerates the 210 record.",
                    "configuration.attributes weichen von nativen Sätzen ab — typisiertes Attributblatt angleichen; Sync erzeugt den 210-Satz neu.",
                ))
                .remedy(sync_divergence_remedy(article, configured, &derived));
        }
        out.push(b.build());
    }
    out
}

pub(super) fn check_part1(document: &Vdi3805Snapshot) -> Vec<CheckResult> {
    let mut out = Vec::new();
    let issues = validate_structure(document);
    let errors: Vec<_> = issues.iter().filter(|d| d.severity == Severity::Error).collect();
    let subject = subject_dataset();
    if errors.is_empty() {
        out.push(
            CheckResult::assess("vdi3805.1.structure", part_label(1), clause("1", "4.1"), subject.clone(), copy("Part 1 record structure", "Teil 1 Datensatzstruktur"))
                .status(CheckStatus::Pass)
                .annex(ANNEX)
                .explanation(copy("Header, mandatory records, field arities and referential integrity are valid.", "Kopf, Pflichtsätze, Feldanzahlen und Referenzintegrität sind gültig."))
                .build(),
        );
    } else {
        for err in errors.iter() {
            let path = err.field.clone();
            let required_count = if path.contains("recordCount") {
                document.catalog.products.iter().map(|p| p.records.len() as f64).sum::<f64>()
            } else {
                1.0
            };
            let current = if path.contains("recordCount") {
                document.catalog.file.record_count as f64
            } else {
                0.0
            };
            let target = SubjectRef::new("", path.clone(), copy(format!("Structural field `{path}`"), format!("Strukturfeld `{path}`")));
            let slug = path.replace('.', "-").replace('/', "-").replace('[', "-").replace(']', "");
            let mut builder = CheckResult::assess(
                format!("vdi3805.1.structure.{slug}"),
                part_label(1),
                clause("1", "4.1"),
                subject.clone(),
                copy("Part 1 structural rule", "Teil-1-Strukturregel"),
            )
            .status(CheckStatus::Fail)
            .annex(ANNEX)
            .explanation(copy(format!("Part 1 structural error at {}: {}", err.field, err.message), format!("Teil-1-Strukturfehler bei {}: {}", err.field, err.message)));
            if path.contains("recordCount") {
                builder = builder.remedy(Remedy::exactly(
                    target,
                    Quantity::new(QuantityKind::Dimensionless, current),
                    Quantity::new(QuantityKind::Dimensionless, required_count),
                    copy(
                        format!("Set catalog.file.recordCount from {current} to {required_count}."),
                        format!("catalog.file.recordCount von {current} auf {required_count} setzen."),
                    ),
                ));
            } else if path.contains("geometryRef") {
                let article = document.catalog.products.first().map(|p| p.id.as_str()).unwrap_or("");
                let geom_target = SubjectRef::new(article, product_path(article, "configuration.geometryRef"), copy("Geometry reference", "Geometriereferenz"));
                builder = builder.remedy(Remedy::one_of(
                    geom_target,
                    document.geometry.keys().cloned().collect(),
                    copy(
                        "Point geometryRef at an existing geometry id or add the missing geometry block.",
                        "geometryRef auf eine vorhandene Geometrie-ID setzen oder den fehlenden Geometrieblock ergänzen.",
                    ),
                ));
            } else if path.contains("functionRefs") {
                let article = document.catalog.products.first().map(|p| p.id.as_str()).unwrap_or("");
                builder = builder.remedy(Remedy::one_of(
                    SubjectRef::new(article, product_path(article, "configuration.functionRefs"), copy("Curve references", "Kennlinienreferenzen")),
                    document.curves.keys().cloned().collect(),
                    copy("Replace dangling curve refs with existing curve ids.", "Hängende Kennlinienreferenzen durch vorhandene IDs ersetzen."),
                ));
            } else if path.contains("accessoryId") {
                builder = builder.remedy(Remedy::one_of(
                    target,
                    document.catalog.products.iter().map(|p| p.id.clone()).collect(),
                    copy(
                        "Point accessories[].accessoryId at an existing catalogue product id.",
                        "accessories[].accessoryId auf eine vorhandene Katalog-Produkt-ID setzen.",
                    ),
                ));
            } else if path.contains("componentId") {
                builder = builder.remedy(Remedy::one_of(
                    target,
                    document.catalog.products.iter().map(|p| p.id.clone()).collect(),
                    copy(
                        "Point components[].componentId at an existing catalogue product id.",
                        "components[].componentId auf eine vorhandene Katalog-Produkt-ID setzen.",
                    ),
                ));
            } else {
                builder = builder.remedy(Remedy::exactly(
                    target,
                    Quantity::new(QuantityKind::Dimensionless, 0.0),
                    Quantity::new(QuantityKind::Dimensionless, 1.0),
                    copy(format!("Fix Part 1 field `{}`: {}.", err.field, err.message), format!("Teil-1-Feld `{}` korrigieren: {}.", err.field, err.message)),
                ));
            }
            out.push(builder.build());
        }
    }
    out
}

#[path = "🚰️valve-radiator-and-pump-checks/🦀️.rs"]
mod valve_radiator_and_pump_checks;
use valve_radiator_and_pump_checks::*;

#[path = "🔥️heat-generator-and-operative-sheet-checks/🦀️.rs"]
mod heat_generator_and_operative_sheet_checks;
use heat_generator_and_operative_sheet_checks::*;

/// 🧩 Checks the component links of a system package.
/// See [VDI 3805 Blatt 100:2018-06, §1](https://www.vdi.de/fileadmin/pages/vdi_de/redakteure/richtlinien/inhaltsverzeichnisse/2810323.pdf).
fn check_system_component_references(product: &CatalogueProduct) -> CheckResult {
    let article = &product.id;
    let valid = !product.components.is_empty()
        && product.components.iter().all(|link| {
            let id = link.component_id.trim();
            !id.is_empty() && id != article.as_str()
        });
    let check = CheckResult::assess(
        format!("vdi3805.100.componentReferences.{article}"),
        part_label(100),
        clause("100", "1"),
        subject_product(product),
        copy("System component references", "Systemkomponentenreferenzen"),
    )
    .annex(ANNEX);
    if valid {
        return check.status(CheckStatus::Pass).explanation(copy(
            "The system declares references to its component products.",
            "Das System deklariert Referenzen auf seine Einzelprodukte.",
        )).build();
    }
    check.status(CheckStatus::Fail).explanation(copy(
        "The system needs component product references. Empty references and links to the system itself do not identify components.",
        "Das System benötigt Referenzen auf Einzelprodukte. Leere Referenzen und Selbstverweise identifizieren keine Komponenten.",
    )).remedy(Remedy::advisory(
        SubjectRef::new(article, product_path(article, "components"), copy("Component references", "Komponentenreferenzen")),
        copy("Add references to the separate component products.", "Referenzen auf die einzelnen Komponentenprodukte hinzufügen."),
    )).build()
}

fn unverified_sheet_records(product: &CatalogueProduct, section: &str) -> CheckResult {
    let sheet = product.sheet.0;
    CheckResult::assess(
        format!("vdi3805.{sheet}.recordSchema.{}", product.id),
        part_label(sheet),
        clause(&sheet.to_string(), section),
        subject_product(product),
        copy("Product-sheet record requirements", "Datensatzanforderungen des Produktblatts"),
    )
    .annex(ANNEX)
    .status(CheckStatus::UnverifiedBasis)
    .explanation(copy(
        "The product-sheet record definitions still need conformance verification.",
        "Die Datensatzdefinitionen des Produktblatts müssen noch auf Konformität geprüft werden.",
    ))
    .build()
}

pub(super) fn check_sheet_product(document: &Vdi3805Snapshot, product: &CatalogueProduct) -> Vec<CheckResult> {
    let mut out = check_attributes_records_sync(product);
    match product.sheet.0 {
        2 => {
            let attrs = valve_attrs_from_product(product);
            out.extend(check_valve(document, product, &attrs));
            out.extend(check_published_fields(document, product, "p. 22"));
            if document.correction_as_of.key() >= 202210 && product.records.iter().any(|record| record.family.0 == "700") {
                out.push(CheckResult::assess(
                    format!("vdi3805.2.correctionBasis.{}", product.id), part_label(2), clause("2", "p. 22"), subject_product(product),
                    copy("Correction 02-0001 effective date", "Gültigkeitsdatum der Berichtigung 02-0001"),
                ).annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "The correction history states 1 November 2022; its individual header states 24 October 2022. Month-level assessment applies it from November; its October applicability needs confirmation.",
                    "Der Berichtigungsverlauf nennt den 1. November 2022, die Einzelüberschrift den 24. Oktober 2022. Die monatsgenaue Prüfung wendet sie ab November an; die Gültigkeit im Oktober ist zu klären.",
                )).build());
            }
            out.push(unverified_sheet_records(product, "5"));
        }
        6 => {
            let attrs = radiator_attrs_from_product(product);
            out.extend(check_radiator(product, &attrs));
            out.push(unverified_sheet_records(product, "5"));
        }
        4 => {
            let attrs = pump_attrs_from_product(product);
            out.extend(check_pump(document, product, &attrs));
            out.extend(check_published_fields(document, product, "p. 23"));
            if document.correction_as_of.key() >= 202108 && product.records.iter().any(|record| matches!(record.family.0.as_str(), "710.01" | "710.04" | "710.11" | "710.41")) {
                out.push(CheckResult::assess(
                    format!("vdi3805.4.correctionBasis.{}", product.id), part_label(4), clause("4", "5.2.3"), subject_product(product),
                    copy("Pump correction edition and dates", "Ausgabe und Daten der Pumpenberichtigungen"),
                ).annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "The correction bundle names Part 4:2021-04, while VDI identifies the final edition as 2021-02. Its 2022 correction headers and revision history also disagree on their start dates; checks use the history dates.",
                    "Das Berichtigungsdokument nennt Blatt 4:2021-04, während der VDI die endgültige Ausgabe mit 2021-02 angibt. Auch die Einzelüberschriften und der Änderungsverlauf nennen unterschiedliche Beginntermine für die Berichtigungen von 2022; die Prüfungen verwenden den Änderungsverlauf.",
                )).build());
            }
            out.push(unverified_sheet_records(product, "5"));
        }
        3 => {
            let attrs = heat_attrs_from_product(product);
            out.extend(check_heat_generator(product, &attrs));
            out.push(unverified_sheet_records(product, "5"));
        }
        18 | 20 | 21 => {
            out.extend(check_published_fields(document, product, "5"));
            if product.sheet.0 == 20 && product.records.iter().any(|record| record.family.0 == "100") {
                out.push(CheckResult::assess(format!("vdi3805.20.identityEncodingBasis.{}", product.id), part_label(20), clause("20", "4.2.1"), subject_product(product), copy("Storage identity interchange encoding", "Austauschkodierung der Speicheridentität"))
                    .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("The current record 100 projection uses field 2 for manufacturer identity, while the published Part 20 correction describes that field as storage type. Manufacturer and article identity encoding has not been verified.", "Die aktuelle Satzart-100-Abbildung nutzt Feld 2 für die Herstelleridentität; die veröffentlichte Berichtigung zu Blatt 20 bezeichnet es als Speicherart. Die Kodierung der Hersteller- und Artikelidentität wurde nicht geprüft.")).build());
            }
            if product.sheet.0 == 18 && document.correction_as_of.key() >= 201309 {
                for (index, record) in product.records.iter().enumerate().filter(|(_, record)| record.family.0 == "710.02") {
                    if record.fields.get(5).is_some_and(|value| !value.trim().is_empty()) {
                        out.push(CheckResult::assess(format!("vdi3805.18.retainedFactor.{}.{index}", product.id), part_label(18), clause("18", "5.2.3"), subject_product(product), copy("Retained pipe-spacing factor", "Beibehaltener Verlegeabstandsfaktor"))
                            .annex(ANNEX).status(CheckStatus::Info).explanation(copy("Correction 18-0001 retains field 6 in the record layout but says not to use this correction factor.", "Berichtigung 18-0001 behält Feld 6 im Satzaufbau bei, gibt aber an, diesen Korrekturfaktor nicht mehr zu verwenden.")).build());
                    }
                }
                for (index, record) in product.records.iter().enumerate().filter(|(_, record)| record.family.0 == "710.07") {
                    if record.fields.get(13).is_some_and(|value| !value.trim().is_empty()) {
                        out.push(CheckResult::assess(format!("vdi3805.18.retainedRegisterFactor.{}.{index}", product.id), part_label(18), clause("18", "5.2.3"), subject_product(product), copy("Retained register correction factor", "Beibehaltener Registerkorrekturfaktor"))
                            .annex(ANNEX).status(CheckStatus::Info).explanation(copy("Correction 18-0004 retains field 14 in the record layout but says not to use this correction factor.", "Berichtigung 18-0004 behält Feld 14 im Satzaufbau bei, gibt aber an, diesen Korrekturfaktor nicht mehr zu verwenden.")).build());
                    }
                    if [16, 17].iter().any(|position| record.fields.get(*position).is_some_and(|value| !value.trim().is_empty())) {
                        out.push(CheckResult::assess(format!("vdi3805.18.registerReferenceBasis.{}.{index}", product.id), part_label(18), clause("18", "5.2.3"), subject_product(product), copy("Register reference basis", "Grundlage der Registerverweise"))
                            .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("The pipe and image reference applicability and targets have not been verified.", "Anwendbarkeit und Ziele der Rohr- und Bildverweise wurden nicht geprüft.")).build());
                    }
                }
                for (index, _) in product.records.iter().enumerate().filter(|(_, record)| record.family.0 == "710.51") {
                    out.push(CheckResult::assess(format!("vdi3805.18.insulationReferenceBasis.{}.{index}", product.id), part_label(18), clause("18", "5.2.3"), subject_product(product), copy("Insulation reference applicability", "Anwendbarkeit der Dämmstoffverweise"))
                        .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("The project-dependent applicability and targets of record 710.51 references have not been verified.", "Die projektabhängige Anwendbarkeit und die Ziele der Verweise in Satz 710.51 wurden nicht geprüft.")).build());
                }
                if document.correction_as_of.key() >= 201602 {
                    for (index, _) in product.records.iter().enumerate().filter(|(_, record)| record.family.0 == "710.21") {
                        let before_fix = document.correction_as_of.key() < 201610;
                        let message = if before_fix {
                            copy("Correction 18-0010 used field numbers later identified as incorrect; reference positions for this period are unverified.", "Berichtigung 18-0010 verwendete später als falsch bezeichnete Feldnummern; die Verweispositionen für diesen Zeitraum sind ungeprüft.")
                        } else {
                            copy("The referenced insulation and covering records and their applicability have not been verified.", "Die referenzierten Dämmungs- und Überdeckungsdatensätze und ihre Anwendbarkeit wurden nicht geprüft.")
                        };
                        out.push(CheckResult::assess(format!("vdi3805.18.performanceReferenceBasis.{}.{index}", product.id), part_label(18), clause("18", "5.2.3"), subject_product(product), copy("Performance reference basis", "Grundlage der Leistungsdatenverweise"))
                            .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(message).build());
                    }
                }
                if document.correction_as_of.key() >= 201904 {
                    for (index, _) in product.records.iter().enumerate().filter(|(_, record)| record.family.0 == "400" && record.fields.get(1).and_then(|value| value.trim().parse::<u8>().ok()) == Some(2)) {
                        out.push(CheckResult::assess(format!("vdi3805.18.electricPerformanceBasis.{}.{index}", product.id), part_label(18), clause("18", "5.2.1"), subject_product(product), copy("Electric floor-heating performance data", "Leistungsdaten elektrischer Fußbodenheizungen"))
                            .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("Where required for calculation, performance data for freely laid electric floor heating have not been verified.", "Soweit für die Berechnung erforderlich, wurden Leistungsdaten frei verlegter elektrischer Fußbodenheizungen nicht geprüft.")).build());
                    }
                }
                for (index, _) in product.records.iter().enumerate().filter(|(_, record)| semio_s_artifact_norm_vdi3805_checks::part18_tga_scope(product.sheet.0, &record.family.0, document.correction_as_of.key())) {
                    out.push(CheckResult::assess(format!("vdi3805.18.tgaExtensionBasis.{}.{index}", product.id), part_label(18), clause("18", "5.2.4"), subject_product(product), copy("TGA number extension", "Erweiterung der TGA-Nummer"))
                        .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("Correction 18-0009 does not require a TGA number. When one is used, it calls for extensions after position 53 for records 710.01, 710.07 and 710.09; their encoding and values have not been verified.", "Berichtigung 18-0009 verlangt keine TGA-Nummer. Wird eine verwendet, sind nach Stelle 53 Erweiterungen für die Satzarten 710.01, 710.07 und 710.09 vorgesehen; deren Kodierung und Werte wurden nicht geprüft.")).build());
                }
            }
            if product.sheet.0 == 20 && document.correction_as_of.key() >= 201901 {
                for (index, _) in product.records.iter().enumerate().filter(|(_, record)| semio_s_artifact_norm_vdi3805_checks::part20_connection_scope(product.sheet.0, &record.family.0, document.correction_as_of.key())) {
                    out.push(CheckResult::assess(format!("vdi3805.20.connectionDesignationBasis.{}.{index}", product.id), part_label(20), clause("20", "4.2.5"), subject_product(product), copy("Storage connection designations", "Anschlussbezeichnungen des Speichers"))
                        .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("Correction 20-0013 adds ATWW (hot-water outlet), AFWS (freshwater station), ALS (charging system), and EHST (electric heater). The connection-field encoding and complete permitted designation set have not been verified.", "Berichtigung 20-0013 ergänzt ATWW (Warmwasseraustritt), AFWS (Frischwasserstation), ALS (Ladesystem) und EHST (Elektroheizstab). Feldkodierung und vollständige zulässige Kennungsliste wurden nicht geprüft.")).build());
                }
                for (index, record) in product.records.iter().enumerate().filter(|(_, record)| record.family.0 == "710.04") {
                    let present = |position: usize| record.fields.get(position - 1).is_some_and(|value| !value.trim().is_empty());
                    if present(5) && !present(4) {
                        out.push(CheckResult::assess(format!("vdi3805.20.orientationBasis.{}.{index}", product.id), part_label(20), clause("20", "5.2.3"), subject_product(product), copy("Supplementary heater length applicability", "Anwendbarkeit der Zusatzheizungslänge"))
                            .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("Record 710.04 field 5 applies only for vertical orientation; field 4 is missing.", "Feld 5 des Satzes 710.04 gilt nur bei senkrechter Ausrichtung; Feld 4 fehlt.")).build());
                    }
                }
            }
            out.push(unverified_sheet_records(product, "5"));
        }
        22 => {
            out.extend(air_to_air_heat_pump::check_records(document, product));
            out.push(unverified_sheet_records(product, "5"));
        }
        23 => {
            out.extend(check_published_fields(document, product, "5.3.3"));
            out.push(unverified_sheet_records(product, "5"));
        }
        26 | 27 => {
            out.extend(check_published_fields(document, product, "5.2.3"));
            if product.records.iter().any(|record| part27_identity_scope(product.sheet.0, &record.family.0, document.correction_as_of.key())) {
                out.push(CheckResult::assess(
                    format!("vdi3805.27.identityEncodingBasis.{}", product.id), part_label(27), clause("27", "p. 6"), subject_product(product),
                    copy("Ceiling system identity interchange encoding", "Austauschkodierung der Deckenstrahlungsidentität"),
                ).annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "Correction 27-0001 describes record 100 field 2 as an equipment-type index; the native importer currently projects that field as manufacturer identity. The complete manufacturer and article hierarchy remains unverified.",
                    "Berichtigung 27-0001 bezeichnet Feld 2 der Satzart 100 als Geräteartindex; der native Import bildet es derzeit als Herstelleridentität ab. Die vollständige Hersteller- und Artikelhierarchie bleibt ungeprüft.",
                )).build());
            }
            if product.sheet.0 == 27 && document.correction_as_of.key() >= 202507 && product.records.iter().any(|record| record.family.0 == "710.31" && record.fields.get(8).is_some_and(|value| !value.trim().is_empty())) {
                out.push(CheckResult::assess(
                    format!("vdi3805.27.retiredWidthBasis.{}", product.id), part_label(27), clause("27", "5.2.3"), subject_product(product),
                    copy("Retired collector width", "Entfallene Sammlerbreite"),
                ).annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "Correction 27-0006 marks the renumbered width field 9 as not for use. A populated value is preserved; whether downstream software uses it has not been assessed.",
                    "Berichtigung 27-0006 kennzeichnet das umnummerierte Breitenfeld 9 als nicht zu verwenden. Ein vorhandener Wert bleibt erhalten; seine Verwendung durch andere Software wurde nicht geprüft.",
                )).build());
            }
            if product.sheet.0 == 27 && document.correction_as_of.key() >= 202507 && product.records.iter().any(|record| record.family.0 == "710.03") {
                out.push(CheckResult::assess(
                    format!("vdi3805.27.connectionBasis.{}", product.id), part_label(27), clause("27", "5.2.3"), subject_product(product),
                    copy("Connection variant code and pipe-count relationship", "Anschlussvariantenkennzahl und Rohrzahlbeziehung"),
                ).annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "Correction 27-0005 mentions code 5 in its comment but lists code 99 in its replacement table. Code 5 is not assessed; confirm its meaning with the supplier. The recommended relationship to the pipe count in record 700 is not assessed.",
                    "Berichtigung 27-0005 nennt Kennzahl 5 im Kommentar, aber Kennzahl 99 in der Ersatztabelle. Kennzahl 5 wird nicht bewertet; ihre Bedeutung ist mit dem Hersteller zu klären. Die empfohlene Beziehung zur Rohrzahl in Satzart 700 wird nicht geprüft.",
                )).build());
            }
            out.push(unverified_sheet_records(product, "5"));
        }
        29 => {
            out.extend(check_retired_pipe_records(document, product));
            out.extend(check_published_fields(document, product, "5.2.3"));
            out.push(unverified_sheet_records(product, "5"));
        }
        32 => {
            out.extend(check_published_fields(document, product, "p. 21"));
            out.push(unverified_sheet_records(product, "5"));
        }
        5 => {
            out.extend(check_published_fields(document, product, "5.2.3"));
            out.push(unverified_sheet_records(product, "5"));
        }
        24 => {
            out.extend(check_published_fields(document, product, "5"));
            out.push(unverified_sheet_records(product, "5"));
        }
        7 | 9 | 10 | 16 | 19 | 28 | 33..=38 | 40..=43 => out.push(unverified_sheet_records(product, "5")),
        17 => out.push(unverified_sheet_records(product, "4.2")),
        8 | 60 | 65 | 66 => out.push(unverified_sheet_records(product, "4")),
        53 | 61..=64 => out.push(unverified_sheet_records(product, "1")),
        100 => {
            out.push(check_system_component_references(product));
            out.push(unverified_sheet_records(product, "5"));
        }
        _ => out.extend(check_operative_sheet(document, product)),
    }
    out
}
//#endregion 🔖️ComplianceReport

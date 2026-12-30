//! ⚖️ VDI 3805 compliance checks: the clause-by-clause verification behind the compliance report.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_vdi3805_model::ManufacturerCatalog;

#[path = "📑️corrected-fields/🦀️.rs"]
mod corrected_fields;
pub use corrected_fields::{CorrectedFields, apply_part4_material_description, part18_tga_scope, part20_connection_scope, part27_identity_scope, published_record_fields};

#[path = "🔌️part29-function-contracts/🦀️.rs"]
mod part29_function_contracts;
pub use part29_function_contracts::{PART29_FUNCTIONS, Part29Function, Part29Parameter, part29_function_scope};

#[path = "🏷️names/🦀️.rs"]
pub mod names;

//#region 🔖️ComplianceHelpers
use semio_s_plugin_norm_compliance::{ndp_number, record_ndp_reads, AnnexChoice, ClauseId, LocalizedCopy, SubjectRef};
#[cfg(test)] use semio_s_plugin_norm_compliance::NormError;
/// 📐️ Pure VDI 3805 compliance helpers — native-text parsing with typed record families,
/// Part 1 structural validation, and sheet attribute catalogues.
use semio_s_artifact_norm_vdi3805_model::*;
use std::collections::BTreeSet;

const FAMILY: &str = "VDI 3805";
pub const ANNEX: AnnexChoice = AnnexChoice::De;

pub fn clause(part: &str, section: &str) -> ClauseId {
    ClauseId::new(FAMILY, part, section)
}

pub fn subject_product(product: &CatalogueProduct) -> SubjectRef {
    SubjectRef::new(
        product.id.clone(),
        format!("catalog.products[id={}]", product.id),
        LocalizedCopy::new(format!("Product {}", product.identity.article_number), format!("Produkt {}", product.identity.article_number)),
    )
}

pub fn subject_dataset() -> SubjectRef {
    SubjectRef::whole(LocalizedCopy::new("Manufacturer dataset", "Herstellerdatensatz"))
}

/// 🎛 Nominal diameters this program knows; no source for the series has been read.
pub const VALVE_DN_SERIES: &[u16] = &[10, 15, 20, 25, 32, 40, 50, 65, 80, 100, 125, 150, 200, 250, 300];

/// 📇️ Registry row of the share by which a kvs curve may leave kvs.
pub const KVS_BAND: &str = "ndp.vdi3805-2.kvs-curve-tolerance";
/// 📇️ Registry row of the lowest maximum flow temperature [°C] of a heat generator.
pub const FLOW_TEMPERATURE_MIN: &str = "ndp.vdi3805-3.flow-temperature-min";
/// 📇️ Registry row of the highest maximum flow temperature [°C] of a heat generator.
pub const FLOW_TEMPERATURE_MAX: &str = "ndp.vdi3805-3.flow-temperature-max";
/// 📇️ Registry row of the lowest minimum return temperature [°C] of a heat generator.
pub const RETURN_TEMPERATURE_MIN: &str = "ndp.vdi3805-3.return-temperature-min";
/// 📇️ Registry row of the smallest heat exponent n of a radiator.
pub const HEAT_EXPONENT_MIN: &str = "ndp.vdi3805-6.heat-exponent-min";
/// 📇️ Registry row of the largest heat exponent n of a radiator.
pub const HEAT_EXPONENT_MAX: &str = "ndp.vdi3805-6.heat-exponent-max";
/// 📇️ Registry row of the deviation of the length of a connection direction from 1.
pub const DIRECTION_TOLERANCE: &str = "ndp.vdi3805-1.connection-direction-tolerance";

/// 📇️ Registry row of the smallest kvs [m³/h] of a nominal diameter of [`VALVE_DN_SERIES`].
pub fn kvs_min_row(dn: u16) -> String {
    format!("ndp.vdi3805-2.kvs-min.dn{dn}")
}

/// 🔢️ The number a registry row holds; a row without one refuses the check that is built next.
pub fn registry_limit(row: &str) -> f64 {
    record_ndp_reads(|| ndp_number(row, ANNEX)).0
}

/// 📔️ Fewest fields per record family, its code included, that this program needs; the field tables of sheet 1 have not been read.
pub fn record_min_fields(family: &str) -> Option<usize> {
    match family {
        "010" => Some(6),
        "100" => Some(5),
        "110" => Some(3),
        "200" => Some(5),
        "400" => Some(4),
        "700" => Some(3),
        "900" => Some(2),
        _ => None,
    }
}

fn count_native_records(catalog: &ManufacturerCatalog) -> u32 {
    catalog.products.iter().map(|p| p.records.len() as u32).sum()
}

/// ✅️ Part 1 structural validation over the full manufacturer dataset.
pub fn validate_structure(document: &Vdi3805Snapshot) -> Vec<Diagnostic> {
    let catalog = &document.catalog;
    let mut issues = Vec::new();
    if catalog.file.manufacturer.is_empty() {
        issues.push(Diagnostic::error("catalog.file.manufacturer", LocalizedCopy::new("The manufacturer code is missing.", "Der Herstellercode fehlt.")));
    }
    if catalog.file.charset.is_empty() {
        issues.push(Diagnostic::error("catalog.file.charset", LocalizedCopy::new("The charset is missing.", "Der Zeichensatz fehlt.")));
    }
    if catalog.products.is_empty() {
        issues.push(Diagnostic::error("catalog.products", LocalizedCopy::new("The catalogue holds no product.", "Der Katalog enthält kein Produkt.")));
    }
    let actual = count_native_records(catalog);
    if catalog.file.record_count != actual {
        issues.push(Diagnostic::error("catalog.file.recordCount", LocalizedCopy::new(format!("The header declares {} records, the products hold {actual}.", catalog.file.record_count), format!("Der Dateikopf nennt {} Datensätze, die Produkte enthalten {actual}.", catalog.file.record_count))));
    }
    let product_ids: BTreeSet<String> = catalog.products.iter().map(|p| p.id.clone()).collect();
    for (pi, product) in catalog.products.iter().enumerate() {
        let base = format!("catalog.products[{pi}]");
        if product.identity.article_number.is_empty() {
            issues.push(Diagnostic::error(format!("{base}.identity.articleNumber"), LocalizedCopy::new("The article number is missing.", "Die Artikelnummer fehlt.")));
        }
        if product.identity.manufacturer_code.is_empty() {
            issues.push(Diagnostic::error(format!("{base}.identity.manufacturerCode"), LocalizedCopy::new("The manufacturer code is missing.", "Der Herstellercode fehlt.")));
        }
        if product.identity.product_group.is_empty() {
            issues.push(Diagnostic::error(format!("{base}.identity.productGroup"), LocalizedCopy::new("The product group is missing.", "Die Produktgruppe fehlt.")));
        }
        if product.configuration.id.is_empty() {
            issues.push(Diagnostic::error(format!("{base}.configuration.id"), LocalizedCopy::new("The configuration id is missing.", "Die Konfigurations-ID fehlt.")));
        }
        let has_100 = product.records.iter().any(|r| r.family.0 == "100");
        if !has_100 {
            issues.push(Diagnostic::error(format!("{base}.records"), LocalizedCopy::new("Record 100, which this program needs, is missing.", "Satz 100, den dieses Programm braucht, fehlt.")));
        }
        for (ri, record) in product.records.iter().enumerate() {
            if product.sheet.0 == 22 && record.family.has_part22_correction_fields() {
                continue;
            }
            let min = if (record.family.0 == "700" && !record_700_projects_title(product.sheet)) || (product.sheet.0 == 21 && record.family.0 == "200") || (product.sheet.0 == 18 && matches!(record.family.0.as_str(), "400" | "710.02" | "710.05" | "710.07" | "710.09" | "710.12" | "710.21" | "710.51" | "710.52" | "710.82")) || (product.sheet.0 == 20 && matches!(record.family.0.as_str(), "300" | "400" | "710.04" | "710.15" | "710.41")) || (product.sheet.0 == 4 && matches!(record.family.0.as_str(), "710.01" | "710.04" | "710.11" | "710.41")) { Some(2) } else { record_min_fields(record.family.0.as_str()) };
            if let Some(min) = min {
                if record.fields.len() < min {
                    issues.push(Diagnostic::error(format!("{base}.records[{ri}]"), LocalizedCopy::new(format!("Record {} needs at least {min} fields in this program and has {}.", record.family.0, record.fields.len()), format!("Satz {} braucht in diesem Programm mindestens {min} Felder und hat {}.", record.family.0, record.fields.len()))));
                }
            } else {
                let known: BTreeSet<&str> = RecordFamilyId::all_known().iter().copied().collect();
                if !known.contains(record.family.0.as_str()) && !record.family.0.starts_with('9') {
                    issues.push(Diagnostic::error(format!("{base}.records[{ri}].family"), {
                        let family = names::quoted(&record.family.0);
                        LocalizedCopy::new(format!("The record family {} is not in the list of this program.", family.en), format!("Die Satzart {} steht nicht in der Liste dieses Programms.", family.de))
                    }));
                }
            }
        }
        if let Some(geom_ref) = &product.configuration.geometry_ref {
            if !document.geometry.contains_key(geom_ref) {
                issues.push(Diagnostic::error(format!("{base}.configuration.geometryRef"), LocalizedCopy::new(format!("The geometry `{geom_ref}` does not exist."), format!("Die Geometrie `{geom_ref}` existiert nicht."))));
            }
            let has_200 = product.records.iter().any(|r| r.family.0 == "200");
            if !has_200 {
                issues.push(Diagnostic::error(format!("{base}.records"), LocalizedCopy::new("The product references a geometry, but record 200 is missing.", "Das Produkt verweist auf eine Geometrie, aber Satz 200 fehlt.")));
            }
        }
        for (fi, fun_ref) in product.configuration.function_refs.iter().enumerate() {
            if !document.curves.contains_key(fun_ref) {
                issues.push(Diagnostic::error(format!("{base}.configuration.functionRefs[{fi}]"), LocalizedCopy::new(format!("The curve `{fun_ref}` does not exist."), format!("Die Kennlinie `{fun_ref}` existiert nicht."))));
            }
        }
        for (ai, link) in product.accessories.iter().enumerate() {
            if link.accessory_id.trim().is_empty() || !product_ids.contains(&link.accessory_id) {
                issues.push(Diagnostic::error(format!("{base}.accessories[{ai}].accessoryId"), LocalizedCopy::new(format!("The accessory `{}` is not in the catalogue.", link.accessory_id), format!("Das Zubehör `{}` ist nicht im Katalog.", link.accessory_id))));
            }
        }
        for (ci, link) in product.components.iter().enumerate() {
            if link.component_id.trim().is_empty() || !product_ids.contains(&link.component_id) {
                issues.push(Diagnostic::error(format!("{base}.components[{ci}].componentId"), LocalizedCopy::new(format!("The component `{}` is not in the catalogue.", link.component_id), format!("Die Komponente `{}` ist nicht im Katalog.", link.component_id))));
            }
        }
        let title_locales: BTreeSet<&str> = product.title.iter().map(|t| t.locale.as_str()).collect();
        for (locale, en, de) in [("de", "The title has no German text.", "Dem Titel fehlt der deutsche Text."), ("en", "The title has no English text.", "Dem Titel fehlt der englische Text.")] {
            if !title_locales.contains(locale) {
                issues.push(Diagnostic::error(format!("{base}.title"), LocalizedCopy::new(en, de)));
            }
        }
    }
    issues
}

/// 🔢️ Linear map between two scalar domains.
pub fn linear_map(x: f64, x0: f64, x1: f64, y0: f64, y1: f64) -> f64 {
    if (x1 - x0).abs() < f64::EPSILON {
        return y0;
    }
    y0 + (x - x0) * (y1 - y0) / (x1 - x0)
}

//#endregion 🔖️ComplianceHelpers

//#region 🧪️ComplianceTests
#[cfg(test)]
#[path = "../../🧪️tests/⚖️compliance/🦀️.rs"]
mod compliance_tests;
//#endregion 🧪️ComplianceTests

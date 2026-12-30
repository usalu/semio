//! 📚️ VDI 3805 document checks: catalog integrity, historical sheets, edition profiles, operative sheet coverage and `evaluate`, which assembles the compliance report.

use super::*;

//#region 🔖️ComplianceReport

#[path = "🗃️catalog/🦀️.rs"]
mod catalog_integrity;
use catalog_integrity::*;

#[path = "📏️model-range/🦀️.rs"]
pub mod model_range;
use model_range::check_model_range;

#[path = "🗂️file-header-and-historical-checks/🦀️.rs"]
mod file_header_and_historical_checks;
use file_header_and_historical_checks::*;

pub use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;

/// 📋️ VDI 3805 Part 1 + claimed Blatt conformance report (no registry/IO plumbing noise).
pub fn evaluate(document: &Vdi3805Snapshot) -> CheckReport {
    evaluate_scoped(document, Scope::All)
}

/// 📦️ The sheet checks of one product, their paths under `row`, its value path.
pub fn check_product_row(document: &Vdi3805Snapshot, product: &CatalogueProduct, row: &str) -> Vec<CheckResult> {
    addressed(check_sheet_product(document, product), &product.id, row)
}

/// 🧮️ The report restricted to `scope`: the head (Part 1 structure and catalogue integrity) or the tail (historical sheets, edition profiles, operative coverage, empty catalogue); `Scope::All` is the full evaluation in report order. A document beyond the [`model_range`] yields only the rows that say so.
pub fn evaluate_scoped(document: &Vdi3805Snapshot, scope: Scope<'_>) -> CheckReport {
    let mut report = CheckReport::default();
    let beyond = check_model_range(document);
    if !beyond.is_empty() {
        if scope.part("head") {
            report.extend(beyond);
        }
        return report;
    }
    if scope.part("head") {
        report.extend(check_part1(document));
        report.extend(check_catalog_integrity(document));
    }
    if scope == Scope::All {
        for (product, row) in document.catalog.products.iter().zip(document.catalog.product_paths()) {
            report.extend(check_product_row(document, product, &row));
        }
    }
    if scope.part("tail") {
        report.extend(check_historical(document));
        report.extend(check_edition_profiles(document));
        report.extend(check_operative_sheet_coverage(document));
        if document.catalog.products.is_empty() {
            report.push(
                CheckResult::assess("vdi3805.1.empty", part_label(1), clause("1", "4.1"), subject_dataset(), copy("Catalogue products", "Katalogprodukte"))
                    .annex(ANNEX)
                    .not_applicable(copy("No products to assess against product sheets.", "Keine Produkte für Blattprüfungen vorhanden."))
                    .build(),
            );
        }
    }
    report
}
//#endregion 🔖️ComplianceReport

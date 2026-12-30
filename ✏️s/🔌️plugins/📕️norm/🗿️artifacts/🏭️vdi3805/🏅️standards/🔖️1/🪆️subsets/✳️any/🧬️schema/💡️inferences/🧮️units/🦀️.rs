//! 🧮️ VDI 3805 check units in exactly the order of `evaluate`: the head (Part 1 structure and catalogue integrity), one unit per catalogue product, then the tail (historical sheets, edition profiles, operative coverage, empty catalogue).

use super::*;
use semio_s_plugin_norm_compliance::incremental_evaluation::{CheckUnit, CostTier, Rows, UnitSource};

/// 🧮️ The unit source of a VDI 3805 manufacturer dataset: `SharedEvaluation<Vdi3805Units>` is the one evaluation path of editor and viewer.
pub struct Vdi3805Units;

/// 📖️ What a product row unit reads besides its own row: the edition profile of its sheet, the correction date that selects the applicable record rules the characteristic curves (their keys feed the remedies) and the stated zeros.
const SHARED: [&str; 4] = ["editionProfile", "correctionAsOf", "curves", "statedZeros"];
/// 📖️ What the head unit (Part 1 structure, catalogue integrity, index, geometry and curve keys, correction date, strict flag, limits, stated zeros) reads: everything but the edition profile.
const HEAD: [&str; 8] = ["catalog", "correctionAsOf", "strictMode", "geometry", "curves", "limits", "index", "statedZeros"];
/// 📖️ What the tail unit (historical sheets, edition profiles, operative coverage, empty catalogue) reads: the profile map, the flags, the file header and the identity, sheet, records and configuration of the products; not the geometry, curves, limits, index, titles or links.
const TAIL: [&str; 9] = ["editionProfile", "strictMode", "correctionAsOf", "catalog.file", "catalog.products.*.id", "catalog.products.*.sheet", "catalog.products.*.identity", "catalog.products.*.records", "catalog.products.*.configuration"];
/// 📖️ What the only unit of a document beyond the model range reads: everything, because every list counts.
const WHOLE: [&str; 9] = ["catalog", "correctionAsOf", "strictMode", "geometry", "curves", "limits", "index", "editionProfile", "statedZeros"];
const PRODUCTS: &str = "catalog.products";

fn run(scope: Scope<'static>) -> impl Fn(&Vdi3805Snapshot) -> Vec<CheckResult> + Send + Sync + 'static {
    move |document| evaluate_scoped(document, scope).checks
}

impl UnitSource for Vdi3805Units {
    type Document = Vdi3805Snapshot;

    const OWNERS: semio_s_plugin_norm_compliance::Owners = semio_s_plugin_norm_compliance::Owners { collections: &[], document_level: &["vdi3805.1.", "vdi3805.coverage."], filed: false };

    fn units(document: &Vdi3805Snapshot) -> Vec<CheckUnit<Vdi3805Snapshot>> {
        if !model_range::check_model_range(document).is_empty() {
            return Rows::new(SHARED).global_reading(&WHOLE, run(Scope::Part("head"))).finish();
        }
        let mut rows = Rows::new(SHARED).global_reading(&HEAD, run(Scope::Part("head")));
        for (index, (product, row)) in document.catalog.products.iter().zip(document.catalog.product_paths()).enumerate() {
            let by_id = row.contains("[id=");
            let id = if by_id { product.id.clone() } else { format!("[{index}]") };
            rows = rows.row("products", PRODUCTS, index, &id, CostTier::T0, &[], move |d: &Vdi3805Snapshot| d.catalog.products.get(index).map_or_else(Vec::new, |product| check_product_row(d, product, &row)));
        }
        rows.part_reading("tail", &TAIL, run(Scope::Part("tail"))).finish()
    }
}

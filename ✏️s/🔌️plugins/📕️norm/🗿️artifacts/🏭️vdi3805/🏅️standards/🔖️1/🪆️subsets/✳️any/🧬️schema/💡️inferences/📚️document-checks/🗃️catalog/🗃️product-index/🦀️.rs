//! 🗃️ Product checks: the product ids and the per product identity, records, links and geometry of the catalog integrity check. See [`super`].

use super::*;

#[path = "🪪️records/🦀️.rs"]
mod records;
use records::{check_product_identity, check_product_configuration, check_product_record_700, check_native_records};

#[path = "🔗️links/🦀️.rs"]
mod links;
use links::{check_dangling_links, check_link_quantities, check_product_geometry};

/// 🆔 Checks that every product id is unique.
pub(super) fn check_unique_product_ids(document: &Vdi3805Snapshot, out: &mut Vec<CheckResult>, product_ids: &BTreeSet<String>) {
    let unique_ok = product_ids.len() == document.catalog.products.len();
    let mut dup = CheckResult::assess(
        "vdi3805.1.products.uniqueId",
        part_label(1),
        clause("1", "4.1"),
        subject_dataset(),
        copy("Unique product ids", "Eindeutige Produkt-IDs"),
    )
    .annex(ANNEX)
    .minimum(
        Quantity::new(QuantityKind::Dimensionless, product_ids.len() as f64),
        Quantity::new(QuantityKind::Dimensionless, document.catalog.products.len() as f64),
    )
    .status(if unique_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if unique_ok {
        dup = dup.explanation(copy("Every catalogue product id is unique.", "Jede Katalog-Produkt-ID ist eindeutig."));
    } else {
        dup = dup
            .explanation(copy("Duplicate product ids in catalog.products.", "Doppelte Produkt-IDs in catalog.products."))
            .remedy(Remedy::exactly(
                SubjectRef::new("", "catalog.products[0].id", copy("Product id", "Produkt-ID")),
                Quantity::new(QuantityKind::Dimensionless, 0.0),
                Quantity::new(QuantityKind::Dimensionless, 1.0),
                copy("Give each catalogue product a unique id.", "Jeder Katalogprodukt eine eindeutige ID geben."),
            ));
    }
    out.push(dup.build());
}

/// 📦 Checks the identity, the records and the geometry of every product.
pub(super) fn check_products(document: &Vdi3805Snapshot, out: &mut Vec<CheckResult>, product_ids: &BTreeSet<String>) {
    for product in &document.catalog.products {
        let article = product.id.as_str();
        let id_ok = check_product_identity(out, product, article);
        check_product_configuration(out, product, article);
        check_product_record_700(out, product, article);
        check_native_records(out, product, article);
        check_dangling_links(out, product_ids, product, article);
        check_link_quantities(out, product_ids, product, article);
        check_product_geometry(document, out, product, article, id_ok);
    }
}

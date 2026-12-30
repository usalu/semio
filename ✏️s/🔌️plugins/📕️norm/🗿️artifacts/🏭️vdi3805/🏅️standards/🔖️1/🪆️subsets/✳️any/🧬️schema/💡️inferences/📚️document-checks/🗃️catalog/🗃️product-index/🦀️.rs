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
    if document.catalog.products.is_empty() {
        dup = dup.not_applicable(copy("No product is entered, so no ids are compared.", "Kein Produkt eingetragen; es werden keine IDs verglichen."));
    } else if unique_ok {
        dup = dup.explanation(copy("Every catalogue product id is unique.", "Jede Katalog-Produkt-ID ist eindeutig."));
        let blank = document.catalog.products.iter().enumerate().filter(|(_, product)| product.id.trim().is_empty());
        dup = left_open(dup, blank.map(|(index, _)| SubjectRef::new("", format!("catalog.products[{index}].id"), copy(format!("Id of product {}", index + 1), format!("ID von Produkt {}", index + 1)))).collect());
    } else {
        let products = &document.catalog.products;
        let repeated: Vec<usize> = (0..products.len()).filter(|index| products[..*index].iter().any(|earlier| earlier.id == products[*index].id)).collect();
        let ids: BTreeSet<&str> = repeated.iter().map(|index| products[*index].id.as_str()).collect();
        dup = dup.explanation(copy(format!("Several products share an id: {}.", listed(&ids)), format!("Mehrere Produkte teilen sich eine ID: {}.", listed(&ids))));
        for index in repeated {
            let article = &products[index].identity.article_number;
            let free = !article.is_empty() && !product_ids.contains(article) && products.iter().filter(|other| other.identity.article_number == *article).count() == 1;
            dup = dup.remedy(choice(
                SubjectRef::new("", format!("catalog.products[{index}].id"), copy(format!("Id of product {}", index + 1), format!("ID von Produkt {}", index + 1))),
                free.then(|| article.clone()).into_iter().collect(),
                copy("Give each catalogue product a unique id.", "Jedem Katalogprodukt eine eindeutige ID geben."),
            ));
        }
    }
    out.push(dup.build());
}

/// 🔁️ The products whose components lead back to themselves; a link that ends outside the catalogue or has no way back is dropped until none is left.
fn products_in_a_loop(products: &[CatalogueProduct]) -> BTreeSet<usize> {
    let places: std::collections::BTreeMap<&str, usize> = products.iter().enumerate().map(|(index, product)| (product.id.as_str(), index)).collect();
    let mut links: Vec<(usize, usize)> = products.iter().enumerate().flat_map(|(owner, product)| product.components.iter().filter(|link| !link.component_id.trim().is_empty()).filter_map(|link| places.get(link.component_id.as_str()).copied()).map(move |part| (owner, part))).collect();
    loop {
        let (owners, parts): (BTreeSet<usize>, BTreeSet<usize>) = links.iter().copied().unzip();
        let held = links.len();
        links.retain(|(owner, part)| parts.contains(owner) && owners.contains(part));
        if links.len() == held {
            return owners;
        }
    }
}

/// 📦 Checks the identity, the records and the geometry of every product.
pub(super) fn check_products(document: &Vdi3805Snapshot, out: &mut Vec<CheckResult>, product_ids: &BTreeSet<String>) {
    let looped = products_in_a_loop(&document.catalog.products);
    for (index, (product, row)) in document.catalog.products.iter().zip(document.catalog.product_paths()).enumerate() {
        let article = product.id.as_str();
        let first = out.len();
        check_product_identity(out, product, article);
        check_product_configuration(out, product, article);
        check_product_record_700(out, product, article);
        check_native_records(out, product, article);
        check_dangling_links(out, product_ids, product, article, looped.contains(&index));
        check_link_quantities(out, product_ids, product, article);
        check_product_geometry(document, out, product, article);
        let checks = addressed(out.split_off(first), article, &row);
        out.extend(checks);
    }
}

//! 🖱️ The document and the signature windows of the shared selection law, read by the editor and the viewer.

use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;
use semio_s_plugin_norm_app_surface::selection_law::SelectionCases;

pub fn cases() -> SelectionCases<Vdi3805Snapshot> {
    let mut document = Vdi3805Snapshot::default();
    let mut product = document.catalog.products[0].clone();
    let ids = [product.id.clone(), "second-product".to_owned()];
    product.id = ids[1].clone();
    document.catalog.products.push(product);
    let windows = [super::ATTRIBUTES, super::CURVE].into_iter().map(|role| (role, "catalog.products", ids.clone())).collect();
    SelectionCases { document, windows }
}

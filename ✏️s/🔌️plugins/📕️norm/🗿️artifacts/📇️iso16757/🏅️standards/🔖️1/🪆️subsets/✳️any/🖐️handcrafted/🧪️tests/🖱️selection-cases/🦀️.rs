//! 🖱️ The document and the signature windows of the shared selection law, read by the editor and the viewer.

use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_s_plugin_norm_app_surface::selection_law::SelectionCases;

pub fn cases() -> SelectionCases<Iso16757Snapshot> {
    let mut document = Iso16757Snapshot::default();
    let mut product = document.catalogue.products[0].clone();
    let ids = [product.id.clone(), "second-product".to_owned()];
    product.id = ids[1].clone();
    product.names.preferred.text = "Second product".to_owned();
    document.catalogue.products.push(product);
    SelectionCases { document, windows: vec![(super::CLASSES, "catalogue.products", ids)] }
}

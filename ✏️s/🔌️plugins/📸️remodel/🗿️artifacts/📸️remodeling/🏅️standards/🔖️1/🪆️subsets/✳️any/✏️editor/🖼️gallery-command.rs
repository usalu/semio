//! 🖼️ Host-only gallery thumbnail preparation command.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "prepare-gallery-preview")]
pub struct PrepareGalleryPreview {
    pub window_id: String,
    pub asset_id: String,
}

pub mod prepare_gallery_preview {
    pub use super::PrepareGalleryPreview;
    pub fn handle(_: &PrepareGalleryPreview, _: &semio_plugin::ArtifactView<'_, semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot>, _: &semio_plugin::ConfigView<'_, semio_plugin::NoConfig>) -> Result<semio_plugin::Emit<semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation, semio_plugin::NoConfigMutation>, semio_plugin::Fault> {
        Err(semio_plugin::Fault::from("remodeling.gallery-preview.requires-job"))
    }
}

//! ⚙️ ⚙️ Remodeling play app commands command — `set-geo-params`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_geo_params::update_geo_params;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::GeoParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "geo-params")]
pub struct SetGeoParams {
    #[value(default)]
    pub enabled: Option<bool>,
    #[value(default)]
    pub origin_lon: Option<f64>,
    #[value(default)]
    pub origin_lat: Option<f64>,
    #[value(default)]
    pub origin_alt: Option<f64>,
    #[value(default)]
    pub gsd_m: Option<f32>,
    #[value(default)]
    pub dsm_cell_m: Option<f32>,
    #[value(default)]
    pub dtm_filter_radius_m: Option<f32>,
    #[value(default)]
    pub ortho_max_px: Option<u32>,
}

/// 🎚️ Changes exactly the settings the payload names; every other setting of the group keeps its value.
pub fn handle(payload: &SetGeoParams, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let current = &doc.snapshot.params.geo;
    Ok(Emit::mutations(vec![update_geo_params(GeoParams {
        enabled: payload.enabled.unwrap_or(current.enabled),
        origin_lon: payload.origin_lon.or(current.origin_lon),
        origin_lat: payload.origin_lat.or(current.origin_lat),
        origin_alt: payload.origin_alt.or(current.origin_alt),
        gsd_m: payload.gsd_m.unwrap_or(current.gsd_m),
        dsm_cell_m: payload.dsm_cell_m.unwrap_or(current.dsm_cell_m),
        dtm_filter_radius_m: payload.dtm_filter_radius_m.unwrap_or(current.dtm_filter_radius_m),
        ortho_max_px: payload.ortho_max_px.unwrap_or(current.ortho_max_px),
    })]))
}

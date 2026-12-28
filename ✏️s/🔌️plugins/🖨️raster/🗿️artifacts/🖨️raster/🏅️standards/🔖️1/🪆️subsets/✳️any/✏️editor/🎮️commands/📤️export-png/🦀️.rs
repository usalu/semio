//! 📤️ Export the visible layer composition through a cancellable download job.
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_plugin::{ArtifactView,ConfigView,Emit,Fault};
use semio_framework_value_derive::{FromValue,ToValue};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword="export-png")]
pub struct ExportPng {pub percent:Option<u32>,pub width:Option<u32>,pub height:Option<u32>,pub pixelated:Option<bool>}

pub fn handle(_: &ExportPng,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}

//! 📂️ The typed Layout image picker command.
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue,ToValue};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use crate::config::{LayoutConfig,LayoutConfigMutation};

#[derive(Clone,Debug,PartialEq,FromValue,ToValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
#[dsl(keyword="pick-image")]
pub struct PickImage {}

/// 🚫️ Only the retained command may issue the bound picker.
pub fn handle(_: &PickImage,_:&ArtifactView<'_,LayoutSnapshot>,_:&ConfigView<'_,LayoutConfig>)->Result<Emit<LayoutMutation,LayoutConfigMutation>,Fault>{Err(Fault::from("layout image picker requires its retained operation"))}

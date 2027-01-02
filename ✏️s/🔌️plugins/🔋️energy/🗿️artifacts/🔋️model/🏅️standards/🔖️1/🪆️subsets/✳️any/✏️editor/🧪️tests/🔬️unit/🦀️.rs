use super::*;
use crate::model::{Surface, Thermostat};
use std::collections::BTreeSet;

fn model_value(snapshot:&EnergyModelSnapshot)->serde_json::Value{serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(snapshot)).unwrap()["model"].clone()}
fn plain_model(snapshot:&EnergyModelSnapshot)->crate::model::Model{serde_json::from_value(model_value(snapshot)).expect("the snapshot projects to a plain model")}
fn plain_value(model:&crate::model::Model)->serde_json::Value{serde_json::to_value(model).unwrap()}
use semio_plugin::PluginApp as _;


include!("🧰️definition-and-vocabulary-laws/🦀️.rs");


include!("🔍️inspector-and-verb-laws/🦀️.rs");
include!("🌦️bind-epw-laws/🦀️.rs");

include!("🌉️host-merge-ownership-and-recolour-laws/🦀️.rs");


include!("🧺️multi-edit-laws/🦀️.rs");

#[test]
fn declares_the_vector_preview_output_port() {
    let io = crate::media_export::io();
    let port = io.ports.iter().find(|port| port.id == "image:out").unwrap();
    assert_eq!(port.direction, semio_plugin::MediaPortDirection::Out);
    assert_eq!(port.media_type, semio_framework::MediaType { class: semio_framework::MediaClass::TwoD, form: semio_framework::MediaForm::Vector });
    assert_eq!(port.kind_id.as_deref(), Some("2d.image"));
}



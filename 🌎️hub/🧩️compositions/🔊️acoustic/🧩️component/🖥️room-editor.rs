//! 🖥️ Native Acoustic room editor using the shared journal mutation.

use super::room_codec::{AcousticMutation, AcousticSnapshot};
#[path = "🎚️specular-config.rs"]
mod specular_config;
#[path = "🎛️room-controls.rs"]
mod room_controls;
#[path = "📊️specular-result.rs"]
mod specular_result;
#[path = "📋️specular-table.rs"]
mod specular_table;
#[path = "📦️specular-source.rs"]
mod specular_source;
#[path = "🧮️specular-custody.rs"]
mod specular_custody;
#[path = "⏯️specular-job.rs"]
mod specular_job;
use semio_plugin::app::{MediaWindowKit, TableView, TableWindowKit, WindowKit};
use semio_framework::{ToolExecutionContract, ToolFactoryKey, ToolJobFactory};
use semio_framework_2d_compute::EngineHandles;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_dsl_record::BorrowedDslRecord;
use semio_framework_schema_composition::{ArtifactCompositionFields, ChildRefVisitor};
use semio_framework_value::{DslValue, RetirementDemand, RetainedCloneGrant, RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::{ArtifactEditor, EditorApp, LocalizedLabel};
use std::sync::Arc;

const KIND: &str = "s.acoustic.room";
const SCHEMA: &str = "acoustic.room";
const TOOL: &str = "setTemperature";
const FIELD: &str = "setField";
const AIR: &str = "setAirAbsorption";
const SET_SPECULAR: &str = "setSpecularSelection";
const DIMENSIONS: &str = "setDimensions";
const ABSORPTION: &str = "setAbsorption";
const MOVE_SOURCE: &str = "moveSource";
const MOVE_RECEIVER: &str = "moveReceiver";
const SOURCE_POWER: &str = "setSourcePower";
const SOURCE_DIRECTIVITY: &str = "setSourceDirectivity";
const RECEIVER_HEADING: &str = "setReceiverHeading";
const ADD_SOURCE: &str = "addSource";
const REMOVE_SOURCE: &str = "removeSource";
const ADD_RECEIVER: &str = "addReceiver";
const REMOVE_RECEIVER: &str = "removeReceiver";
const BODY: &str = "framework.window.text";
const DIALECT: Dialect = Dialect { artifact_kind: KIND, standard: StandardId("1"), subset: SubsetId("*") };

impl ArtifactCompositionFields for AcousticSnapshot {
    fn visit_child_refs<'a, V: ChildRefVisitor<'a>>(&'a self, _visitor: &mut V) -> Result<(), V::Error> { Ok(()) }
}

impl protocol::SemanticMutation<AcousticSnapshot> for AcousticMutation {
    fn kinds() -> &'static [protocol::SemanticDescriptor] { &[protocol::SemanticDescriptor { verb:"edit", entity:"room", kind:"acoustic-room-edit", record:"AcousticMutation" }] }
    fn semantics(&self) -> &'static protocol::SemanticDescriptor { &Self::kinds()[0] }
    fn label(&self) -> LocalizedLabel { LocalizedLabel::native("Edit Acoustic Room", "Akustikraum bearbeiten") }
    fn target(&self) -> Vec<String> { vec!["scene".into()] }
}
impl protocol::ArtifactPersistedOperation for AcousticMutation {
    fn install_persisted_receiving(wire: protocol::os_store::ArtifactOperationWire<Self>) -> protocol::os_store::ArtifactOperationWire<Self> { wire.with_original_encoded_binary_receiving() }
}

pub mod set_field {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "set-field")]
    pub struct SetField { pub group:String, pub field:String, pub value:String, pub id:String }
    pub fn handle(payload: &SetField, doc: &ArtifactView<'_, AcousticSnapshot>, cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        let allowed = match payload.group.as_str() {
            DIMENSIONS => ["width", "depth", "height"].contains(&payload.field.as_str()),
            TOOL => payload.field == "temperature",
            AIR => ["relativeHumidity", "airAbsorption"].contains(&payload.field.as_str()),
            ABSORPTION => ["hz125", "hz250", "hz500", "hz1000", "hz2000", "hz4000"].contains(&payload.field.as_str()),
            MOVE_SOURCE | MOVE_RECEIVER => ["x", "y", "z"].contains(&payload.field.as_str()),
            SOURCE_POWER => payload.field == "power",
            SOURCE_DIRECTIVITY => ["heading", "directivity"].contains(&payload.field.as_str()),
            RECEIVER_HEADING => payload.field == "heading",
            _ => false,
        };
        if !allowed { return Err(Fault::from("acoustic.invalid-field")); }
        let scene = &doc.snapshot.scene;
        let room = scene.get("room").ok_or_else(|| Fault::from("acoustic.room-required"))?;
        let number = |value: &DslValue, key: &str| value.get(key).and_then(DslValue::as_f64).ok_or_else(|| Fault::from("acoustic.number-required"));
        let changed = |value: &DslValue, key: &str| if payload.field == key { payload.value.parse::<f64>().map_err(|_| Fault::from("acoustic.number-required")) } else { number(value, key) };
        let point = |collection: &str| scene.get(collection).and_then(DslValue::as_array).and_then(|points| points.iter().find(|point| point.get("id").and_then(DslValue::as_str) == Some(payload.id.as_str()))).ok_or_else(|| Fault::from("acoustic.point-required"));
        match payload.group.as_str() {
            DIMENSIONS => set_dimensions::handle(&set_dimensions::SetDimensions { width:changed(room,"width")?, depth:changed(room,"depth")?, height:changed(room,"height")? }, doc, cfg),
            TOOL => set_temperature::handle(&set_temperature::SetTemperature { temperature:changed(room,"temperature")? }, doc, cfg),
            AIR => {
                let enabled = if payload.field == "airAbsorption" { payload.value.parse::<bool>().map_err(|_| Fault::from("acoustic.air-absorption-flag-required"))? } else { matches!(room.get("airAbsorption"), Some(DslValue::Bool(true))) };
                set_air_absorption::handle(&set_air_absorption::SetAirAbsorption { relative_humidity:changed(room,"relativeHumidity")?, air_absorption:enabled }, doc, cfg)
            }
            ABSORPTION => {
                let values = room.get("boundaries").and_then(|b| b.get(&payload.id)).and_then(DslValue::as_array).ok_or_else(|| Fault::from("acoustic.boundary-required"))?;
                if values.len() != 6 { return Err(Fault::from("acoustic.invalid-absorption")); }
                let mut coefficients = [0.0; 6];
                for (index, key) in ["hz125","hz250","hz500","hz1000","hz2000","hz4000"].iter().enumerate() {
                    coefficients[index] = if payload.field == *key { payload.value.parse().map_err(|_| Fault::from("acoustic.number-required"))? } else { values[index].as_f64().ok_or_else(|| Fault::from("acoustic.number-required"))? };
                }
                set_absorption::handle(&set_absorption::SetAbsorption { boundary:payload.id.clone(), hz125:coefficients[0], hz250:coefficients[1], hz500:coefficients[2], hz1000:coefficients[3], hz2000:coefficients[4], hz4000:coefficients[5] }, doc, cfg)
            }
            MOVE_SOURCE | MOVE_RECEIVER => {
                let value = point(if payload.group == MOVE_SOURCE { "sources" } else { "receivers" })?.get("position").ok_or_else(|| Fault::from("acoustic.invalid-position"))?;
                let (x,y,z) = (changed(value,"x")?,changed(value,"y")?,changed(value,"z")?);
                if payload.group == MOVE_SOURCE { move_source::handle(&move_source::MoveSource { id:payload.id.clone(), x,y,z }, doc,cfg) } else { move_receiver::handle(&move_receiver::MoveReceiver { id:payload.id.clone(), x,y,z }, doc,cfg) }
            }
            SOURCE_POWER => set_source_power::handle(&set_source_power::SetSourcePower { id:payload.id.clone(), power:changed(point("sources")?,"power")? }, doc,cfg),
            SOURCE_DIRECTIVITY => {
                let source = point("sources")?;
                let directivity = if payload.field == "directivity" { payload.value.as_str() } else { source.get("directivity").and_then(DslValue::as_str).ok_or_else(|| Fault::from("acoustic.directivity-required"))? };
                set_source_directivity::handle(&set_source_directivity::SetSourceDirectivity { id:payload.id.clone(), heading:changed(source,"heading")?, directivity:directivity.into() }, doc,cfg)
            }
            RECEIVER_HEADING => set_receiver_heading::handle(&set_receiver_heading::SetReceiverHeading { id:payload.id.clone(), heading:changed(point("receivers")?,"heading")? }, doc,cfg),
            _ => Err(Fault::from("acoustic.unsupported-command")),
        }
    }
}

pub mod set_temperature {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "set-temperature")]
    pub struct SetTemperature { pub temperature: f64 }

    pub fn handle(payload: &SetTemperature, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !(-20.0..=50.0).contains(&payload.temperature) { return Err(Fault::from("acoustic.invalid-temperature")); }
        let change = DslValue::object([("type".into(), DslValue::String("setTemperature".into())), ("temperature".into(), DslValue::json_number(payload.temperature))]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision: doc.snapshot.revision, change }]))
    }
}

pub mod set_air_absorption {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[value(rename_all = "camelCase")]
    #[dsl(keyword = "set-air-absorption")]
    pub struct SetAirAbsorption {
        #[dsl(key = "relativeHumidity")]
        pub relative_humidity:f64,
        #[dsl(key = "airAbsorption")]
        pub air_absorption:bool,
    }
    impl SetAirAbsorption {
        pub fn valid(&self) -> bool { (10.0..=100.0).contains(&self.relative_humidity) }
    }
    pub fn handle(payload: &SetAirAbsorption, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !payload.valid() { return Err(Fault::from("acoustic.invalid-relative-humidity")); }
        let change = DslValue::object([
            ("type".into(), DslValue::String(AIR.into())),
            ("relativeHumidity".into(), DslValue::json_number(payload.relative_humidity)),
            ("airAbsorption".into(), DslValue::Bool(payload.air_absorption)),
        ]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision:doc.snapshot.revision, change }]))
    }
}

pub mod set_dimensions {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "set-dimensions")]
    pub struct SetDimensions { pub width:f64, pub depth:f64, pub height:f64 }
    impl SetDimensions { pub fn valid(&self) -> bool { [self.width,self.depth,self.height].iter().all(|n| (0.5..=100.0).contains(n)) } }
    pub fn handle(payload: &SetDimensions, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !payload.valid() { return Err(Fault::from("acoustic.invalid-dimensions")); }
        let change = DslValue::object([("type".into(), DslValue::String("setDimensions".into())), ("width".into(), DslValue::json_number(payload.width)), ("depth".into(), DslValue::json_number(payload.depth)), ("height".into(), DslValue::json_number(payload.height))]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision:doc.snapshot.revision, change }]))
    }
}

pub mod set_absorption {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "set-absorption")]
    pub struct SetAbsorption { pub boundary:String, pub hz125:f64, pub hz250:f64, pub hz500:f64, pub hz1000:f64, pub hz2000:f64, pub hz4000:f64 }
    impl SetAbsorption {
        pub fn coefficients(&self) -> [f64;6] { [self.hz125,self.hz250,self.hz500,self.hz1000,self.hz2000,self.hz4000] }
        pub fn valid(&self) -> bool { matches!(self.boundary.as_str(), "left"|"right"|"front"|"back"|"floor"|"ceiling") && self.coefficients().iter().all(|n| (0.0..=1.0).contains(n)) }
    }
    pub fn handle(payload: &SetAbsorption, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !payload.valid() { return Err(Fault::from("acoustic.invalid-absorption")); }
        let change = DslValue::object([("type".into(), DslValue::String("setAbsorption".into())), ("boundary".into(), DslValue::String(payload.boundary.clone())), ("coefficients".into(), DslValue::Array(payload.coefficients().into_iter().map(DslValue::json_number).collect()))]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision:doc.snapshot.revision, change }]))
    }
}

fn valid_id(id: &str) -> bool { !id.is_empty() && id.chars().count() <= 128 }

pub mod move_source {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "move-source")]
    pub struct MoveSource { pub id:String, pub x:f64, pub y:f64, pub z:f64 }
    impl MoveSource { pub fn valid(&self) -> bool { valid_id(&self.id) && [self.x,self.y,self.z].iter().all(|n| (0.0..=100.0).contains(n)) } }
    pub fn handle(payload: &MoveSource, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !payload.valid() { return Err(Fault::from("acoustic.invalid-position")); }
        let position = DslValue::object([("x".into(), DslValue::json_number(payload.x)), ("y".into(), DslValue::json_number(payload.y)), ("z".into(), DslValue::json_number(payload.z))]);
        let change = DslValue::object([("type".into(), DslValue::String("moveSource".into())), ("id".into(), DslValue::String(payload.id.clone())), ("position".into(), position)]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision:doc.snapshot.revision, change }]))
    }
}

pub mod move_receiver {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "move-receiver")]
    pub struct MoveReceiver { pub id:String, pub x:f64, pub y:f64, pub z:f64 }
    impl MoveReceiver { pub fn valid(&self) -> bool { valid_id(&self.id) && [self.x,self.y,self.z].iter().all(|n| (0.0..=100.0).contains(n)) } }
    pub fn handle(payload: &MoveReceiver, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !payload.valid() { return Err(Fault::from("acoustic.invalid-position")); }
        let position = DslValue::object([("x".into(), DslValue::json_number(payload.x)), ("y".into(), DslValue::json_number(payload.y)), ("z".into(), DslValue::json_number(payload.z))]);
        let change = DslValue::object([("type".into(), DslValue::String("moveReceiver".into())), ("id".into(), DslValue::String(payload.id.clone())), ("position".into(), position)]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision:doc.snapshot.revision, change }]))
    }
}

pub mod set_source_power {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "set-source-power")]
    pub struct SetSourcePower { pub id:String, pub power:f64 }
    impl SetSourcePower { pub fn valid(&self) -> bool { valid_id(&self.id) && (0.01..=100.0).contains(&self.power) } }
    pub fn handle(payload: &SetSourcePower, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !payload.valid() { return Err(Fault::from("acoustic.invalid-source-power")); }
        let change = DslValue::object([("type".into(), DslValue::String("setSourcePower".into())), ("id".into(), DslValue::String(payload.id.clone())), ("power".into(), DslValue::json_number(payload.power))]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision:doc.snapshot.revision, change }]))
    }
}

pub mod set_source_directivity {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "set-source-directivity")]
    pub struct SetSourceDirectivity { pub id:String, pub heading:f64, pub directivity:String }
    impl SetSourceDirectivity {
        pub fn valid(&self) -> bool {
            valid_id(&self.id) && (-180.0..=180.0).contains(&self.heading)
                && super::super::wire::source_directivity(&self.directivity).is_some()
        }
    }
    pub fn handle(payload: &SetSourceDirectivity, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !payload.valid() { return Err(Fault::from("acoustic.invalid-source-directivity")); }
        let change = DslValue::object([
            ("type".into(), DslValue::String(SOURCE_DIRECTIVITY.into())),
            ("id".into(), DslValue::String(payload.id.clone())),
            ("heading".into(), DslValue::json_number(payload.heading)),
            ("directivity".into(), DslValue::String(payload.directivity.clone())),
        ]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision:doc.snapshot.revision, change }]))
    }
}

pub mod set_receiver_heading {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "set-receiver-heading")]
    pub struct SetReceiverHeading { pub id:String, pub heading:f64 }
    impl SetReceiverHeading { pub fn valid(&self) -> bool { valid_id(&self.id) && (-180.0..=180.0).contains(&self.heading) } }
    pub fn handle(payload: &SetReceiverHeading, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !payload.valid() { return Err(Fault::from("acoustic.invalid-receiver-heading")); }
        let change = DslValue::object([("type".into(), DslValue::String("setReceiverHeading".into())), ("id".into(), DslValue::String(payload.id.clone())), ("heading".into(), DslValue::json_number(payload.heading))]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision:doc.snapshot.revision, change }]))
    }
}

fn valid_position(x:f64, y:f64, z:f64) -> bool { [x,y,z].iter().all(|n| (0.0..=100.0).contains(n)) }
fn position_value(x:f64, y:f64, z:f64) -> DslValue { DslValue::object([("x".into(), DslValue::json_number(x)), ("y".into(), DslValue::json_number(y)), ("z".into(), DslValue::json_number(z))]) }

pub mod add_source {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "add-source")]
    pub struct AddSource { pub id:String, pub x:f64, pub y:f64, pub z:f64, pub power:f64 }
    impl AddSource { pub fn valid(&self) -> bool { valid_id(&self.id) && valid_position(self.x,self.y,self.z) && (0.01..=100.0).contains(&self.power) } }
    pub fn handle(payload: &AddSource, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !payload.valid() { return Err(Fault::from("acoustic.invalid-source")); }
        let source = DslValue::object([
            ("id".into(), DslValue::String(payload.id.clone())),
            ("position".into(), position_value(payload.x,payload.y,payload.z)),
            ("power".into(), DslValue::json_number(payload.power)),
            ("heading".into(), DslValue::json_number(0.0)),
            ("directivity".into(), DslValue::String("omni".into())),
        ]);
        let change = DslValue::object([("type".into(), DslValue::String("addSource".into())), ("source".into(), source)]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision:doc.snapshot.revision, change }]))
    }
}

pub mod add_receiver {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "add-receiver")]
    pub struct AddReceiver { pub id:String, pub x:f64, pub y:f64, pub z:f64, pub heading:f64 }
    impl AddReceiver { pub fn valid(&self) -> bool { valid_id(&self.id) && valid_position(self.x,self.y,self.z) && (-180.0..=180.0).contains(&self.heading) } }
    pub fn handle(payload: &AddReceiver, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !payload.valid() { return Err(Fault::from("acoustic.invalid-receiver")); }
        let receiver = DslValue::object([("id".into(), DslValue::String(payload.id.clone())), ("position".into(), position_value(payload.x,payload.y,payload.z)), ("heading".into(), DslValue::json_number(payload.heading))]);
        let change = DslValue::object([("type".into(), DslValue::String("addReceiver".into())), ("receiver".into(), receiver)]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision:doc.snapshot.revision, change }]))
    }
}

pub mod remove_source {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "remove-source")]
    pub struct RemoveSource { pub id:String }
    impl RemoveSource { pub fn valid(&self) -> bool { valid_id(&self.id) } }
    pub fn handle(payload: &RemoveSource, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !payload.valid() { return Err(Fault::from("acoustic.invalid-id")); }
        let change = DslValue::object([("type".into(), DslValue::String("removeSource".into())), ("id".into(), DslValue::String(payload.id.clone()))]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision:doc.snapshot.revision, change }]))
    }
}

pub mod remove_receiver {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "remove-receiver")]
    pub struct RemoveReceiver { pub id:String }
    impl RemoveReceiver { pub fn valid(&self) -> bool { valid_id(&self.id) } }
    pub fn handle(payload: &RemoveReceiver, doc: &ArtifactView<'_, AcousticSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> {
        if !payload.valid() { return Err(Fault::from("acoustic.invalid-id")); }
        let change = DslValue::object([("type".into(), DslValue::String("removeReceiver".into())), ("id".into(), DslValue::String(payload.id.clone()))]);
        Ok(Emit::mutations(vec![AcousticMutation { expected_revision:doc.snapshot.revision, change }]))
    }
}

pub mod set_specular_selection {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "set-specular-selection")]
    pub struct SetSpecularSelection { pub field:String, pub value:String }
    pub fn handle(_: &SetSpecularSelection, _: &ArtifactView<'_, AcousticSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<AcousticMutation, NoConfigMutation>, Fault> { Ok(Emit::default()) }
}

semio_plugin::app_commands! {
    pub enum AcousticCommand for AcousticSnapshot, AcousticMutation, NoConfig, NoConfigMutation {
        "setField" as "set-field" => set_field::SetField,
        "setSpecularSelection" as "set-specular-selection" => set_specular_selection::SetSpecularSelection,
        "setTemperature" as "set-temperature" => set_temperature::SetTemperature,
        "setAirAbsorption" as "set-air-absorption" => set_air_absorption::SetAirAbsorption,
        "setDimensions" as "set-dimensions" => set_dimensions::SetDimensions,
        "setAbsorption" as "set-absorption" => set_absorption::SetAbsorption,
        "moveSource" as "move-source" => move_source::MoveSource,
        "moveReceiver" as "move-receiver" => move_receiver::MoveReceiver,
        "setSourcePower" as "set-source-power" => set_source_power::SetSourcePower,
        "setSourceDirectivity" as "set-source-directivity" => set_source_directivity::SetSourceDirectivity,
        "setReceiverHeading" as "set-receiver-heading" => set_receiver_heading::SetReceiverHeading,
        "addSource" as "add-source" => add_source::AddSource,
        "removeSource" as "remove-source" => remove_source::RemoveSource,
        "addReceiver" as "add-receiver" => add_receiver::AddReceiver,
        "removeReceiver" as "remove-receiver" => remove_receiver::RemoveReceiver,
    }
}

#[derive(Default)]
pub struct AcousticEditor;

fn extent(command: &AcousticCommand, _snapshot: &AcousticSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    match command { AcousticCommand::SetField(value) if value.group.len() <= 64 && value.field.len() <= 64 && value.value.len() <= 128 && value.id.len() <= 512 => Some(1), AcousticCommand::SetSpecularSelection(value) if specular_config::SpecularSelection::default().changed(&value.field, &value.value).is_some() => Some(1), AcousticCommand::SetTemperature(value) if (-20.0..=50.0).contains(&value.temperature) => Some(1), AcousticCommand::SetAirAbsorption(value) if value.valid() => Some(1), AcousticCommand::SetDimensions(value) if value.valid() => Some(1), AcousticCommand::SetAbsorption(value) if value.valid() => Some(1), AcousticCommand::MoveSource(value) if value.valid() => Some(1), AcousticCommand::MoveReceiver(value) if value.valid() => Some(1), AcousticCommand::SetSourcePower(value) if value.valid() => Some(1), AcousticCommand::SetSourceDirectivity(value) if value.valid() => Some(1), AcousticCommand::SetReceiverHeading(value) if value.valid() => Some(1), AcousticCommand::AddSource(value) if value.valid() => Some(1), AcousticCommand::RemoveSource(value) if value.valid() => Some(1), AcousticCommand::AddReceiver(value) if value.valid() => Some(1), AcousticCommand::RemoveReceiver(value) if value.valid() => Some(1), _ => None }
}
fn selection_mutation(command: &AcousticCommand, window: Option<&semio_plugin::WindowConfigSnapshot>, view: Option<&ViewModel>) -> Result<Option<semio_plugin::WindowConfigMutation>, Fault> {
    let AcousticCommand::SetSpecularSelection(value) = command else { return Ok(None); };
    let view = view.ok_or_else(|| Fault::from("acoustic.specular-window-required"))?;
    let selection = specular_config::from_snapshot(window).selection.changed(&value.field, &value.value)
        .ok_or_else(|| Fault::from("acoustic.invalid-specular-selection"))?;
    specular_config::addressed(view, selection).map(Some)
}
fn reduce(command: &AcousticCommand, snapshot: &AcousticSnapshot, config: &NoConfig, history: &HistoryView, _interaction: &protocol::InteractionState, _hover: &semio_plugin::app::InteractionHoverState, context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<AcousticEditor>>>, operation: &AppOperationContext) -> Result<Emit<AcousticMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    let window = context.and_then(|context| context.window_config.as_ref());
    let view = context.and_then(|context| context.view_state.as_deref());
    let mut emit = command.dispatch(&ArtifactView::with_operation(snapshot, history, operation.clone()), &ConfigView { snapshot:config, window })?;
    if let Some(mutation) = selection_mutation(command, window, view)? { emit.window_config_mutations.push(mutation); }
    Ok(emit)
}
pub struct AcousticCommandJobFactory { keys: Vec<ToolFactoryKey> }
impl AcousticCommandJobFactory {
    fn new(controller: &str) -> Self { Self { keys: [FIELD, SET_SPECULAR, TOOL, AIR, DIMENSIONS, ABSORPTION, MOVE_SOURCE, MOVE_RECEIVER, SOURCE_POWER, SOURCE_DIRECTIVITY, RECEIVER_HEADING, ADD_SOURCE, REMOVE_SOURCE, ADD_RECEIVER, REMOVE_RECEIVER].into_iter().map(|tool| ToolFactoryKey::new(controller, tool)).collect() } }
}
impl ToolJobFactory for AcousticCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<AcousticEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<AcousticEditor>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { "acoustic.room.tool-command.v1" }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { ToolExecutionContract::bounded_first_step(4096, 32, 32, 16384, 7500) }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: 4096, checkpoint_resume: false);
}
impl semio_plugin::ArtifactOwnedToolJobFactory for AcousticCommandJobFactory {
    type Owner = EditorApp<AcousticEditor>;
    const TOOL_IDS: &'static [&'static str] = &[FIELD, SET_SPECULAR, TOOL, AIR, DIMENSIONS, ABSORPTION, MOVE_SOURCE, MOVE_RECEIVER, SOURCE_POWER, SOURCE_DIRECTIVITY, RECEIVER_HEADING, ADD_SOURCE, REMOVE_SOURCE, ADD_RECEIVER, REMOVE_RECEIVER];
    const DOCUMENT_SCHEMA: &'static str = SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id:FIELD, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:SET_SPECULAR, lanes:&[ArtifactToolPublicationLane::WindowConfig] }, ArtifactToolPublicationContract { tool_id:TOOL, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:AIR, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:DIMENSIONS, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:ABSORPTION, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:MOVE_SOURCE, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:MOVE_RECEIVER, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:SOURCE_POWER, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:SOURCE_DIRECTIVITY, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:RECEIVER_HEADING, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:ADD_SOURCE, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:REMOVE_SOURCE, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:ADD_RECEIVER, lanes:&[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id:REMOVE_RECEIVER, lanes:&[ArtifactToolPublicationLane::Artifact] }];
}

impl ArtifactEditor for AcousticEditor {
    type Snapshot = AcousticSnapshot;
    type Mutation = AcousticMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = AcousticCommand;
    const DIALECT: Dialect = DIALECT;
    const DOCUMENT_SCHEMA: &'static str = SCHEMA;

    fn build_tool_run_job(request: semio_plugin::ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
        if request.tool_id != specular_table::TOOL_ID || request.purpose != semio_plugin::ToolRunJobPurpose::Run { return Ok(None); }
        let default = specular_config::SpecularSelection::default();
        let selection = request.window_config.as_ref().and_then(|window| window.get::<specular_config::SpecularWindowConfigOwner>()).map(|config| &config.selection).unwrap_or(&default);
        let seed = specular_custody::SpecularSeed::from_snapshot(&request.snapshot, selection).map_err(|error| Fault::from(error.to_string()))?;
        Ok(Some(Box::new(specular_job::SpecularJob::new(request.identity, seed))))
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<specular_config::SpecularWindowConfigOwner>()
    }

    fn retained_typed_window_config_target<'a>(verb: &str, _: &'a Self::Command, view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        if verb != SET_SPECULAR { return Ok(None); }
        let view = view.ok_or_else(|| Fault::from("acoustic.specular-window-required"))?;
        Ok(Some((specular_config::target(view)?, specular_table::KEY)))
    }

    fn owned_mutation_batch_birth_bytes() -> Option<usize> { Some(protocol::MemberStoreOwnedBatch::scaffold_byte_demand::<Self::Mutation>()) }
    fn admit_owned_mutation_batch(values: &mut Option<Vec<Self::Mutation>>, grant: RetainedCloneGrant) -> Result<Option<(protocol::MemberStoreOwnedBatch, RetainedCloneProgress)>, ValueError> { protocol::MemberStoreOwnedBatch::admit(values, grant) }
    fn parent_replay_probe_factory() -> Option<protocol::ParentReplayProbeFactory<Self::Snapshot, Self::Mutation>> { Some(protocol::ParentReplayProbeFactory::native()) }
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::from(error.to_string()))
    }
    fn child_restore_projection_paid_demand() -> Option<semio_framework_value::RetirementDemand> { Some(semio_plugin::child_projection_paid_demand()) }
    fn child_restore_row_scoped<'a>(snapshot: &'a Self::Snapshot, index: usize, frame: &mut semio_framework_composition_admission::ChildRestoreProjection<'a>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_composition_admission::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        semio_plugin::child_row_from_snapshot_scoped_paid(snapshot, index, frame, effect, progress)
    }
    fn child_restore_row_paged<'a>(snapshot: &'a Self::Snapshot, index: usize, frame: &mut semio_framework_composition_admission::PagedChildRestoreProjection<'a>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_composition_admission::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        semio_plugin::child_row_from_snapshot_paged_paid(snapshot, index, frame, effect, progress)
    }
    fn owned_child_projection_paid_demand() -> Option<semio_framework_value::RetirementDemand> { Some(semio_plugin::owned_child_projection_paid_demand()) }
    fn child_restore_row_owned_paged<'a>(snapshot: &'a Self::Snapshot, index: usize, frame: &mut semio_framework_composition_admission::OwnedPagedChildRestoreProjection, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_composition_admission::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        semio_plugin::child_row_from_snapshot_owned_paged_paid(snapshot, index, frame, effect, progress)
    }
    fn child_restore_projection_paid<'a>(snapshot: &'a Self::Snapshot, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<semio_framework_composition_admission::ChildRestoreProjection<'a>>, semio_framework_value::ValueError> {
        semio_plugin::child_projection_from_snapshot_paid(snapshot, effect, progress)
    }

    fn reference_birth() -> Option<fn() -> Result<Self::Snapshot, Fault>> { Some(|| Ok(AcousticSnapshot::default())) }
    fn build_artifact_store_one_item_preparation_factory() -> Option<Arc<dyn protocol::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(protocol::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }
    fn document_store_owners_source_demands() -> Result<RetirementDemand, ValueError> { semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>() }
    fn build_document_store_owners(grant: RetainedCloneGrant) -> Option<Result<(protocol::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, RetainedCloneProgress), protocol::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = protocol::os_store::ArtifactOperationWire::semantic::<Self::Snapshot>().with_batch_digest().with_original_encoded_binary_receiving().with_original_target(protocol::os_store::whole_document_target::<Self::Mutation>);
            (owners, progress)
        }))
    }
    fn build_document_store_disposer() -> ArtifactDisposal<protocol::ArtifactStore<Self::Snapshot, Self::Mutation>> { Some(Box::new(semio_plugin::ArtifactDocumentStoreDisposer::<Self::Snapshot, Self::Mutation>::new())) }
    fn build_config_store_disposer() -> ArtifactDisposal<protocol::ConfigStore<Self::Config, Self::ConfigMutation>> { Some(semio_plugin::no_config_store_disposer()) }
    fn build_draft_store_disposer() -> ArtifactDisposal<protocol::DraftStore<Self::Draft, Self::DraftMutation>> { Some(semio_plugin::no_draft_store_disposer()) }
    fn build_presence_local_root_retirement_factory() -> Option<Arc<dyn protocol::SnapshotRetirementFactory<Self::Presence>>> { Some(semio_plugin::no_presence_local_root_retirement_factory()) }
    fn build_presence_peer_retirement_factory() -> Option<Arc<dyn protocol::SnapshotRetirementFactory<Self::Presence>>> { Some(semio_plugin::no_presence_peer_retirement_factory()) }
    fn build_presence_store_disposer() -> ArtifactDisposal<protocol::PresenceStore<Self::Presence, Self::PresenceMutation>> { Some(semio_plugin::no_presence_store_disposer()) }
    fn build_transient_local_root_retirement_factory() -> Option<Arc<dyn protocol::SnapshotRetirementFactory<Self::Transient>>> { Some(semio_plugin::no_transient_local_root_retirement_factory()) }
    fn build_transient_store_disposer() -> ArtifactDisposal<protocol::TransientStore<Self::Transient, Self::TransientMutation>> { Some(semio_plugin::no_transient_store_disposer()) }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<AcousticEditor>,
        owner_file: "🌎️hub/🧩️compositions/🔊️acoustic/🧩️component/🖥️room-editor.rs",
        controller: "s.acoustic.room@1/*#editor",
        artifact_schema: "acoustic.room",
        factory: "AcousticCommandJobFactory",
        factory_type: AcousticCommandJobFactory,
        tools: { "setField" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "setTemperature" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "setAirAbsorption" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "setDimensions" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "setAbsorption" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "moveSource" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "moveReceiver" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "setSourcePower" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "setSourceDirectivity" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "setReceiverHeading" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "addSource" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "removeSource" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "addReceiver" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), "removeReceiver" => ToolExecutionContract::bounded_first_step(4096,32,32,16384,7500), }
    }
    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Self::Command>> {
        Some(&semio_plugin::OriginalActionCommandBridge(Self::command_from_action, |_| 4096))
    }
    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(AcousticCommandJobFactory::new(&controller))?;
        registry.register(super::room_playback::PlaybackFactory::<EditorApp<Self>>::new(&controller))
    }
    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction: &mut semio_plugin::__job::OriginalConstructionAdmission, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "Acoustic command request is absent"))?;
        let tool = original.command.command_id();
        if ![FIELD, SET_SPECULAR, TOOL, AIR, DIMENSIONS, ABSORPTION, MOVE_SOURCE, MOVE_RECEIVER, SOURCE_POWER, SOURCE_DIRECTIVITY, RECEIVER_HEADING, ADD_SOURCE, REMOVE_SOURCE, ADD_RECEIVER, REMOVE_RECEIVER].contains(&original.tool_id.as_str()) { return Ok(false); }
        if original.tool_id != tool || extent(&original.command, &original.snapshot, &original.interaction_state).is_none() {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Invalid Acoustic room command").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, AcousticCommand::command_id, 4096, 1, false, |_| BoundedArtifactCommandWork::new(tool, reduce, extent))
    }
    fn command_id(command: &Self::Command) -> &'static str { command.command_id() }
    fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(error) = original_fault.take() { return Err(error); }
        let number = |key| {
            let value = args.as_ref().and_then(|args| {
                if args.get("field").and_then(DslValue::as_str) == Some(key) { args.get("value") } else { args.get(key) }
            });
            value.and_then(|value| value.as_f64().or_else(|| value.as_str().and_then(|text| text.parse::<f64>().ok())))
                .filter(|number| number.is_finite()).ok_or_else(|| Fault::from("acoustic.number-required"))
        };
        match action {
            FIELD => {
                let text = |key| args.as_ref().and_then(|v| v.get(key)).and_then(DslValue::as_str).map(str::to_owned);
                Ok(AcousticCommand::SetField(set_field::SetField { group:text("group").ok_or_else(|| Fault::from("acoustic.group-required"))?, field:text("field").ok_or_else(|| Fault::from("acoustic.field-required"))?, value:args.as_ref().and_then(|v| v.get("value")).and_then(|v| v.as_str().map(str::to_owned).or_else(|| v.as_f64().filter(|n| n.is_finite()).map(|n| n.to_string()))).ok_or_else(|| Fault::from("acoustic.value-required"))?, id:text("id").unwrap_or_default() }))
            }
            SET_SPECULAR => {
                let field = args.as_ref().and_then(|v| v.get("field")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("acoustic.specular-field-required"))?.to_owned();
                let value = args.as_ref().and_then(|v| v.get("value")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("acoustic.specular-value-required"))?.to_owned();
                if specular_config::SpecularSelection::default().changed(&field, &value).is_none() { return Err(Fault::from("acoustic.invalid-specular-selection")); }
                Ok(AcousticCommand::SetSpecularSelection(set_specular_selection::SetSpecularSelection { field, value }))
            }
            TOOL => { let temperature = number("temperature")?; if !(-20.0..=50.0).contains(&temperature) { return Err(Fault::from("acoustic.invalid-temperature")); } Ok(AcousticCommand::SetTemperature(set_temperature::SetTemperature { temperature })) }
            AIR => {
                let enabled = args.as_ref().and_then(|args| {
                    let value = if args.get("field").and_then(DslValue::as_str) == Some("airAbsorption") { args.get("value") } else { args.get("airAbsorption") }?;
                    match value { DslValue::Bool(value) => Some(*value), DslValue::String(value) if value == "true" => Some(true), DslValue::String(value) if value == "false" => Some(false), _ => None }
                }).ok_or_else(|| Fault::from("acoustic.air-absorption-flag-required"))?;
                let value = set_air_absorption::SetAirAbsorption { relative_humidity:number("relativeHumidity")?, air_absorption:enabled };
                if !value.valid() { return Err(Fault::from("acoustic.invalid-relative-humidity")); }
                Ok(AcousticCommand::SetAirAbsorption(value))
            }
            DIMENSIONS => { let value = set_dimensions::SetDimensions { width:number("width")?, depth:number("depth")?, height:number("height")? }; if !value.valid() { return Err(Fault::from("acoustic.invalid-dimensions")); } Ok(AcousticCommand::SetDimensions(value)) }
            ABSORPTION => { let boundary = args.as_ref().and_then(|value| value.get("boundary")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("acoustic.boundary-required"))?.to_owned(); let value = set_absorption::SetAbsorption { boundary, hz125:number("hz125")?, hz250:number("hz250")?, hz500:number("hz500")?, hz1000:number("hz1000")?, hz2000:number("hz2000")?, hz4000:number("hz4000")? }; if !value.valid() { return Err(Fault::from("acoustic.invalid-absorption")); } Ok(AcousticCommand::SetAbsorption(value)) }
            MOVE_SOURCE => { let id = args.as_ref().and_then(|v| v.get("id")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("acoustic.id-required"))?.to_owned(); let value = move_source::MoveSource { id, x:number("x")?, y:number("y")?, z:number("z")? }; if !value.valid() { return Err(Fault::from("acoustic.invalid-position")); } Ok(AcousticCommand::MoveSource(value)) }
            MOVE_RECEIVER => { let id = args.as_ref().and_then(|v| v.get("id")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("acoustic.id-required"))?.to_owned(); let value = move_receiver::MoveReceiver { id, x:number("x")?, y:number("y")?, z:number("z")? }; if !value.valid() { return Err(Fault::from("acoustic.invalid-position")); } Ok(AcousticCommand::MoveReceiver(value)) }
            SOURCE_POWER => { let id = args.as_ref().and_then(|v| v.get("id")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("acoustic.id-required"))?.to_owned(); let value = set_source_power::SetSourcePower { id, power:number("power")? }; if !value.valid() { return Err(Fault::from("acoustic.invalid-source-power")); } Ok(AcousticCommand::SetSourcePower(value)) }
            SOURCE_DIRECTIVITY => {
                let field = |key| args.as_ref().and_then(|v| v.get(key)).and_then(DslValue::as_str).map(str::to_owned);
                let id = field("id").ok_or_else(|| Fault::from("acoustic.id-required"))?;
                let directivity = if field("field").as_deref() == Some("directivity") { field("value") } else { field("directivity") }.ok_or_else(|| Fault::from("acoustic.directivity-required"))?;
                let value = set_source_directivity::SetSourceDirectivity { id, heading:number("heading")?, directivity };
                if !value.valid() { return Err(Fault::from("acoustic.invalid-source-directivity")); }
                Ok(AcousticCommand::SetSourceDirectivity(value))
            }
            RECEIVER_HEADING => { let id = args.as_ref().and_then(|v| v.get("id")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("acoustic.id-required"))?.to_owned(); let value = set_receiver_heading::SetReceiverHeading { id, heading:number("heading")? }; if !value.valid() { return Err(Fault::from("acoustic.invalid-receiver-heading")); } Ok(AcousticCommand::SetReceiverHeading(value)) }
            ADD_SOURCE => { let id = args.as_ref().and_then(|v| v.get("id")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("acoustic.id-required"))?.to_owned(); let value = add_source::AddSource { id, x:number("x")?, y:number("y")?, z:number("z")?, power:number("power")? }; if !value.valid() { return Err(Fault::from("acoustic.invalid-source")); } Ok(AcousticCommand::AddSource(value)) }
            REMOVE_SOURCE => { let id = args.as_ref().and_then(|v| v.get("id")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("acoustic.id-required"))?.to_owned(); let value = remove_source::RemoveSource { id }; if !value.valid() { return Err(Fault::from("acoustic.invalid-id")); } Ok(AcousticCommand::RemoveSource(value)) }
            ADD_RECEIVER => { let id = args.as_ref().and_then(|v| v.get("id")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("acoustic.id-required"))?.to_owned(); let value = add_receiver::AddReceiver { id, x:number("x")?, y:number("y")?, z:number("z")?, heading:number("heading")? }; if !value.valid() { return Err(Fault::from("acoustic.invalid-receiver")); } Ok(AcousticCommand::AddReceiver(value)) }
            REMOVE_RECEIVER => { let id = args.as_ref().and_then(|v| v.get("id")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("acoustic.id-required"))?.to_owned(); let value = remove_receiver::RemoveReceiver { id }; if !value.valid() { return Err(Fault::from("acoustic.invalid-id")); } Ok(AcousticCommand::RemoveReceiver(value)) }
            _ => Err(Fault::from("acoustic.unsupported-command")),
        }
    }
    fn handle(command: &Self::Command, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, _interaction: &InteractionView<'_>, view: Option<&ViewModel>, _draft: &DraftView<'_, Self::Draft>, _engines: &EngineHandles) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> { let mut emit = command.dispatch(doc, cfg)?; if let Some(mutation) = selection_mutation(command, cfg.window, view)? { emit.window_config_mutations.push(mutation); } Ok(emit) }
    fn io() -> Option<semio_plugin::AppIo> {
        Some(super::room_playback::app_io())
    }

    fn build_media_export_job(
        request: &mut Option<semio_plugin::ArtifactMediaExportJobRequest<EditorApp<Self>>>,
        body: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>,
        construction: &mut semio_plugin::MediaConstruction,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_s_artifact_stdio_contract::media_export::{PLAYBACK_PORT_ID, PLAYBACK_TOOL_ID};
        if request.as_ref().is_some_and(|source| source.port != PLAYBACK_PORT_ID || source.tool_id != PLAYBACK_TOOL_ID) {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "Acoustic playback requires its published output port").into());
        }
        super::room_playback::PlaybackJob::admit_original(request, body, construction, cx)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view: &ViewModel) -> UiAssemblyResult<ComponentTree> {
        if body_key == specular_table::KEY {
            return specular_table::render_current(doc, cfg, view).map(semio_plugin::built_to_component_tree);
        }
        if body_key == MediaWindowKit::KIND_ID {
            return super::room_playback::render(doc, view.locale).map(semio_plugin::built_to_component_tree);
        }
        if body_key == TableWindowKit::KIND_ID {
            return Ok(semio_plugin::built_to_component_tree(render_room_decay(doc.snapshot, view.locale)?));
        }
        if body_key == super::room_modes::WINDOW_KEY {
            let room = doc.snapshot.scene.get("room").and_then(|value| super::wire::decode_room(value).ok());
            let node = match room {
                Some(room) => super::room_modes::render(&room, view.locale)?,
                None => semio_plugin::app::TextWindowKit::render(&semio_plugin::app::TextView {
                    text: semio_plugin::surface_name(view.locale, "Room modes unavailable", "Raummoden nicht verfügbar").into(),
                    language: None,
                }, view.locale)?,
            };
            return Ok(semio_plugin::built_to_component_tree(node));
        }
        if body_key == super::room_preview::KEY {
            let node = match super::wire::decode_scene(&doc.snapshot.scene) {
                Ok(room) => super::room_preview::render(&room, view.locale)?,
                Err(_) => semio_plugin::app::TextWindowKit::render(&semio_plugin::app::TextView {
                    text: semio_plugin::surface_name(view.locale, "Room preview unavailable", "Raumvorschau nicht verfügbar").into(),
                    language: None,
                }, view.locale)?,
            };
            return Ok(semio_plugin::built_to_component_tree(node));
        }
        for (collection, keys) in [("sources", &room_controls::SOURCE_KEYS[..]), ("receivers", &room_controls::RECEIVER_KEYS[..])] {
            if let Some(page) = keys.iter().position(|key| *key == body_key) {
                return room_controls::render_points(&doc.snapshot.scene, view.locale, collection, page).map(semio_plugin::built_to_component_tree);
            }
        }
        room_controls::render_room(&doc.snapshot.scene, view.locale).map(semio_plugin::built_to_component_tree)
    }
}

fn render_room_decay(doc: &AcousticSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let rows = super::wire::decode_scene(&doc.scene).ok()
        .and_then(|scene| semio_acoustic_simulation::room_acoustics(&scene.room).ok())
        .map_or_else(Vec::new, |room| {
            let number = |value: Option<f64>, decimals: usize| value.map_or_else(|| "—".into(), |value| {
                let display = format!("{value:.decimals$}");
                match locale {
                    Locale::En => display,
                    Locale::De => display.replace('.', ","),
                }
            });
            room.bands.iter().map(|band| vec![
                band.frequency.to_string(), number(band.rt60,3), number(band.eyring_rt60,3),
                number(Some(band.air_attenuation_db_per_meter),6),
            ]).collect()
        });
    TableWindowKit::render(&TableView {
        columns: vec![
            semio_plugin::surface_name(locale, "Frequency (Hz)", "Frequenz (Hz)").into(),
            "Sabine RT60 (s)".into(),
            "Eyring RT60 (s)".into(),
            semio_plugin::surface_name(locale, "Air absorption (dB/m)", "Luftabsorption (dB/m)").into(),
        ],
        rows,
    }, locale)
}

/// 🪟️ The declared Acoustic room surface and its typed room editing controls.
pub fn definition() -> AppDefinition {
    use semio_plugin::app::TextWindowKit;
    let kind = ArtifactKindSpec { id:KIND.into(), label:LocalizedLabel::native("Acoustic Room", "Akustikraum"), source_format:SCHEMA.into(), component_kind:"acoustic".into(), dimension:"data".into(), media_capability:OsMediaCapability::MeshOnly, media_type:MediaType{class:MediaClass::Data,form:MediaForm::Value}, schema:SCHEMA.into(), export_formats:vec![], import_formats:vec![], export_stdio_kinds:vec![], import_stdio_kinds:vec![] };
    Editor::builder(DIALECT)
        .document(["semio", "acoustic"])
        .artifact_kind(kind)
        .icon_id("acoustic")
        .mode_def(ModeDefinition { id:"edit".into(), label:LocalizedLabel::native("Edit", "Bearbeiten"), icon_id:"pencil".into(), tools:vec![], layout_id:None, commands:vec![] })
        .default_mode_id("edit")
        .window_kind_def(WindowKindDefinition { label:LocalizedLabel::native("Room", "Raum"), ..TextWindowKit::window_kind() })
        .window_kind_def(WindowKindDefinition { id:room_controls::SOURCE_KEYS[0].into(), body_key:room_controls::SOURCE_KEYS[0].into(), label:LocalizedLabel::native("Sources", "Quellen"), ..TextWindowKit::window_kind() })
        .window_kind_def(WindowKindDefinition { id:room_controls::SOURCE_KEYS[1].into(), body_key:room_controls::SOURCE_KEYS[1].into(), label:LocalizedLabel::native("More sources", "Weitere Quellen"), ..TextWindowKit::window_kind() })
        .window_kind_def(WindowKindDefinition { id:room_controls::RECEIVER_KEYS[0].into(), body_key:room_controls::RECEIVER_KEYS[0].into(), label:LocalizedLabel::native("Listeners", "Hörpositionen"), ..TextWindowKit::window_kind() })
        .window_kind_def(super::room_preview::definition())
        .window_kind_def(WindowKindDefinition { label: LocalizedLabel::native("Room decay", "Nachhall"), ..TableWindowKit::window_kind() })
        .window_kind_def(super::room_modes::definition())
        .window_kind_def(WindowKindDefinition { label: LocalizedLabel::native("Acoustic impulse preview", "Akustische Impulsvorschau"), ..MediaWindowKit::window_kind() })
        .default_layout(create_stack_layout(&[
            super::room_preview::KEY.into(), BODY.into(), room_controls::SOURCE_KEYS[0].into(), room_controls::RECEIVER_KEYS[0].into(), TableWindowKit::KIND_ID.into(),
            super::room_modes::WINDOW_KEY.into(), MediaWindowKit::KIND_ID.into(),
        ], None))
        .app_command(FIELD, LocalizedLabel::native("Edit Room Field", "Raumfeld bearbeiten"), "room", ActionKind::Mutation)
        .command_args(FIELD, vec![
            ActionArgDef::text("group", LocalizedLabel::native("Property group", "Eigenschaftsgruppe")).required(),
            ActionArgDef::text("field", LocalizedLabel::native("Field", "Feld")).required(),
            ActionArgDef::text("value", LocalizedLabel::native("Value", "Wert")).required(),
            ActionArgDef::text("id", LocalizedLabel::native("Point or boundary ID", "Punkt- oder Grenzflächen-ID")),
        ])
        .action_interactive_job(FIELD, InteractiveJobClassification::Migrated)
        .app_command(TOOL, LocalizedLabel::native("Set Air Temperature", "Lufttemperatur festlegen"), "room", ActionKind::Mutation)
        .command_args(TOOL, vec![ActionArgDef::number("temperature", LocalizedLabel::native("Air temperature (°C)", "Lufttemperatur (°C)")).required().default_value(&20.0)])
        .app_command(AIR, LocalizedLabel::native("Set Air Absorption", "Luftabsorption einstellen"), "room", ActionKind::Mutation)
        .command_args(AIR, vec![
            ActionArgDef::slider("relativeHumidity", LocalizedLabel::native("Relative humidity (%)", "Relative Luftfeuchtigkeit (%)"), 10.0, 100.0).required().default_value(&50.0),
            ActionArgDef::toggle("airAbsorption", LocalizedLabel::native("Air absorption", "Luftabsorption")).required().default_value(&false),
        ])
        .app_command(DIMENSIONS, LocalizedLabel::native("Set Room Dimensions", "Raummaße festlegen"), "room", ActionKind::Mutation)
        .command_args(DIMENSIONS, vec![ActionArgDef::number("width", LocalizedLabel::native("Width (m)", "Breite (m)")).required(), ActionArgDef::number("depth", LocalizedLabel::native("Depth (m)", "Tiefe (m)")).required(), ActionArgDef::number("height", LocalizedLabel::native("Height (m)", "Höhe (m)")).required()])
        .app_command(ABSORPTION, LocalizedLabel::native("Set Boundary Absorption", "Grenzflächenabsorption festlegen"), "room", ActionKind::Mutation)
        .command_args(ABSORPTION, vec![ActionArgDef::text("boundary", LocalizedLabel::native("Boundary", "Grenzfläche")).required(), ActionArgDef::number("hz125", LocalizedLabel::native("125 Hz", "125 Hz")).required(), ActionArgDef::number("hz250", LocalizedLabel::native("250 Hz", "250 Hz")).required(), ActionArgDef::number("hz500", LocalizedLabel::native("500 Hz", "500 Hz")).required(), ActionArgDef::number("hz1000", LocalizedLabel::native("1000 Hz", "1000 Hz")).required(), ActionArgDef::number("hz2000", LocalizedLabel::native("2000 Hz", "2000 Hz")).required(), ActionArgDef::number("hz4000", LocalizedLabel::native("4000 Hz", "4000 Hz")).required()])
        .app_command(MOVE_SOURCE, LocalizedLabel::native("Move Source", "Quelle verschieben"), "room", ActionKind::Mutation)
        .command_args(MOVE_SOURCE, vec![ActionArgDef::text("id", LocalizedLabel::native("Source ID", "Quellen-ID")).required(), ActionArgDef::number("x", LocalizedLabel::native("X (m)", "X (m)")).required(), ActionArgDef::number("y", LocalizedLabel::native("Y (m)", "Y (m)")).required(), ActionArgDef::number("z", LocalizedLabel::native("Z (m)", "Z (m)")).required()])
        .app_command(MOVE_RECEIVER, LocalizedLabel::native("Move Listener", "Hörposition verschieben"), "room", ActionKind::Mutation)
        .command_args(MOVE_RECEIVER, vec![ActionArgDef::text("id", LocalizedLabel::native("Listener ID", "Hörer-ID")).required(), ActionArgDef::number("x", LocalizedLabel::native("X (m)", "X (m)")).required(), ActionArgDef::number("y", LocalizedLabel::native("Y (m)", "Y (m)")).required(), ActionArgDef::number("z", LocalizedLabel::native("Z (m)", "Z (m)")).required()])
        .app_command(SOURCE_POWER, LocalizedLabel::native("Set Source Power", "Quellenleistung festlegen"), "room", ActionKind::Mutation)
        .command_args(SOURCE_POWER, vec![ActionArgDef::text("id", LocalizedLabel::native("Source ID", "Quellen-ID")).required(), ActionArgDef::number("power", LocalizedLabel::native("Relative power", "Relative Leistung")).required()])
        .app_command(SOURCE_DIRECTIVITY, LocalizedLabel::native("Set Source Directivity", "Quellenausrichtung festlegen"), "room", ActionKind::Mutation)
        .command_args(SOURCE_DIRECTIVITY, vec![
            ActionArgDef::text("id", LocalizedLabel::native("Source ID", "Quellen-ID")).required(),
            ActionArgDef::number("heading", LocalizedLabel::native("Source heading (°)", "Quellenrichtung (°)")).required(),
            ActionArgDef::text("directivity", LocalizedLabel::native("omni or cardioid", "omni oder cardioid")).required(),
        ])
        .app_command(RECEIVER_HEADING, LocalizedLabel::native("Set Listener Heading", "Hörerausrichtung festlegen"), "room", ActionKind::Mutation)
        .command_args(RECEIVER_HEADING, vec![ActionArgDef::text("id", LocalizedLabel::native("Listener ID", "Hörer-ID")).required(), ActionArgDef::number("heading", LocalizedLabel::native("Heading (degrees)", "Ausrichtung (Grad)")).required()])
        .app_command(ADD_SOURCE, LocalizedLabel::native("Add Source", "Quelle hinzufügen"), "room", ActionKind::Mutation)
        .command_args(ADD_SOURCE, vec![ActionArgDef::text("id", LocalizedLabel::native("Source ID", "Quellen-ID")).required(), ActionArgDef::number("x", LocalizedLabel::native("X (m)", "X (m)")).required(), ActionArgDef::number("y", LocalizedLabel::native("Y (m)", "Y (m)")).required(), ActionArgDef::number("z", LocalizedLabel::native("Z (m)", "Z (m)")).required(), ActionArgDef::number("power", LocalizedLabel::native("Relative power", "Relative Leistung")).required()])
        .app_command(REMOVE_SOURCE, LocalizedLabel::native("Remove Source", "Quelle entfernen"), "room", ActionKind::Mutation)
        .command_args(REMOVE_SOURCE, vec![ActionArgDef::text("id", LocalizedLabel::native("Source ID", "Quellen-ID")).required()])
        .app_command(ADD_RECEIVER, LocalizedLabel::native("Add Listener", "Hörer hinzufügen"), "room", ActionKind::Mutation)
        .command_args(ADD_RECEIVER, vec![ActionArgDef::text("id", LocalizedLabel::native("Listener ID", "Hörer-ID")).required(), ActionArgDef::number("x", LocalizedLabel::native("X (m)", "X (m)")).required(), ActionArgDef::number("y", LocalizedLabel::native("Y (m)", "Y (m)")).required(), ActionArgDef::number("z", LocalizedLabel::native("Z (m)", "Z (m)")).required(), ActionArgDef::number("heading", LocalizedLabel::native("Heading (degrees)", "Ausrichtung (Grad)")).required()])
        .app_command(REMOVE_RECEIVER, LocalizedLabel::native("Remove Listener", "Hörer entfernen"), "room", ActionKind::Mutation)
        .command_args(REMOVE_RECEIVER, vec![ActionArgDef::text("id", LocalizedLabel::native("Listener ID", "Hörer-ID")).required()])
        .action_interactive_job(ADD_SOURCE, InteractiveJobClassification::Migrated)
        .action_interactive_job(REMOVE_SOURCE, InteractiveJobClassification::Migrated)
        .action_interactive_job(ADD_RECEIVER, InteractiveJobClassification::Migrated)
        .action_interactive_job(REMOVE_RECEIVER, InteractiveJobClassification::Migrated)
        .action_interactive_job(RECEIVER_HEADING, InteractiveJobClassification::Migrated)
        .action_interactive_job(MOVE_SOURCE, InteractiveJobClassification::Migrated)
        .action_interactive_job(MOVE_RECEIVER, InteractiveJobClassification::Migrated)
        .action_interactive_job(SOURCE_POWER, InteractiveJobClassification::Migrated)
        .action_interactive_job(SOURCE_DIRECTIVITY, InteractiveJobClassification::Migrated)
        .action_interactive_job(AIR, InteractiveJobClassification::Migrated)
        .action_interactive_job(DIMENSIONS, InteractiveJobClassification::Migrated)
        .action_interactive_job(ABSORPTION, InteractiveJobClassification::Migrated)
        .action_interactive_job(TOOL, InteractiveJobClassification::Migrated)
        .build_definition()
}

type AcousticMembers = <AcousticEditor as ArtifactEditor>::Members;

pub struct AcousticDocumentCatalog;
impl protocol::os_store::document_store_owners::DocumentStoreOwnerProducer<AcousticSnapshot, AcousticMutation> for AcousticDocumentCatalog {
    fn source_demands() -> Result<RetirementDemand, ValueError> { semio_plugin::cold_replay_document_store_owners_source_demands::<AcousticSnapshot, AcousticMutation>() }
    fn admit_sources(grant: RetainedCloneGrant) -> Result<(protocol::os_store::document_store_owners::DocumentStoreOwners<AcousticSnapshot, AcousticMutation>, RetainedCloneProgress), protocol::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<AcousticSnapshot, AcousticMutation>> {
        semio_plugin::cold_replay_document_store_owners::<AcousticSnapshot, AcousticMutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = protocol::os_store::ArtifactOperationWire::semantic::<AcousticSnapshot>().with_batch_digest().with_original_encoded_binary_receiving().with_original_target(protocol::os_store::whole_document_target::<AcousticMutation>);
            (owners, progress)
        })
    }
}

pub struct AcousticDocumentGenesis;
impl semio_plugin_store_lifecycle::original_store_genesis::OriginalFixedStoreInitial for AcousticDocumentGenesis {
    type State = AcousticSnapshot;
    fn initial_state_demands() -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand { copy_bytes:65536, capacity_bytes:65536, depth:16, ..Default::default() })
    }
    fn initial_state(grant: RetainedCloneGrant) -> Result<(Self::State, RetainedCloneProgress), ValueError> {
        let demand = Self::initial_state_demands()?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Acoustic initial room requires its retained grant"));
        }
        let state = AcousticSnapshot::default();
        fn capacity(value: &DslValue) -> usize {
            match value {
                DslValue::String(text) => text.capacity(),
                DslValue::Bytes(bytes) => bytes.capacity(),
                DslValue::Array(items) => items.capacity() * std::mem::size_of::<DslValue>() + items.iter().map(capacity).sum::<usize>(),
                DslValue::Object(items) => items.capacity() * std::mem::size_of::<(String, DslValue)>() + items.iter().map(|(key, value)| key.capacity() + capacity(value)).sum::<usize>(),
                _ => 0,
            }
        }
        let bytes = capacity(&state.scene);
        Ok((state, RetainedCloneProgress { copied_items:1, copied_bytes:std::mem::size_of::<AcousticSnapshot>() + bytes, retained_capacity_bytes:bytes, ..Default::default() }))
    }
}
impl semio_plugin_store_lifecycle::original_store_genesis::OriginalStoreGenesisOwner for AcousticDocumentGenesis {
    type State = AcousticSnapshot;
    type Mutation = AcousticMutation;
    type Catalog = AcousticDocumentCatalog;
    type Initial = semio_plugin_store_lifecycle::original_store_genesis::FixedStoreInitial<Self>;
    const SCHEMA: &'static str = SCHEMA;
    const MAXIMUM_INITIAL_PACK_BYTES: usize = 32768;
    fn pack_envelope_id() -> Option<&'static str> { Some("acoustic.room") }
    fn artifact_dialect() -> Option<Dialect> { Some(DIALECT) }
    fn identity_parts<'a>(label: &'a str) -> [&'a str; 4] { [KIND, "1", "*", label] }
    fn initial_state_pack_source(state: &Self::State) -> Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource, semio_framework_dsl_record::BorrowedRecordSpec), ValueError> {
        if state.revision != 0 { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Acoustic genesis revision must be zero")); }
        Ok((state, <AcousticSnapshot as BorrowedDslRecord>::RECORD))
    }
}
impl semio_plugin::OriginalArtifactEditorBirth for AcousticEditor {
    type DocumentGenesis = AcousticDocumentGenesis;
    type ConfigGenesis = semio_plugin::NoConfigGenesisOwner;
    type DraftGenesis = semio_plugin::NoDraftGenesisOwner;
}

pub struct AcousticInstanceDeclarations;
impl semio_plugin::original_instance_registration::OriginalInstanceDeclarations<EditorApp<AcousticEditor>> for AcousticInstanceDeclarations {
    type Ephemeral = semio_plugin::original_ephemeral::OriginalEmptyEphemeralDeclaration;
    type ConfigWindows = semio_plugin::original_instance_registration::OriginalWindowSequence<semio_plugin::OriginalWindowOwnerRegistration<specular_config::SpecularWindowConfigOwner>, semio_plugin::original_instance_registration::OriginalNoWindows<WindowConfigOwnerRegistry>>;
    type TransientWindows = semio_plugin::original_instance_registration::OriginalNoWindows<WindowTransientOwnerRegistry>;
}
pub type AcousticNativeRegistration = semio_plugin::original_instance_registration::OriginalNativeRegistration<EditorApp<AcousticEditor>, AcousticMembers, AcousticInstanceDeclarations>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_command_catalog_and_owned_publication_cover_the_same_actions() {
        let declared = AcousticCommand::TOOL_JOB_IDS;
        let owned = <AcousticCommandJobFactory as semio_plugin::ArtifactOwnedToolJobFactory>::TOOL_IDS;
        let publications = <AcousticCommandJobFactory as semio_plugin::ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS;
        assert_eq!(declared, owned);
        assert_eq!(declared.len(), publications.len());
        for (id, contract) in declared.iter().zip(publications) { assert_eq!(*id, contract.tool_id); }
        assert_eq!(AcousticCommandJobFactory::new("s.acoustic.room@1/*#editor").keys().len(), declared.len());
    }

    #[test]
    fn field_action_changes_only_the_named_argument() {
        let mut args = Some(DslValue::object([
            ("field".into(), DslValue::String("width".into())),
            ("value".into(), DslValue::String("12.5".into())),
            ("width".into(), DslValue::json_number(10.0)),
            ("depth".into(), DslValue::json_number(8.0)),
            ("height".into(), DslValue::json_number(3.0)),
        ]));
        let AcousticCommand::SetDimensions(value) = AcousticEditor::command_from_action(DIMENSIONS, &mut args, &mut None).unwrap() else { panic!("expected dimensions") };
        assert_eq!((value.width, value.depth, value.height), (12.5, 8.0, 3.0));
    }

    #[test]
    fn selection_changes_preserve_other_air_and_source_values() {
        let air = DslValue::object([("field".into(), DslValue::String("airAbsorption".into())), ("value".into(), DslValue::String("true".into())), ("relativeHumidity".into(), DslValue::json_number(62.5))]);
        let AcousticCommand::SetAirAbsorption(air) = AcousticEditor::command_from_action(AIR, &mut Some(air), &mut None).unwrap() else { panic!("expected air") };
        assert_eq!(air.relative_humidity, 62.5);
        assert!(air.air_absorption);
        let source = DslValue::object([("field".into(), DslValue::String("directivity".into())), ("value".into(), DslValue::String("cardioid".into())), ("heading".into(), DslValue::json_number(30.0)), ("id".into(), DslValue::String("source-1".into()))]);
        let AcousticCommand::SetSourceDirectivity(source) = AcousticEditor::command_from_action(SOURCE_DIRECTIVITY, &mut Some(source), &mut None).unwrap() else { panic!("expected source") };
        assert_eq!(source.heading, 30.0);
        assert_eq!(source.directivity, "cardioid");
    }

    #[test]
    fn field_action_accepts_numeric_native_input() {
        let args = DslValue::object([("group".into(), DslValue::String(TOOL.into())), ("field".into(), DslValue::String("temperature".into())), ("value".into(), DslValue::json_number(22.5))]);
        let AcousticCommand::SetField(value) = AcousticEditor::command_from_action(FIELD, &mut Some(args), &mut None).unwrap() else { panic!("expected field command") };
        assert_eq!(value.value, "22.5");
    }

    #[test]
    fn field_edit_preserves_the_current_snapshot_not_rendered_siblings() {
        let mut scene = super::super::wire::decode_scene(&AcousticSnapshot::default().scene).unwrap();
        scene.room.width = 12.0;
        let snapshot = AcousticSnapshot { revision: 3, scene: super::super::wire::encode_scene(scene) };
        let history = HistoryView::empty();
        let view = ArtifactView::new(&snapshot, &history);
        let config = NoConfig::default();
        let cfg = ConfigView { snapshot:&config, window:None };
        let edit = set_field::SetField { group:DIMENSIONS.into(), field:"height".into(), value:"4.0".into(), id:String::new() };
        let emitted = set_field::handle(&edit, &view, &cfg).unwrap();
        let outcome = <AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&emitted.artifact_mutations[0], &snapshot);
        let result = super::super::wire::decode_scene(&outcome.diff().edits[0].after.scene).unwrap();
        assert_eq!((result.room.width, result.room.height), (12.0, 4.0));
        assert_eq!(emitted.artifact_mutations[0].expected_revision, 3);
    }

    #[test]
    fn temperature_command_targets_current_room_revision() {
        let mut snapshot = AcousticSnapshot::default();
        snapshot.revision = 3;
        let history = HistoryView::empty();
        let view = ArtifactView::new(&snapshot, &history);
        let config = NoConfig::default();
        let config = ConfigView { snapshot:&config, window:None };
        let emit = set_temperature::handle(&set_temperature::SetTemperature { temperature:30.0 }, &view, &config).unwrap();
        assert_eq!(emit.artifact_mutations.len(), 1);
        assert_eq!(emit.artifact_mutations[0].expected_revision, 3);
        assert_eq!(emit.artifact_mutations[0].change.get("type").and_then(DslValue::as_str), Some("setTemperature"));
        assert!(set_temperature::handle(&set_temperature::SetTemperature { temperature:51.0 }, &view, &config).is_err());
    }
    #[test]
    fn native_specular_start_requires_a_distinct_interior_pair() {
        let snapshot = AcousticSnapshot::default();
        let selection = specular_config::SpecularSelection::default();
        assert!(specular_custody::SpecularSeed::from_snapshot(&snapshot, &selection).is_ok());
        let mut scene = super::super::wire::decode_scene(&snapshot.scene).unwrap();
        scene.receivers[0].position = scene.sources[0].position;
        let snapshot = AcousticSnapshot { revision: 1, scene: super::super::wire::encode_scene(scene) };
        assert!(specular_custody::SpecularSeed::from_snapshot(&snapshot, &selection).is_err());
    }

    #[test]
    fn room_actions_match_journal_fixture_and_validate_scene() {
        let fixture: DslValue = semio_framework_pack_json::from_json_str(include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/journal.fixture.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let scene = fixture.get("initialScene").unwrap().clone();
        let snapshot = AcousticSnapshot { revision: 0, scene };
        let history = HistoryView::empty();
        let view = ArtifactView::new(&snapshot, &history);
        let config = NoConfig::default();
        let config = ConfigView { snapshot:&config, window:None };
        let absorption = set_absorption::SetAbsorption { boundary:"left".into(), hz125:0.1, hz250:0.2, hz500:0.3, hz1000:0.4, hz2000:0.5, hz4000:0.6 };
        let emitted = set_absorption::handle(&absorption, &view, &config).unwrap();
        let expected = fixture.get("steps").unwrap().as_array().unwrap()[0].get("command").unwrap();
        assert_eq!(emitted.artifact_mutations[0].expected_revision, 0);
        let actual = super::super::wire::decode_change(&emitted.artifact_mutations[0].change).unwrap();
        let expected = super::super::wire::decode_change(expected.get("change").unwrap()).unwrap();
        match (actual, expected) {
            (semio_acoustic_simulation::journal::Change::SetAbsorption { boundary:a, coefficients:x }, semio_acoustic_simulation::journal::Change::SetAbsorption { boundary:b, coefficients:y }) => { assert_eq!(a,b); assert_eq!(x,y); }
            _ => panic!("expected absorption changes"),
        }
        let applied = <AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&emitted.artifact_mutations[0], &snapshot);
        assert!(applied.messages().is_empty());
        let dimensions = set_dimensions::SetDimensions { width:12.0, depth:9.0, height:4.0 };
        let emitted = set_dimensions::handle(&dimensions, &view, &config).unwrap();
        let applied = <AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&emitted.artifact_mutations[0], &snapshot);
        assert!(applied.messages().is_empty());
        let shrink = set_dimensions::SetDimensions { width:0.5, depth:8.0, height:3.0 };
        let emitted = set_dimensions::handle(&shrink, &view, &config).unwrap();
        assert!(!<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&emitted.artifact_mutations[0], &snapshot).messages().is_empty());
        let invalid = set_absorption::SetAbsorption { boundary:"unknown".into(), ..absorption.clone() };
        assert!(set_absorption::handle(&invalid, &view, &config).is_err());
        let invalid = set_absorption::SetAbsorption { hz500:1.1, ..absorption };
        assert!(set_absorption::handle(&invalid, &view, &config).is_err());
        let dimensions_args = DslValue::object([("width".into(), DslValue::json_number(12.0)), ("depth".into(), DslValue::json_number(9.0)), ("height".into(), DslValue::json_number(4.0))]);
        assert!(matches!(AcousticEditor::command_from_action(DIMENSIONS, &mut Some(dimensions_args), &mut None), Ok(AcousticCommand::SetDimensions(_))));
        let absorption_args = DslValue::object([("boundary".into(), DslValue::String("left".into())), ("hz125".into(), DslValue::json_number(0.1)), ("hz250".into(), DslValue::json_number(0.2)), ("hz500".into(), DslValue::json_number(0.3)), ("hz1000".into(), DslValue::json_number(0.4)), ("hz2000".into(), DslValue::json_number(0.5)), ("hz4000".into(), DslValue::json_number(0.6))]);
        assert!(matches!(AcousticEditor::command_from_action(ABSORPTION, &mut Some(absorption_args), &mut None), Ok(AcousticCommand::SetAbsorption(_))));
    }

    #[test]
    fn point_actions_match_journal_fixture_and_guard_revisions() {
        let fixture: DslValue = semio_framework_pack_json::from_json_str(include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/journal.fixture.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let snapshot = AcousticSnapshot { revision:2, scene:fixture.get("initialScene").unwrap().clone() };
        let history = HistoryView::empty();
        let view = ArtifactView::new(&snapshot, &history);
        let cfg = NoConfig::default();
        let cfg = ConfigView { snapshot:&cfg, window:None };
        let moved = move_receiver::MoveReceiver { id:"receiver-1".into(), x:7.0, y:5.0, z:1.5 };
        let emitted = move_receiver::handle(&moved, &view, &cfg).unwrap();
        let mutation = &emitted.artifact_mutations[0];
        let expected = fixture.get("steps").unwrap().as_array().unwrap()[2].get("command").unwrap();
        assert_eq!(mutation.expected_revision, 2);
        let actual = super::super::wire::decode_change(&mutation.change).unwrap();
        let expected = super::super::wire::decode_change(expected.get("change").unwrap()).unwrap();
        match (actual,expected) {
            (semio_acoustic_simulation::journal::Change::MoveReceiver { id:a, position:x }, semio_acoustic_simulation::journal::Change::MoveReceiver { id:b, position:y }) => { assert_eq!(a,b); assert_eq!(x,y); }
            _ => panic!("expected receiver move"),
        }
        assert!(<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(mutation, &snapshot).messages().is_empty());
        let stale = AcousticSnapshot { revision:3, scene:snapshot.scene.clone() };
        assert!(!<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(mutation, &stale).messages().is_empty());
        let source = move_source::MoveSource { id:"source-1".into(), x:3.0, y:4.0, z:1.5 };
        let emitted = move_source::handle(&source, &view, &cfg).unwrap();
        assert!(<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&emitted.artifact_mutations[0], &snapshot).messages().is_empty());
        let outside = move_source::MoveSource { x:99.0, ..source.clone() };
        let emitted = move_source::handle(&outside, &view, &cfg).unwrap();
        assert!(!<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&emitted.artifact_mutations[0], &snapshot).messages().is_empty());
        let heading = set_receiver_heading::SetReceiverHeading { id:"receiver-1".into(), heading:90.0 };
        let emitted = set_receiver_heading::handle(&heading, &view, &cfg).unwrap();
        assert_eq!(emitted.artifact_mutations[0].expected_revision, 2);
        assert!(<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&emitted.artifact_mutations[0], &snapshot).messages().is_empty());
        assert!(set_receiver_heading::handle(&set_receiver_heading::SetReceiverHeading { heading:181.0, ..heading }, &view, &cfg).is_err());
        let power = set_source_power::SetSourcePower { id:"source-1".into(), power:2.0 };
        let emitted = set_source_power::handle(&power, &view, &cfg).unwrap();
        assert!(<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&emitted.artifact_mutations[0], &snapshot).messages().is_empty());
        assert!(set_source_power::handle(&set_source_power::SetSourcePower { power:0.0, ..power }, &view, &cfg).is_err());
        let source_heading = set_source_directivity::SetSourceDirectivity { id:"source-1".into(), heading:90.0, directivity:"cardioid".into() };
        let emitted = set_source_directivity::handle(&source_heading, &view, &cfg).unwrap();
        let change = &emitted.artifact_mutations[0];
        assert_eq!(change.expected_revision, 2);
        assert!(<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(change, &snapshot).messages().is_empty());
        assert!(matches!(super::super::wire::decode_change(&change.change), Ok(semio_acoustic_simulation::journal::Change::SetSourceDirectivity { heading:90.0, directivity:semio_acoustic_simulation::Directivity::Cardioid, .. })));
        assert!(set_source_directivity::handle(&set_source_directivity::SetSourceDirectivity { directivity:"invalid".into(), ..source_heading }, &view, &cfg).is_err());
        let source_args = DslValue::object([
            ("id".into(), DslValue::String("source-1".into())),
            ("heading".into(), DslValue::json_number(90.0)),
            ("directivity".into(), DslValue::String("cardioid".into())),
        ]);
        assert!(matches!(AcousticEditor::command_from_action(SOURCE_DIRECTIVITY, &mut Some(source_args), &mut None), Ok(AcousticCommand::SetSourceDirectivity(_))));
        let point_args = DslValue::object([("id".into(), DslValue::String("source-1".into())), ("x".into(), DslValue::json_number(3.0)), ("y".into(), DslValue::json_number(4.0)), ("z".into(), DslValue::json_number(1.5))]);
        assert!(matches!(AcousticEditor::command_from_action(MOVE_SOURCE, &mut Some(point_args.clone()), &mut None), Ok(AcousticCommand::MoveSource(_))));
        assert!(matches!(AcousticEditor::command_from_action(MOVE_RECEIVER, &mut Some(point_args), &mut None), Ok(AcousticCommand::MoveReceiver(_))));
        let power_args = DslValue::object([("id".into(), DslValue::String("source-1".into())), ("power".into(), DslValue::json_number(2.0))]);
        assert!(matches!(AcousticEditor::command_from_action(SOURCE_POWER, &mut Some(power_args), &mut None), Ok(AcousticCommand::SetSourcePower(_))));
    }

    #[test]
    fn air_absorption_action_emits_one_validated_room_edit() {
        let snapshot = AcousticSnapshot::default();
        let history = HistoryView::empty();
        let view = ArtifactView::new(&snapshot, &history);
        let config = NoConfig::default();
        let config = ConfigView { snapshot:&config, window:None };
        let input = DslValue::object([("relativeHumidity".into(), DslValue::json_number(62.5)), ("airAbsorption".into(), DslValue::Bool(true))]);
        let command = AcousticEditor::command_from_action(AIR, &mut Some(input), &mut None).unwrap();
        let AcousticCommand::SetAirAbsorption(payload) = command else { panic!("expected an air absorption command") };
        let edit = set_air_absorption::handle(&payload, &view, &config).unwrap();
        assert_eq!(edit.artifact_mutations.len(), 1);
        let mutation = &edit.artifact_mutations[0];
        let result = <AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(mutation, &snapshot);
        assert!(result.messages().is_empty());
        let room = super::super::wire::decode_scene(&result.diff().edits[0].after.scene).unwrap().room;
        assert_eq!(room.relative_humidity, 62.5);
        assert!(room.air_absorption);
        assert!(set_air_absorption::handle(&set_air_absorption::SetAirAbsorption { relative_humidity:9.0, ..payload }, &view, &config).is_err());
    }

    #[test]
    fn add_and_remove_actions_follow_fixture_and_scene_invariants() {
        let fixture: DslValue = semio_framework_pack_json::from_json_str(include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/journal.fixture.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let snapshot = AcousticSnapshot { revision:1, scene:fixture.get("initialScene").unwrap().clone() };
        let history = HistoryView::empty();
        let view = ArtifactView::new(&snapshot, &history);
        let cfg = NoConfig::default();
        let cfg = ConfigView { snapshot:&cfg, window:None };
        let source = add_source::AddSource { id:"speaker-2".into(), x:3.0, y:3.0, z:1.0, power:2.0 };
        let added = add_source::handle(&source, &view, &cfg).unwrap();
        let change = &added.artifact_mutations[0];
        let expected = fixture.get("steps").unwrap().as_array().unwrap()[1].get("command").unwrap().get("change").unwrap();
        let actual = super::super::wire::decode_change(&change.change).unwrap();
        let expected = super::super::wire::decode_change(expected).unwrap();
        match (actual,expected) {
            (semio_acoustic_simulation::journal::Change::AddSource { source:a }, semio_acoustic_simulation::journal::Change::AddSource { source:b }) => { assert_eq!(a.id,b.id); assert_eq!(a.position,b.position); assert_eq!(a.power,b.power); }
            _ => panic!("expected source addition"),
        }
        assert_eq!(change.expected_revision,1);
        let outcome = <AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(change, &snapshot);
        assert!(outcome.messages().is_empty());
        let next = &outcome.diff().edits[0].after;
        let next_view = ArtifactView::new(next, &history);
        let removed = remove_source::handle(&remove_source::RemoveSource { id:"speaker-2".into() }, &next_view, &cfg).unwrap();
        assert!(<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&removed.artifact_mutations[0], next).messages().is_empty());
        let stale = AcousticSnapshot { revision:2, scene:snapshot.scene.clone() };
        assert!(!<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(change, &stale).messages().is_empty());
        let duplicate = add_source::AddSource { id:"source-1".into(), ..source.clone() };
        let added = add_source::handle(&duplicate, &view, &cfg).unwrap();
        assert!(!<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&added.artifact_mutations[0], &snapshot).messages().is_empty());
        let last = remove_source::RemoveSource { id:"source-1".into() };
        let removed = remove_source::handle(&last, &view, &cfg).unwrap();
        assert!(!<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&removed.artifact_mutations[0], &snapshot).messages().is_empty());
        let receiver = add_receiver::AddReceiver { id:"listener-2".into(), x:8.0, y:5.0, z:1.5, heading:90.0 };
        let added = add_receiver::handle(&receiver, &view, &cfg).unwrap();
        let outcome = <AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&added.artifact_mutations[0], &snapshot);
        assert!(outcome.messages().is_empty());
        let next = &outcome.diff().edits[0].after;
        let next_view = ArtifactView::new(next, &history);
        let removed = remove_receiver::handle(&remove_receiver::RemoveReceiver { id:"listener-2".into() }, &next_view, &cfg).unwrap();
        assert!(<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&removed.artifact_mutations[0], next).messages().is_empty());
        assert!(add_receiver::handle(&add_receiver::AddReceiver { heading:181.0, ..receiver }, &view, &cfg).is_err());
        let removed = remove_receiver::handle(&remove_receiver::RemoveReceiver { id:"receiver-1".into() }, &view, &cfg).unwrap();
        assert!(!<AcousticMutation as protocol::ColdMutation<AcousticSnapshot>>::diff(&removed.artifact_mutations[0], &snapshot).messages().is_empty());
        let source_args = DslValue::object([("id".into(), DslValue::String("speaker-2".into())), ("x".into(), DslValue::json_number(3.0)), ("y".into(), DslValue::json_number(3.0)), ("z".into(), DslValue::json_number(1.0)), ("power".into(), DslValue::json_number(2.0))]);
        assert!(matches!(AcousticEditor::command_from_action(ADD_SOURCE, &mut Some(source_args), &mut None), Ok(AcousticCommand::AddSource(_))));
        let receiver_args = DslValue::object([("id".into(), DslValue::String("listener-2".into())), ("x".into(), DslValue::json_number(8.0)), ("y".into(), DslValue::json_number(5.0)), ("z".into(), DslValue::json_number(1.5)), ("heading".into(), DslValue::json_number(90.0))]);
        assert!(matches!(AcousticEditor::command_from_action(ADD_RECEIVER, &mut Some(receiver_args), &mut None), Ok(AcousticCommand::AddReceiver(_))));
        for action in [REMOVE_SOURCE,REMOVE_RECEIVER] {
            let args = DslValue::object([("id".into(), DslValue::String("test".into()))]);
            assert!(AcousticEditor::command_from_action(action, &mut Some(args), &mut None).is_ok());
        }
    }

    #[test]
    fn action_requires_finite_in_range_temperature() {
        let mut args = Some(DslValue::object([("temperature".into(), DslValue::json_number(30.0))]));
        assert!(AcousticEditor::command_from_action(TOOL, &mut args, &mut None).is_ok());
        let mut invalid = Some(DslValue::object([("temperature".into(), DslValue::json_number(51.0))]));
        assert!(AcousticEditor::command_from_action(TOOL, &mut invalid, &mut None).is_err());
        assert!(AcousticEditor::command_from_action("unknown", &mut args, &mut None).is_err());
        let initial = AcousticEditor::reference_birth().unwrap()().unwrap();
        assert_eq!(initial.revision, 0);
        assert!(semio_acoustic_simulation::validate_scene(&super::super::wire::decode_scene(&initial.scene).unwrap()).is_empty());
    }
}

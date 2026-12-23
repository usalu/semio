//! 🧱️ Document model of the flow snapshot: the serde defaults, the layout, artifact, GUI, channel, camera, synapse and widget records and the host components. See [`super`].

use super::*;
use semio_framework_value::{retained_clone::retained_clone_grant_admits, ValueError, RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand};
use semio_framework_value_native_owned::native_decoding::owned::{tree as native_tree, NativeDefault, NativeDefaultValue, NativeDefaultValueCursor};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::mem::size_of;

// #region 🔖️Document
/// 🎚️ Supplies an omitted scalar field to the controlled decoder.
macro_rules! scalar_default {
    ($controlled:ident, $default:ident, $value:ty) => {
        fn $controlled(control: &mut NativeDecodeControl<'_>) -> Result<$value, ValueError> {
            control.checkpoint()?;
            Ok($default())
        }
    };
}
/// 🔤️ Supplies an omitted text field to the controlled decoder and charges its bytes.
macro_rules! text_default {
    ($controlled:ident, $default:ident) => {
        fn $controlled(control: &mut NativeDecodeControl<'_>) -> Result<String, ValueError> {
            control.copy_text(&$default())
        }
    };
}
scalar_default!(default_slider_value_controlled, default_slider_value, f64);
scalar_default!(default_slider_min_controlled, default_slider_min, f64);
scalar_default!(default_slider_max_controlled, default_slider_max, f64);
scalar_default!(default_slider_step_controlled, default_slider_step, f64);
scalar_default!(default_neuron_preview_controlled, default_neuron_preview, bool);
text_default!(default_variable_name_controlled, default_variable_name);
text_default!(default_variable_schema_controlled, default_variable_schema);
text_default!(default_from_port_controlled, default_from_port);
text_default!(default_to_port_controlled, default_to_port);
text_default!(default_export_format_controlled, default_export_format);

pub(super) fn default_slider_value() -> f64 {
    3.0
}

fn default_slider_min() -> f64 {
    FLOW_SLIDER_MIN
}

fn default_slider_max() -> f64 {
    FLOW_SLIDER_MAX
}

fn default_slider_step() -> f64 {
    FLOW_SLIDER_STEP
}

fn default_neuron_preview() -> bool {
    true
}

pub(super) fn default_variable_name() -> String {
    "value".into()
}

pub(super) fn default_variable_schema() -> String {
    "dictionary".into()
}

pub(super) fn default_export_format() -> String {
    "svg".into()
}

pub(super) fn export_widget_display_meta(format: &str) -> (String, String, String) {
    let normalized = format.trim();
    let format_key = if normalized.is_empty() { "svg" } else { normalized };
    let upper = format_key.to_uppercase();
    let name = format!("Export {upper}");
    (name, upper, "emoji:📤️".into())
}

/// 📍️ Persisted node position on the canvas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct WidgetLayout {
    pub x: f64,
    pub y: f64,
}

/// 📍️ One layout assignment; absent or null layout removes the existing entry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct FlowLayoutEntry {
    pub id: String,
    #[dsl(block)]
    pub layout: Option<WidgetLayout>,
}

/// 🧾️ Flow document encoded through the first-party value contract.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FlowArtifact {
    pub schema: String,
    pub tree: Tree,
    pub ui: FlowUi,
}

/// 🫙️ Admits the empty GUI layer of a cluster that records none; it equals `FlowUi::default` and owns no heap.
fn default_flow_ui_controlled(control: &mut NativeDecodeControl<'_>) -> Result<FlowUi, ValueError> {
    control.checkpoint()?;
    Ok(FlowUi::default())
}

/// 🖼️ GUI-only flow data that can be removed without destroying logic.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default_controlled = "default_flow_ui_controlled")]
pub struct FlowUi {
    pub camera: CameraJson,
    pub nodes: OrderedMap<FlowNodeGui>,
    #[value(default)]
    pub previews: Vec<FlowPreviewGui>,
}

/// 🖼️ Cluster-flow alias.
pub type FlowGui = FlowUi;

/// 🧩️ GUI-only node presentation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct FlowNodeGui {
    pub layout: WidgetLayout,
    pub chrome: NodeChrome,
}

/// 🪟️ GUI-only node chrome.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum NodeChrome {
    Plain {
        #[serde(default = "default_neuron_preview")]
        #[value(default = "default_neuron_preview", default_controlled = "default_neuron_preview_controlled")]
        preview: bool,
    },
    Slider {
        label: String,
        min: f64,
        max: f64,
        step: f64,
        #[serde(default = "default_slider_value")]
        #[value(default = "default_slider_value", default_controlled = "default_slider_value_controlled")]
        value: f64,
    },
    Note {
        #[serde(default)]
        #[value(default)]
        text: String,
    },
    Image {
        #[serde(default)]
        #[value(default)]
        src: String,
    },
    Variable {
        name: String,
        schema: String,
    },
}

/// 👁️ GUI-only preview binding.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct FlowPreviewGui {
    pub id: String,
    pub source: Option<FlowChannelRef>,
    pub mode: String,
    #[value(default)]
    pub preview: Dictionary,
    #[value(default)]
    pub expanded: OrderedSet,
    #[value(default)]
    pub layout: Option<WidgetLayout>,
}

/// 📡️ Serializable channel reference.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct FlowChannelRef {
    pub neuron: String,
    pub channel: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
pub struct CameraJson {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

/// 📷️ A record that omits its camera receives the identity camera: origin at the centre and unit zoom.
impl NativeDefaultValue for CameraJson {
    fn default_demand() -> RetirementDemand { native_tree::fixed(2 * size_of::<Self>()) }
    fn default_work_demand()->Result<u64,::semio_framework_value::ValueError>{Ok(1)}
fn admit_default<'reply>(output:&mut Option<Self>,effect:&mut ::semio_framework_value::RetainedAllocationEffect<'_>,reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>)->Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,::semio_framework_value::ValueError>{::semio_framework_value_native_owned::native_decoding::owned::native_admit_default(output,<Self as ::semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue>::default_demand(),||Self { x: 0.0, y: 0.0, zoom: 1.0 },effect,reply)}
fn recover_default<'reply>(_:&mut Option<Self>,_:&mut ::semio_framework_value::RetainedAllocationEffect<'_>,reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>)->Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,::semio_framework_value::ValueError>{Ok(reply.pending())}
}
impl NativeDefault for CameraJson {
    type Cursor = NativeDefaultValueCursor<Self>;
    fn default_cursor() -> Self::Cursor { NativeDefaultValueCursor::new() }
}

fn default_from_port() -> String {
    String::new()
}

fn default_to_port() -> String {
    String::new()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct SynapseSpec {
    pub id: String,
    pub from: String,
    pub to: String,
    #[serde(default = "default_from_port")]
    #[value(default = "default_from_port", default_controlled = "default_from_port_controlled")]
    pub from_port: String,
    #[serde(default = "default_to_port")]
    #[value(default = "default_to_port", default_controlled = "default_to_port_controlled")]
    pub to_port: String,
}

/// 🎛️ Flow widget discriminant encoded through the first-party value contract.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Widget {
    #[dsl(key = "neuron")]
    Neuron {
        id: String,
        #[value(rename = "neuronKind")]
        neuron_kind: String,
        #[value(default)]
        params: Dictionary,
        #[value(default)]
        input_ports: Vec<String>,
        #[value(default)]
        output_ports: Vec<String>,
        #[value(default = "default_neuron_preview", default_controlled = "default_neuron_preview_controlled")]
        preview: bool,
    },
    #[dsl(key = "inputSlider")]
    InputSlider {
        id: String,
        label: String,
        #[value(default = "default_slider_value", default_controlled = "default_slider_value_controlled")]
        value: f64,
        #[value(default = "default_slider_min", default_controlled = "default_slider_min_controlled")]
        min: f64,
        #[value(default = "default_slider_max", default_controlled = "default_slider_max_controlled")]
        max: f64,
        #[value(default = "default_slider_step", default_controlled = "default_slider_step_controlled")]
        step: f64,
    },
    #[dsl(key = "inputNote")]
    InputNote {
        id: String,
        #[value(default)]
        text: String,
    },
    #[dsl(key = "inputImage")]
    InputImage {
        id: String,
        #[value(default)]
        src: String,
    },
    #[dsl(key = "variable")]
    Variable {
        id: String,
        #[value(default = "default_variable_name", default_controlled = "default_variable_name_controlled")]
        name: String,
        #[value(default = "default_variable_schema", default_controlled = "default_variable_schema_controlled")]
        schema: String,
    },
    #[dsl(key = "outputPreview")]
    OutputPreview {
        id: String,
        #[value(default)]
        preview: Dictionary,
        #[value(default)]
        expanded: OrderedSet,
    },
    #[dsl(key = "outputAction")]
    OutputAction {
        id: String,
        #[value(default)]
        action: String,
    },
    #[dsl(key = "outputExport")]
    OutputExport {
        id: String,
        #[value(default = "default_export_format", default_controlled = "default_export_format_controlled")]
        format: String,
    },
    #[dsl(key = "cluster")]
    Cluster {
        id: String,
        #[value(default)]
        name: String,
        #[dsl(block)]
        tree: Tree,
        #[value(default)]
        flow: FlowGui,
        #[value(default)]
        params: Dictionary,
    },
}

/// 🧺️ The owned component record of a host snapshot: schema, camera, widgets, synapses and layout exactly as the snapshot owner holds them.
/// The typed retirement owner carries this record, so the model never names the snapshot owner or its mutation catalogue.
pub struct FlowHostComponents {
    pub schema: String,
    pub camera: CameraJson,
    pub widgets: Vec<Widget>,
    pub synapses: Vec<SynapseSpec>,
    pub layout: OrderedMap<WidgetLayout>,
}

/// 🎛️ A single widget payload (add/change mutations) is exactly one tagged statement of the widget variants.
impl semio_framework_dsl_record::BorrowedDslField for Widget {
    const SHAPE: semio_framework_dsl_record::BorrowedShape = semio_framework_dsl_record::BorrowedShape::Statements(<Widget as semio_framework_dsl_record::BorrowedDslVariants>::VARIANTS);
}

impl semio_framework_dsl_record::DslField for Widget {
    fn shape_controlled<C: semio_framework_dsl_record::NativeSchemaControl>(control: &mut C) -> Result<semio_framework_dsl_record::Shape, semio_framework_value::ValueError> { Ok(semio_framework_dsl_record::Shape::Statements(<Self as semio_framework_dsl_record::DslVariants>::variants_controlled(control)?)) }
    fn shape() -> semio_framework_dsl_record::Shape { semio_framework_dsl_record::Shape::Statements(<Widget as semio_framework_dsl_record::DslVariants>::variants()) }
    fn to_value(&self) -> semio_framework_dsl_record::FieldValue { semio_framework_dsl_record::FieldValue::Statements(vec![<Widget as semio_framework_dsl_record::DslVariants>::to_named_record(self)]) }
    fn from_value(value: &semio_framework_dsl_record::FieldValue) -> Result<Self, String> {
        match value {
            semio_framework_dsl_record::FieldValue::Statements(items) if items.len() == 1 => <Widget as semio_framework_dsl_record::DslVariants>::from_named_record(&items[0].0, &items[0].1).map_err(|error| error.message),
            other => Err(format!("expected exactly 1 tagged widget value, found {other:?}")),
        }
    }
}

/// 🖼️ GUI view state is an untyped nested literal in documents: it never feeds neural evaluation, and its wire form is the canonical value form.
impl semio_framework_dsl_record::BorrowedDslField for FlowUi {
    const SHAPE: semio_framework_dsl_record::BorrowedShape = semio_framework_dsl_record::BorrowedShape::Value;
}

impl semio_framework_dsl_record::DslField for FlowUi {
    fn shape() -> semio_framework_dsl_record::Shape { semio_framework_dsl_record::Shape::Value }
    fn shape_controlled<C: semio_framework_dsl_record::NativeSchemaControl>(control: &mut C) -> Result<semio_framework_dsl_record::Shape, semio_framework_value::ValueError> { control.checkpoint()?; Ok(semio_framework_dsl_record::Shape::Value) }
    fn to_value(&self) -> semio_framework_dsl_record::FieldValue { semio_framework_dsl_record::FieldValue::Value(semio_framework_value::ToValue::to_value(self)) }
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_dsl_record::FieldValue, semio_framework_value::ValueError> { semio_framework_value::ToValue::to_value_controlled(self, control).map(semio_framework_dsl_record::FieldValue::Value) }
    fn from_value(value: &semio_framework_dsl_record::FieldValue) -> Result<Self, String> {
        match value {
            semio_framework_dsl_record::FieldValue::Value(value) => semio_framework_value::FromValue::from_value(value.clone()).map_err(|error| format!("expected flow gui: {error:?}")),
            other => Err(format!("expected Value, found {other:?}")),
        }
    }
    fn from_value_controlled(value: &semio_framework_dsl_record::FieldValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
        match value {
            semio_framework_dsl_record::FieldValue::Value(value) => semio_framework_value::FromValue::from_value_controlled(value, control),
            _ => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected a flow gui literal")),
        }
    }
    fn retire_decoded(self) { semio_framework_value::FromValue::retire_decoded(self) }
}

semio_framework_dsl_record::native_field_receiving!(FlowUi);

impl NativeDefaultValue for FlowUi {
    fn default_demand() -> RetirementDemand { native_tree::fixed(2 * size_of::<Self>()) }
    fn default_work_demand()->Result<u64,::semio_framework_value::ValueError>{Ok(1)}
fn admit_default<'reply>(output:&mut Option<Self>,effect:&mut ::semio_framework_value::RetainedAllocationEffect<'_>,reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>)->Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,::semio_framework_value::ValueError>{::semio_framework_value_native_owned::native_decoding::owned::native_admit_default(output,<Self as ::semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue>::default_demand(),||Self::default(),effect,reply)}
fn recover_default<'reply>(_:&mut Option<Self>,_:&mut ::semio_framework_value::RetainedAllocationEffect<'_>,reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>)->Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,::semio_framework_value::ValueError>{Ok(reply.pending())}
}
impl NativeDefault for FlowUi {
    type Cursor = NativeDefaultValueCursor<Self>;
    fn default_cursor() -> Self::Cursor { NativeDefaultValueCursor::new() }
}
// #endregion 🔖️Document

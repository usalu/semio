//! 📚️ Flow operator catalogue and node-graph extras.

use neural_engine as neural;

use neural::{ChannelSpec, OperatorInfo, INPUT_KIND, OUTPUT_KIND};
use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};
use semio_framework_value_derive::{FromValue, ToValue};

use crate::artifact::*;
use crate::artifact_nodes::outputs;
use crate::extensions::schema::{FlowExtensionDiagnostic, FlowExtensionSurface, FlowText, FlowTranslation, FlowTranslations};
use crate::registry::*;

// #region 🔖️Catalogue
/// 🌿️ Nested catalogue group authored by neuron-kind module authors.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct CatalogueGroup {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<CatalogueItem>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<CatalogueGroup>,
}

/// 📚️ Catalogue section for drag-and-drop palette.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct CatalogueSection {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<CatalogueItem>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<CatalogueGroup>,
}

/// 🧷️ Draggable catalogue entry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct CatalogueItem {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[value(skip_serializing_if = "Option::is_none")]
    pub neuron_kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[value(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[value(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    pub name: String,
    pub abbreviation: String,
    pub icon: String,
    pub summary: String,
}

/// 📚️ Extension-grouped catalogue sections (static widget sections merged at host).
pub fn flow_catalogue_sections() -> Vec<CatalogueSection> {
    let registry = flow_extension_registry();
    let mut sections: BTreeMap<String, CatalogueSection> = BTreeMap::new();
    for info in registry.operator_infos() {
        let (id, title) = catalogue_section_identity(info);
        let section = sections.entry(id.clone()).or_insert_with(|| CatalogueSection { id, title, groups: vec![], items: vec![] });
        section.items.push(CatalogueItem {
            kind: "neuron".into(), neuron_kind: Some(info.id.clone()), action: None, format: None,
            name: info.name.clone(), abbreviation: info.abbreviation.clone(), icon: info.icon.clone(), summary: info.summary.clone(),
        });
    }
    sections.into_values().collect()
}

pub(crate) fn catalogue_section_identity(info: &OperatorInfo) -> (String, String) {
    let extension = titleize_extension(&info.extension);
    if info.group.is_empty() { return (info.extension.clone(), extension); }
    (format!("{}/{}", info.extension, info.group.join("/")), format!("{} / {}", extension, info.group.join(" / ")))
}

fn titleize_extension(extension: &str) -> String {
    let mut chars = extension.chars();
    match chars.next() { None => String::new(), Some(first) => first.to_uppercase().collect::<String>() + chars.as_str() }
}

/// 🧠️ Serializes operator catalogue entries for neuron port layout seeding — the WIRE form, for a
/// consumer that lives across a boundary (the browser's node-graph surface). An in-process caller
/// takes [`flow_neuron_kind_info_map`] instead: this catalogue is ~108 kB of JSON, and serializing
/// it here only to parse it back one call later cost 11-26 ms of every single evaluation tick
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub fn flow_neuron_kind_infos_json() -> String {
    let registry = flow_extension_registry();
    let infos = registry.operator_infos().cloned().collect::<Vec<_>>();
    let json = semio_framework_pack_json::to_json_string(&infos);
    neural::ColdRetire::retire_cold(infos);
    json
}

/// 🧠️ The same operator catalogue as the id-keyed map a `FlowHost` actually indexes, built straight
/// off the registry with no JSON in between, and SHARED: the map is a pure projection of the
/// registry, so it is rebuilt exactly once per [`flow_extension_registry_generation`] and every host
/// after that issues a counted alias of one process-global cold original, not 108 kB of operator records;
/// a superseded generation is retired through the owner-less retirement pump, so its original drains when the last alias retires.
pub fn flow_neuron_kind_info_map() -> semio_framework_value_ordered::ordered::SharedOwner<protocol::causal::transition::HistoryFoldIndex<String, OperatorInfo>> {
    with_flow_neuron_kind_info_owner(|infos| infos.alias())
}

type FlowNeuronKindInfos = semio_framework_value_ordered::ordered::SharedOwner<protocol::causal::transition::HistoryFoldIndex<String, OperatorInfo>>;

/// 🪪️ A borrowed counted alias of the shared operator catalogue: it dereferences to the alias and, on drop, returns it to the cache's custody in one step, or queues the last alias of a superseded generation for owner-less retirement.
pub struct FlowNeuronKindInfosRef(Option<FlowNeuronKindInfos>);

impl std::ops::Deref for FlowNeuronKindInfosRef {
    type Target = FlowNeuronKindInfos;
    fn deref(&self) -> &FlowNeuronKindInfos { self.0.as_ref().expect("live catalogue alias") }
}

impl Drop for FlowNeuronKindInfosRef {
    fn drop(&mut self) {
        if let Some(Err(last)) = self.0.take().map(FlowNeuronKindInfos::retire_shared_alias) { retire_superseded_catalogue(last); }
    }
}

/// 🪞️ The current operator catalogue as a scoped alias that retires itself, for readers that hold it across several lookups.
pub fn flow_neuron_kind_infos_ref() -> FlowNeuronKindInfosRef {
    FlowNeuronKindInfosRef(Some(flow_neuron_kind_info_map()))
}

/// 🪞️ Reads the current operator catalogue while the shared original remains in cache custody.
pub fn with_flow_neuron_kind_info_map<R>(read: impl FnOnce(&protocol::causal::transition::HistoryFoldIndex<String, OperatorInfo>) -> R) -> R {
    with_flow_neuron_kind_info_owner(|infos| read(infos.get()))
}

fn with_flow_neuron_kind_info_owner<R>(read: impl FnOnce(&FlowNeuronKindInfos) -> R) -> R {
    static CACHE: std::sync::LazyLock<std::sync::Mutex<Option<(u64, FlowNeuronKindInfos)>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(None));
    let generation = flow_extension_registry_generation();
    let mut cache = CACHE.lock().expect("flow neuron kind info cache");
    drain_superseded_catalogues();
    if let Some((cached_generation, infos)) = cache.as_ref() {
        if *cached_generation == generation {
            return read(infos);
        }
    }
    let registry = flow_extension_registry();
    let infos = FlowNeuronKindInfos::from_cold(registry.operator_infos().map(|info| (info.id.clone(), info.clone())).collect());
    if let Some((_, displaced)) = cache.replace((generation, infos)) {
        retire_superseded_catalogue(displaced);
    }
    read(&cache.as_ref().expect("flow neuron info cache was refreshed").1)
}

/// ♻️ The catalogues of superseded registry generations still owing their retirement, oldest first. A generation moves whenever an extension is contributed, and a lazily activated extension moves it AFTER the first catalogue was built, so the displaced one (every operator record of every built-in and contributed extension, tens of thousands of owned allocations at one item per step) cannot be closed inside the single guest turn that replaced it: the former fixed 4096-step bound panicked the whole actor (`superseded flow catalogue did not terminate`) on the first lazy activation.
static SUPERSEDED_CATALOGUES: std::sync::LazyLock<std::sync::Mutex<std::collections::VecDeque<semio_framework_value::retirement::controlled::ControlledRetirement<FlowNeuronKindInfos>>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::VecDeque::new()));

/// 🪙️ How many one-item retirement steps one call spends on the oldest superseded catalogue; every later catalogue read continues where it stopped, so the turn that replaced a generation pays a bounded share and the rest drains across the next reads.
const SUPERSEDED_CATALOGUE_STEPS: usize = 2048;

/// ♻️ Queues the registry's own alias of a superseded generation and spends the bounded share of retirement work on the queue in host-funded owner-less turns.
fn retire_superseded_catalogue(infos: FlowNeuronKindInfos) {
    SUPERSEDED_CATALOGUES.lock().expect("superseded flow catalogues").push_back(semio_framework_value::retirement::controlled::ControlledRetirement::retain(infos));
    drain_superseded_catalogues();
}

/// ♻️ Spends at most [`SUPERSEDED_CATALOGUE_STEPS`] steps on the oldest superseded catalogues; an empty queue costs one lock.
fn drain_superseded_catalogues() {
    use semio_framework_value::RetainedCloneGrant;
    let mut queue = SUPERSEDED_CATALOGUES.lock().expect("superseded flow catalogues");
    for _ in 0..SUPERSEDED_CATALOGUE_STEPS {
        let Some(owner) = queue.front_mut() else { return };
        if owner.terminal_is_empty() {
            queue.pop_front();
            continue;
        }
        let copy = 4096.max(owner.next_copy_byte_demand().expect("superseded catalogue copy"));
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: owner.next_capacity_byte_demand(copy).expect("superseded catalogue capacity"), maximum_release_bytes: owner.next_release_byte_demand().expect("superseded catalogue release"), maximum_depth: owner.next_depth_demand().expect("superseded catalogue depth") };
        let mut turn = semio_framework_job::OriginalRetirementPump::new().turn(1 << 16, u64::MAX, || Some(0), grant).expect("superseded catalogue turn");
        turn.with_effect(|effect| owner.step(copy, effect)).expect("superseded catalogue effect");
    }
}

/// 🔭️ How many superseded catalogues still owe their retirement: what a law reads to prove the queue drains.
#[cfg(any(test, feature = "protocol-laws"))]
pub fn superseded_flow_catalogues_pending() -> usize {
    SUPERSEDED_CATALOGUES.lock().expect("superseded flow catalogues").len()
}

/// 📚️ Extension plus static widget sections for side palettes (spotlight merges static in the host).
pub fn flow_palette_catalogue_sections() -> Vec<CatalogueSection> {
    let mut sections = flow_catalogue_sections();
    sections.extend(static_catalogue_sections());
    sections
}

pub fn static_catalogue_sections() -> Vec<CatalogueSection> {
    let mut sections = vec![
        CatalogueSection {
            id: "inputs".into(),
            title: "Inputs".into(),
            groups: vec![],
            items: vec![
                CatalogueItem { kind: "inputSlider".into(), neuron_kind: None, action: None, format: None, name: "Slider".into(), abbreviation: "Slider".into(), icon: "emoji:🎚️".into(), summary: "Number input".into() },
                CatalogueItem { kind: "inputNote".into(), neuron_kind: None, action: None, format: None, name: "Note".into(), abbreviation: "Note".into(), icon: "emoji:📝️".into(), summary: "Text input".into() },
                CatalogueItem { kind: "inputImage".into(), neuron_kind: None, action: None, format: None, name: "Image".into(), abbreviation: "Image".into(), icon: "emoji:🖼️".into(), summary: "Image input".into() },
                CatalogueItem { kind: "variable".into(), neuron_kind: None, action: None, format: None, name: "Variable".into(), abbreviation: "Variable".into(), icon: "emoji:🔣️".into(), summary: "Named typed dictionary".into() },
            ],
        },
        CatalogueSection {
            id: "outputs".into(),
            title: "Outputs".into(),
            groups: vec![],
            items: vec![
                CatalogueItem { kind: "outputPreview".into(), neuron_kind: None, action: None, format: None, name: "Preview".into(), abbreviation: "Preview".into(), icon: "emoji:👁️".into(), summary: "Preview dictionary".into() },
                CatalogueItem { kind: "outputAction".into(), neuron_kind: None, action: Some("evaluate".into()), format: None, name: "Action".into(), abbreviation: "Action".into(), icon: "emoji:⚡️".into(), summary: "Side-effect action".into() },
            ],
        },
        CatalogueSection {
            id: "contract".into(),
            title: "Contract".into(),
            groups: vec![],
            items: vec![
                CatalogueItem {
                    kind: "neuron".into(), neuron_kind: Some(INPUT_KIND.into()), action: None, format: None, name: "Input".into(), abbreviation: "In".into(), icon: "emoji:📥️".into(), summary: "Cluster input contract channel".into()
                },
                CatalogueItem {
                    kind: "neuron".into(), neuron_kind: Some(OUTPUT_KIND.into()), action: None, format: None, name: "Output".into(), abbreviation: "Out".into(), icon: "emoji:📤️".into(), summary: "Cluster output contract channel".into()
                },
            ],
        },
    ];
    let exports = outputs::catalogue().formats.iter().map(|format| CatalogueItem {
        kind: "outputExport".into(),
        neuron_kind: None,
        action: None,
        format: Some(format.id.clone()),
        name: format.label.en.clone(),
        abbreviation: format.id.to_uppercase(),
        icon: "emoji:📤️".into(),
        summary: format.summary.en.clone(),
    });
    if let Some(section) = sections.iter_mut().find(|section| section.id == "outputs") {
        section.items.extend(exports);
    }
    sections
}

/// 📚️ Serializes module-grouped operator catalogue sections for host catalogue seeding.
pub fn flow_operator_catalogue_json() -> String {
    semio_framework_pack_json::to_json_string(&flow_catalogue_sections())
}

/// 🗣️ The words, in every language, of the palette rows, sections and operators that no installed extension declares. A palette
/// row is keyed by its operator id, else `<kind>:<format>`, else its kind; a section by `section:<id>`.
pub fn flow_builtin_translations() -> FlowTranslations {
    let mut translations: FlowTranslations = semio_framework_pack_json::from_json_str(include_str!("🌐️translations/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the catalogue translations are well formed");
    let text = |label: &crate::artifact_nodes::ports::Label| Some(FlowText { en: label.en.clone(), de: label.de.clone() });
    translations.extend(outputs::catalogue().formats.iter().map(|format| (format!("outputExport:{}", format.id), FlowTranslation { name: text(&format.label), summary: text(&format.summary), ..Default::default() })));
    translations
}

static PRESENTED_TRANSLATIONS: std::sync::Mutex<Option<std::sync::Arc<FlowTranslations>>> = std::sync::Mutex::new(None);

/// 🔌️ Names fixed built-in output ports in the scene language without changing authored port identities.
pub fn flow_label_builtin_ports(nodes: &mut [semio_ui_declaration::ui::NodeGraphNodeRecord], widgets: &[Widget], locale: &str) {
    let surfaces = flow_text_surfaces();
    let words = &surfaces[0].translations;
    let kinds: BTreeMap<&str, &str> = widgets.iter().filter_map(|widget| {
        let kind = match widget {
            Widget::InputSlider { .. } => "inputSlider",
            Widget::InputNote { .. } => "inputNote",
            Widget::InputImage { .. } => "inputImage",
            _ => return None,
        };
        Some((semio_framework_artifact_flow_flow::widget_id_for(widget), kind))
    }).collect();
    for node in nodes {
        let Some(channels) = kinds.get(node.id.as_str()).and_then(|kind| words.get(*kind)).map(|entry| &entry.channels) else { continue };
        for port in &mut node.outputs {
            let Some(text) = channels.get(&port.id) else { continue };
            let label = match locale { "en" => &text.en, "de" => &text.de, _ => continue };
            port.label = Some(label.clone());
        }
    }
}

/// 📨️ Takes the extension words a canvas was handed with its operator table: a canvas process installs no manifests.
pub fn present_flow_translations(translations: FlowTranslations) {
    let mut presented = PRESENTED_TRANSLATIONS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if presented.as_deref() != Some(&translations) {
        *presented = Some(std::sync::Arc::new(translations));
    }
}

/// 🪟️ The surface that carries [`flow_builtin_translations`], the installed extension surfaces and the handed words, as every
/// surface that names a node or a palette row reads them.
pub fn flow_text_surfaces() -> std::sync::Arc<Vec<FlowExtensionSurface>> {
    type Surfaces = std::sync::Arc<Vec<FlowExtensionSurface>>;
    type Handed = Option<std::sync::Arc<FlowTranslations>>;
    static BUILT: std::sync::Mutex<Option<(Surfaces, Handed, Surfaces)>> = std::sync::Mutex::new(None);
    let installed = flow_extension_surfaces();
    let handed = PRESENTED_TRANSLATIONS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    let mut built = BUILT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, _, surfaces)) = built.as_ref().filter(|(from, words, _)| std::sync::Arc::ptr_eq(from, &installed) && words.as_ref().map(std::sync::Arc::as_ptr) == handed.as_ref().map(std::sync::Arc::as_ptr)) {
        return surfaces.clone();
    }
    let builtin = FlowExtensionSurface { id: "flow".into(), name: "Flow".into(), translations: flow_builtin_translations(), ..Default::default() };
    let presented = handed.as_ref().map(|words| FlowExtensionSurface { id: "presented".into(), translations: words.as_ref().clone(), ..Default::default() });
    let surfaces: Surfaces = std::sync::Arc::new(std::iter::once(builtin).chain(installed.iter().cloned()).chain(presented).collect());
    *built = Some((installed, handed, surfaces.clone()));
    surfaces
}

/// 🔤️ Writes every section title, row name and row summary in `language`, by the keys of [`flow_builtin_translations`]; a
/// section without its own words takes the group all its rows share. A text no surface has stays.
pub fn localize_flow_catalogue_sections(sections: &mut [CatalogueSection], surfaces: &[FlowExtensionSurface], language: &str) {
    for section in sections {
        localize_entry(&section.id, &mut section.title, &mut section.items, surfaces, language);
        localize_groups(&mut section.groups, surfaces, language);
    }
}

fn localize_groups(groups: &mut [CatalogueGroup], surfaces: &[FlowExtensionSurface], language: &str) {
    for group in groups {
        localize_entry(&group.id, &mut group.title, &mut group.items, surfaces, language);
        localize_groups(&mut group.groups, surfaces, language);
    }
}

fn localize_entry(id: &str, title: &mut String, items: &mut [CatalogueItem], surfaces: &[FlowExtensionSurface], language: &str) {
    let words = |key: &str| surfaces.iter().find_map(|surface| surface.translations.get(key));
    let said = |text: Option<&FlowText>| {
        text.and_then(|text| match language {
            "en" => Some(text.en.clone()),
            "de" => Some(text.de.clone()),
            _ => None,
        })
    };
    let key = |item: &CatalogueItem| item.neuron_kind.clone().or_else(|| item.format.as_ref().map(|format| format!("{}:{format}", item.kind))).unwrap_or_else(|| item.kind.clone());
    let groups: Vec<Option<String>> = items.iter().map(|item| said(words(&key(item)).and_then(|found| found.group.as_ref()))).collect();
    let shared = groups.first().cloned().flatten().filter(|first| groups.iter().all(|group| group.as_ref() == Some(first)));
    if let Some(found) = said(words(&format!("section:{id}")).and_then(|found| found.name.as_ref())).or(shared) {
        *title = found;
    }
    for item in items {
        let found = words(&key(item));
        if let Some(name) = said(found.and_then(|found| found.name.as_ref())) {
            item.name = name;
        }
        if let Some(summary) = said(found.and_then(|found| found.summary.as_ref())) {
            item.summary = summary;
        }
    }
}

/// 🛍️ The APP-STATIC catalogue payload: every registered operator's wire record plus the palette
/// sections built over them. It is published once per app instance on the reserved
/// `framework.section.catalogue` retained surface (`semio_framework::UiRefreshSection::Catalogue`),
/// hash-conditional like every other reserved section, and the renderer caches it for the app's whole
/// lifetime — a node-graph scene then references an operator by KIND ID only.
///
/// 🚨️ Why it is not a scene field any more: with the real `brep`/`math` operator sets installed this
/// payload is ~100 KB, and `ui_scene::encode` admits a whole surface against
/// `ui_contract::UI_FIXED_BYTES` (32 KiB, a preallocated per-surface capacity). Embedding it in
/// `NodeGraphScene` made the node-graph window of every flow-backed app fail admission at 111 031 B and
/// render nothing at all (ticket 26/09/09/PROCEDURAL-3D-END-TO-END §3.1).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct FlowAppCatalogue {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub operators: Vec<semio_ui_declaration::ui::NodeGraphOperatorRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<CatalogueSection>,
    #[serde(skip)]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<FlowExtensionSurface>,
    #[serde(skip)]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub diagnostics: Vec<FlowExtensionDiagnostic>,
}

/// 🛍️ Builds [`FlowAppCatalogue`] from the live extension registry — the whole registered operator set
/// plus the drag-and-drop palette sections (extension sections merged with the static widget ones, the
/// same list the side palette and the canvas spotlight read).
pub fn flow_app_catalogue() -> FlowAppCatalogue {
    FlowAppCatalogue { operators: flow_operator_catalogue_records(), sections: flow_palette_catalogue_sections(), extensions: flow_text_surfaces().as_ref().clone(), diagnostics: flow_extension_diagnostics().as_ref().clone() }
}

/// 🛍️ [`flow_app_catalogue`] as the canonical JSON an `ArtifactApp::app_catalogue_json` override
/// returns, SHARED: the catalogue is a pure projection of the extension registry, so it is built and
/// serialized exactly once per [`flow_extension_registry_generation`] and every app instance after
/// that clones an `Arc<str>` instead of re-deriving ~108 kB of operator records and re-serializing
/// them. Six panes of one component used to pay that six times over into one fixed guest linear
/// memory (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub fn flow_app_catalogue_json_shared() -> std::sync::Arc<str> {
    static CACHE: std::sync::LazyLock<std::sync::Mutex<Option<(u64, std::sync::Arc<str>)>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(None));
    let generation = flow_extension_registry_generation();
    let mut cache = CACHE.lock().expect("flow app catalogue cache");
    if let Some((cached_generation, json)) = cache.as_ref() {
        if *cached_generation == generation {
            return std::sync::Arc::clone(json);
        }
    }
    let json: std::sync::Arc<str> = std::sync::Arc::from(semio_framework_pack_json::to_json_string(&flow_app_catalogue()).into_boxed_str());
    *cache = Some((generation, std::sync::Arc::clone(&json)));
    json
}

/// 🛍️ [`flow_app_catalogue_json_shared`] as the owned `String` the `ArtifactApp::app_catalogue_json`
/// signature returns — ONE copy of the shared text per instance, never a rebuild.
pub fn flow_app_catalogue_json() -> String {
    flow_app_catalogue_json_shared().to_string()
}

/// 🌊️ Default LOD mode id for automatic camera-driven detail.
pub const FLOW_LOD_MODE_AUTOMATIC: &str = "automatic";

/// 🌊️ Mirrors a neural engine `VariadicSpec` onto the `ui_wgpu` `NodeGraphScene` wire record.
fn variadic_spec_to_node_graph_record(spec: &neural::VariadicSpec) -> semio_ui_declaration::ui::NodeGraphOperatorVariadicRecord {
    semio_ui_declaration::ui::NodeGraphOperatorVariadicRecord { slot_key: spec.slot_key.clone(), min: spec.min, max: spec.max }
}

/// 🌊️ Mirrors a neural engine `ChannelSpec` onto the `ui_wgpu` `NodeGraphScene` wire record —
/// `cardinality` rides as its already-serialized symbol string.
fn channel_spec_to_node_graph_record(spec: &ChannelSpec) -> semio_ui_declaration::ui::NodeGraphOperatorChannelRecord {
    semio_ui_declaration::ui::NodeGraphOperatorChannelRecord {
        code: spec.code.clone(),
        abbreviation: spec.abbreviation.clone(),
        name: spec.name.clone(),
        full_name: spec.full_name.clone(),
        operators: spec.operators.clone(),
        value_types: spec.value_types.clone(),
        item_types: spec.item_types.clone(),
        default_json: spec.default.as_ref().map(semio_framework_pack_json::to_json_string),
        label: spec.label.clone(),
        cardinality: spec.cardinality.symbol(),
    }
}

/// 🌊️ Mirrors a neural engine `OperatorInfo` catalogue entry onto the `ui_wgpu` `NodeGraphScene` wire record.
fn operator_info_to_node_graph_record(info: &OperatorInfo) -> semio_ui_declaration::ui::NodeGraphOperatorRecord {
    semio_ui_declaration::ui::NodeGraphOperatorRecord {
        id: info.id.clone(),
        extension: info.extension.clone(),
        name: info.name.clone(),
        abbreviation: info.abbreviation.clone(),
        icon: info.icon.clone(),
        summary: info.summary.clone(),
        inputs: info.inputs.iter().map(channel_spec_to_node_graph_record).collect(),
        outputs: info.outputs.iter().map(channel_spec_to_node_graph_record).collect(),
        variadic_input: info.variadic_input.as_ref().map(variadic_spec_to_node_graph_record),
        variadic_output: info.variadic_output.as_ref().map(variadic_spec_to_node_graph_record),
        group: info.group.clone(),
    }
}

/// 🌊️ Typed operator catalogue (module-grouped) for `NodeGraphScene.operators` seeding.
pub fn flow_operator_catalogue_records() -> Vec<semio_ui_declaration::ui::NodeGraphOperatorRecord> {
    flow_extension_registry().operator_infos().map(operator_info_to_node_graph_record).collect()
}

/// 🌊️ Inverse of `variadic_spec_to_node_graph_record`.
fn node_graph_record_to_variadic_spec(record: &semio_ui_declaration::ui::NodeGraphOperatorVariadicRecord) -> neural::VariadicSpec {
    neural::VariadicSpec { slot_key: record.slot_key.clone(), min: record.min, max: record.max }
}

/// 🌊️ Inverse of `channel_spec_to_node_graph_record`.
fn node_graph_record_to_channel_spec(record: &semio_ui_declaration::ui::NodeGraphOperatorChannelRecord) -> ChannelSpec {
    ChannelSpec {
        code: record.code.clone(),
        abbreviation: record.abbreviation.clone(),
        name: record.name.clone(),
        full_name: record.full_name.clone(),
        operators: record.operators.clone(),
        value_types: record.value_types.clone(),
        item_types: record.item_types.clone(),
        default: record.default_json.as_ref().and_then(|value| semio_framework_pack_json::from_json_str(value, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()),
        label: record.label.clone(),
        cardinality: neural::Cardinality::from_symbol(&record.cardinality).unwrap_or_default(),
        accepts_errors: false,
    }
}

/// 🌊️ Inverse of `operator_info_to_node_graph_record` — feeds `FlowHost::set_neuron_kind_infos`.
pub fn node_graph_operator_record_to_operator_info(record: &semio_ui_declaration::ui::NodeGraphOperatorRecord) -> OperatorInfo {
    OperatorInfo {
        id: record.id.clone(),
        extension: record.extension.clone(),
        name: record.name.clone(),
        abbreviation: record.abbreviation.clone(),
        icon: record.icon.clone(),
        summary: record.summary.clone(),
        inputs: record.inputs.iter().map(node_graph_record_to_channel_spec).collect(),
        outputs: record.outputs.iter().map(node_graph_record_to_channel_spec).collect(),
        variadic_input: record.variadic_input.as_ref().map(node_graph_record_to_variadic_spec),
        variadic_output: record.variadic_output.as_ref().map(node_graph_record_to_variadic_spec),
        group: record.group.clone(),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔌️built-in-ports.rs"]
mod builtin_port_tests;

// #endregion 🔖️Catalogue

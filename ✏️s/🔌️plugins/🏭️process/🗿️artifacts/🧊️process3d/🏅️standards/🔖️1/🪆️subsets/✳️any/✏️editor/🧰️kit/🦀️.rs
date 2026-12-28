//! 🧰️ Process3d editor kit: identifiers, the dispatch context, ui-value plumbing, the io ports and the installed machine
//! catalogs every command, mode and panel builds on.

extern crate semio_os_kernel as store;

//#region 🧩️Modules
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod process3d {
        #[path = "../🗣️terminology/🦀️.rs"]
        pub mod terminology;
    }
}
#[path = "🌳️piece-actions/🦀️.rs"]
pub mod piece_actions;
pub use piece_actions::*;
//#endregion 🧩️Modules

use semio_s_artifact_process_process3d_model::{snapshot::ContributedMachineCatalog, snapshot::MachineCatalog, snapshot::MachineCatalogs, snapshot::Process3dSnapshot, snapshot::ProcessMachinesTopicPayload, snapshot::WorkshopMachine};
use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, PROCESS3D_DEFAULT_UTILITY, PROCESS3D_WORKSHOP_CATALOG_MAX_UNIT_BYTES, workshop_catalog_bytes};
pub use semio_s_artifact_process_process3d_config::SharedUtf8;
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText as _;
use semio_framework::kernel::Effect;
use semio_plugin::{ActionDefinition, ActionKind, Fault, FaultCode, FaultOrigin, GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, MediaClass, MediaForm, MediaType, MergeMode, SelectionMethod, SelectionMode, SelectionSpec};
use semio_ui_locale::{Label, LocalizedLabel};
use pack::snapshot::ArtifactPack;

/// 🎯️ Identifies a shown piece or attachment, or a canonical unsigned 32-bit face owned by one (`{piece}.face.{n}`).
pub fn workpiece_target(shown: &[String], id: &str) -> bool {
    shown.iter().any(|piece| id == piece || id.strip_prefix(piece.as_str()).and_then(|suffix| suffix.strip_prefix(".face.")).is_some_and(is_canonical_face_index))
}

/// 🔢️ Whether `face` spells an unsigned 32-bit face index canonically: ASCII digits only, no leading zero, within range.
pub fn is_canonical_face_index(face: &str) -> bool {
    !face.is_empty() && (face.len() == 1 || !face.starts_with('0')) && face.bytes().all(|byte| byte.is_ascii_digit()) && face.parse::<u32>().is_ok()
}

//#region 🔖️Constants
pub const PROCESS_3D_PLAY_APP_ID: &str = "process3d-play";
pub const PROCESS_3D_PLAY_CONTROLLER_ID: &str = "s.process.process3d@1/*#editor";
/// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): the app's sole interaction domain — the
/// stock, every process step, and every installed workshop machine share the "object" granularity
/// (as their raw ids / `"machine:{id}"`), the processed mesh's picked faces use "face" (u32 ids
/// stringified at the `InteractionTarget` boundary). Flat hierarchy: no cross-object parent/child
/// structure to declare a topology for.
pub const PROCESS3D_INTERACTION_DOMAIN: &str = "geometry";
/// 🎯️ The granularity every stock / step / workshop-machine row picks at — the domain's default and
/// the one the workpiece canvas reports for an instance hit, so a tree row and a canvas click land on
/// the same target.
pub const PROCESS3D_GRANULARITY_OBJECT: &str = "object";
/// 🎯️ …and the mesh-face granularity only the canvas produces (u32 face ids, stringified at the
/// `InteractionTarget` boundary). No tree row is a face.
pub const PROCESS3D_GRANULARITY_FACE: &str = "face";
/// 🕹️ Owned snapshot of `InteractionView::selection(PROCESS3D_INTERACTION_DOMAIN).ids`, read once per
/// dispatch by `ArtifactEditor::handle` and threaded through `Process3dDispatchCtx` to the one command
/// handler that needs it (`remove_selected_step`) — mirrors `📐️cad`'s own `CadInteractionSnapshot`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Process3dInteractionSnapshot {
    pub ids: Vec<String>,
}
/// 🕹️ `app_commands!`'s `ctx` payload — every command handler now takes this fourth parameter (most
/// ignore it via `_ctx`), see `🔖️KeyedAndContextualForms` in the SDK's `app_commands!` doc comment.
pub struct Process3dDispatchCtx<'view> {
    pub interaction: Process3dInteractionSnapshot,
    pub view_state: Option<&'view semio_plugin::ViewModel>,
}
impl Process3dDispatchCtx<'_> {
    pub fn view_state(&self) -> Result<&semio_plugin::ViewModel, Fault> {
        self.view_state.ok_or_else(|| Fault::from("process3d command requires host view context"))
    }

    /// 🗣️ The label set of the host view's locale and terminology, native English before the first host view exists.
    pub fn labels(&self) -> &'static editor::process3d::terminology::Process3dLabels {
        self.view_state.map_or(&editor::process3d::terminology::Process3dLabels::NATIVE_EN, editor::process3d::terminology::process3d_labels)
    }

    /// 🌐️ The locale of the host view, English before the first host view exists.
    pub fn locale(&self) -> semio_ui_locale::Locale {
        self.view_state.map_or(semio_ui_locale::Locale::En, |view| view.locale)
    }

    pub fn active_utility(&self) -> Result<&str, Fault> {
        Ok(self.view_state()?.active_utility_id.as_deref().filter(|utility| !utility.is_empty()).unwrap_or(PROCESS3D_DEFAULT_UTILITY))
    }
}
/// 🕹️ The `"geometry"` domain declaration: object granularity (stock/step/machine ids, the domain
/// default) plus face granularity (u32 mesh face ids, stringified at the `InteractionTarget`
/// boundary). Flat hierarchy — no cross-object parent/child structure.
pub fn process3d_interaction_definition() -> InteractionDefinition {
    InteractionDefinition {
        id: PROCESS3D_INTERACTION_DOMAIN.into(),
        label: LocalizedLabel::native("Geometry", "Geometrie"),
        granularities: vec![
            GranularityDefinition { id: PROCESS3D_GRANULARITY_OBJECT.into(), label: LocalizedLabel::native("Object", "Objekt"), icon_id: "box".into() },
            GranularityDefinition { id: PROCESS3D_GRANULARITY_FACE.into(), label: LocalizedLabel::native("Face", "Fläche"), icon_id: "square".into() },
        ],
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec::default(),
        selection: SelectionSpec { modes: vec![SelectionMode::Single, SelectionMode::Multiple], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: false, broadcast: true },
    }
}
/// 🎬️ Shares its id with `crate::examples::ID`, the registered demo example (the timber beam joinery
/// document) the react shell's picker dispatches back through `setActiveExample`.
pub const PROCESS3D_EXAMPLE_DEMO: &str = "demo";
pub const PROCESS3D_EXAMPLE_PLATE: &str = "drilled-plate";
/// 🌲️ Shares its id with `crate::examples::concrete_forest::ID`, the registered example the react
/// shell's picker dispatches back through `setActiveExample`.
pub const PROCESS3D_EXAMPLE_CONCRETE_FOREST: &str = "concrete-forest";
/// 🎯️ An `ActionDescriptor` addressed at this app — the single factory every taxonomy node's chrome
/// (`☑️options/*`, `📌️panels/*`, `🎮️commands/*`) builds its `on_change`/item actions with.
pub fn process3d_action(action: &str, args: Option<semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    semio_plugin::ActionFactory::new(PROCESS_3D_PLAY_CONTROLLER_ID).action(action, args)
}

pub use semio_ui_contract::TREE_ROW_REORDER_MIME;

/// 🪝️ Encodes the stable document and step identities carried by a timeline drag.
pub fn process3d_step_drag_payload(document_id: &str, step_id: &str) -> String {
    semio_framework_pack_json::to_json_string(&semio_framework_pack_json::json!({ "documentId": document_id, "stepId": step_id }))
}

/// 🧱️ Admits one fixed UI text action value without JSON staging.
pub fn ui_value_text(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    semio_plugin::UiText::try_from_str(value.as_ref()).map(semio_plugin::UiValue::Text).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI text admission failed"))
}
/// 🔘️ Admits one boolean UI action value.
pub fn ui_value_bool(value: bool) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Bool(value)
}
/// 🔢️ Admits one numeric UI action value.
pub fn ui_value_number(value: impl Into<f64>) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Number(value.into())
}
/// 📚️ Admits one fixed UI list action value without dynamic staging.
pub fn ui_value_list(values: impl IntoIterator<Item = semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list admission failed"))?;
    for value in values {
        builder.push(value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list item admission failed"))?;
    }
    Ok(semio_plugin::UiValue::List(builder.finish()))
}
/// 🗺️ Admits one ordered fixed UI map action value without JSON staging.
pub fn ui_value_map(values: impl IntoIterator<Item = (&'static str, semio_plugin::UiValue)>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map admission failed"))?;
    for (key, value) in values {
        builder.push(key.to_owned(), value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map entry admission failed"))?;
    }
    Ok(semio_plugin::UiValue::Map(builder.finish()))
}
/// 🏷️ Admits resolved app text into the semantic UI contract.
pub fn ui_label(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(value.as_ref()).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI label admission failed"))
}
/// 📇️ A non-palette action declaration (dispatched by UI wiring/keybindings, never surfaced in the
/// command palette) with the given execution kind.
pub fn internal_action(id: &str, label: impl Into<LocalizedLabel>, kind: ActionKind) -> ActionDefinition {
    ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog(id, label, kind) }
}
/// 🎛️ A non-palette whole-artifact command declaration (dispatched by UI wiring and agents, never surfaced
/// in the command palette) with the given execution kind, grouped under the footer `category`.
pub fn internal_command(id: &str, label: impl Into<LocalizedLabel>, category: &str, kind: ActionKind) -> semio_plugin::CommandDefinition {
    semio_plugin::CommandDefinition::bounded_catalog(id, label, category, kind).with_in_palette(false)
}

/// 🎨️ `tree_item_with_action` (SDK)? carries no icon slot, so this app-wide wrapper layers `icon_id` on
/// top via struct-update syntax — shared by the `🛍️catalogue` and `🛠️workshop` panels.
pub fn iconed_tree_item_with_action(
    id: impl AsRef<str>,
    label: impl AsRef<str>,
    icon_id: &str,
    action: semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)>,
) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut node = semio_plugin::tree_item_with_action(id, ui_label(label)?, None, action?)?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.icon = Some(semio_plugin::UiText::try_from_str(icon_id).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.tree-item.icon", "fixed tree-item icon admission failed"))?);
    }
    Ok(node)
}
/// 🔁️ Builds a `Effect::LoadDocument` for `document` — the sanctioned non-history "replace the
/// whole document" gesture (`ArtifactStore::reset`, applied host-side) every wholesale document-swap
/// command (`🎮️commands/🗿️artifact`, `🎮️commands/🪵️stock`, `🎮️commands/📤️media`, `import_media`'s
/// `geometry:in`) uses instead of the banned whole-snapshot mutation. The spr is a fresh, edit-free
/// op-log (`store::os_store::text_format::empty_document_spr`, the `🏗️fem` shape) — never a live `ArtifactEnvelope` minted
/// just to print it: such an envelope owns a bounded retirement authority, and dropping it at the end
/// of this function trapped the guest (`artifact envelope terminal shell reached Drop before its
/// app-owned bounded retirement authority detached every nested owner`) the moment the react shell
/// dispatched its boot `setActiveExample`.
pub fn reset_process3d_document_effect(document: &Process3dSnapshot) -> Effect {
    let pack = <Process3dSnapshot as ArtifactPack>::encode_pack(document);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("process3d", semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA));
    Effect::LoadDocument { pack, spr }
}
/// 🚨 Typed host-action decoding fault with one stable app-specific code.
pub fn process3d_action_fault(action: &str, detail: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new("process3d.action.invalid"), format!("action '{action}': {}", detail.into()))
}
/// 📢️ The localized en and de notices of this editor's user-reachable refusals (design §20.12): the one source of every refusal text, resolved by fault code with `{name}` placeholders filled from the fault's params.
pub fn process3d_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        vec![
            ("process3d.capability.missing", LocalizedLabel::native("Choose an installed machine and capability.", "Eine installierte Maschine und Fähigkeit angeben.")),
            ("process3d.wall-saw.hold-required", LocalizedLabel::native("Choose a concrete panel and author its rail and supports.", "Betonplatte, Schiene und Auflagen angeben.")),
            ("process3d.wall-saw.invalid", LocalizedLabel::native("Check the concrete panel, rail and support geometry.", "Betonplatte, Schiene und Auflagen prüfen.")),
            ("process3d.wall-chaser.invalid", LocalizedLabel::native("Choose an unobstructed concrete top-face datum.", "Einen freien Bezugspunkt auf der Betonoberseite wählen.")),
            ("process3d.biscuit-joiner.invalid", LocalizedLabel::native("Choose the timber edge at the blade height.", "Die Holzkante auf Blatthöhe wählen.")),
            ("process3d.curing-compound.invalid", LocalizedLabel::native("Select fresh concrete, confirm the ready surface and choose a spray path that fits.", "Frischbeton wählen, die bereite Oberfläche bestätigen und eine passende Sprühbahn wählen.")),
            ("process3d.floor-saw.invalid", LocalizedLabel::native("Check the concrete slab, assumed wheel supports and travel.", "Betonplatte, angenommene Radauflagen und Fahrweg prüfen.")),
            ("process3d.forstner-bore.invalid", LocalizedLabel::native("Choose an unobstructed position on the timber top face.", "Eine freie Position auf der Holzoberseite wählen.")),
            ("process3d.diamond-power.supports-required", LocalizedLabel::native("Specify two existing support members.", "Zwei bestehende Auflagen angeben.")),
            ("process3d.diamond-power.invalid", LocalizedLabel::native("Check concrete, supports and cutting path.", "Beton, Auflagen und Trennweg prüfen.")),
            ("process3d.action.invalid", LocalizedLabel::native("This action's arguments are not valid.", "Die Argumente dieser Aktion sind ungültig.")),
            ("process3d.contributions.too-large", LocalizedLabel::native("The extension \"{extension}\" was not installed: its contribution needs {bytes} bytes, more than the {maximum} bytes one command may carry.", "Die Erweiterung \"{extension}\" wurde nicht installiert: Ihr Beitrag braucht {bytes} Bytes, mehr als die {maximum} Bytes, die ein Befehl tragen darf.")),
            ("process3d.media.export", LocalizedLabel::native("The model cannot be exported.", "Das Modell lässt sich nicht exportieren.")),
            ("process3d.media.import", LocalizedLabel::native("The file cannot be imported.", "Die Datei lässt sich nicht importieren.")),
            ("process3d.media.loss.history", LocalizedLabel::native("{format} keeps only the finished shape: the workshop and the process steps are not saved.", "{format} enthält nur die fertige Form: Werkstatt und Bearbeitungsschritte werden nicht gespeichert.")),
            ("process3d.media.loss.material", LocalizedLabel::native("{format} does not keep the stock material \"{material}\".", "{format} speichert das Rohteilmaterial „{material}“ nicht.")),
            ("process3d.media.loss.tessellated", LocalizedLabel::native("{format} stores triangles: curved surfaces are approximated.", "{format} speichert Dreiecke: Gekrümmte Flächen werden angenähert.")),
            ("process3d.media.loss.pieces", LocalizedLabel::native("{format} writes the {count} pieces as one mesh.", "{format} schreibt die {count} Teile als ein Netz.")),
            ("process3d.media.loss.picture", LocalizedLabel::native("A PNG shows the workpiece from one fixed view; it holds no geometry.", "Ein PNG zeigt das Werkstück aus einer festen Ansicht; es enthält keine Geometrie.")),
            ("process3d.media.loss.display-only", LocalizedLabel::native("The mesh is not a closed solid: it is shown but cannot be machined.", "Das Netz ist kein geschlossener Körper: Es wird angezeigt, kann aber nicht bearbeitet werden.")),
            ("process3d.media.loss.attributes", LocalizedLabel::native("Colours, texture coordinates and materials of the file were not imported.", "Farben, Texturkoordinaten und Materialien der Datei wurden nicht importiert.")),
            ("process3d.media.loss.non-surface", LocalizedLabel::native("{count} points or lines without a surface were not imported.", "{count} Punkte oder Linien ohne Fläche wurden nicht importiert.")),
            ("process3d.media.loss.entities", LocalizedLabel::native("{count} drawing entities without a surface were not imported: {kinds}.", "{count} Zeichnungselemente ohne Fläche wurden nicht importiert: {kinds}.")),
            ("process3d.media.loss.presentation", LocalizedLabel::native("Names, colours and layers of the STEP file were not imported.", "Namen, Farben und Ebenen der STEP-Datei wurden nicht importiert.")),
            ("process3d.media.too-large", LocalizedLabel::native("Select a model file up to {bytes} bytes.", "Eine Modelldatei mit höchstens {bytes} Bytes wählen.")),
            ("process3d.media.invalid-data", LocalizedLabel::native("The model file could not be decoded: {cause}", "Die Modelldatei konnte nicht gelesen werden: {cause}")),
            ("process3d.media.unsupported-format", LocalizedLabel::native("Select a STEP, glTF, GLB, OBJ, STL, PLY, DWG, DXF, JSON, or TXT file.", "Eine STEP-, glTF-, GLB-, OBJ-, STL-, PLY-, DWG-, DXF-, JSON- oder TXT-Datei wählen.")),
            ("process3d.media.unsupported-step-units", LocalizedLabel::native("The STEP model must declare one supported metric length unit.", "Das STEP-Modell muss eine unterstützte metrische Längeneinheit angeben.")),
            ("process3d.media.missing-solid", LocalizedLabel::native("The model does not contain a closed solid.", "Das Modell enthält keinen geschlossenen Körper.")),
            ("process3d.media.multiple-solids", LocalizedLabel::native("Select a model file with one closed solid for the workpiece.", "Eine Modelldatei mit genau einem geschlossenen Körper als Werkstück wählen.")),
            ("process3d.stock.brep-budget", LocalizedLabel::native("The exact imported geometry exceeds the document's solid budget of {maximum} bytes.", "Die exakt importierte Geometrie überschreitet das Körperbudget des Dokuments von {maximum} Bytes.")),
            ("process3d.stock.mesh-budget", LocalizedLabel::native("The imported mesh exceeds the document geometry budget of {maximum} bytes.", "Das importierte Netz überschreitet das Geometriebudget des Dokuments von {maximum} Bytes.")),
            ("process3d.envelope.text-limit", LocalizedLabel::native("A text in the document is longer than {maximum} bytes.", "Ein Text im Dokument ist länger als {maximum} Bytes.")),
            ("process3d.envelope.items-limit", LocalizedLabel::native("The document holds more than {maximum} items.", "Das Dokument enthält mehr als {maximum} Elemente.")),
            ("process3d.envelope.bytes-limit", LocalizedLabel::native("The document exceeds its size limit of {maximum} bytes.", "Das Dokument überschreitet seine Größengrenze von {maximum} Bytes.")),
            ("process3d.envelope.config-limit", LocalizedLabel::native("The editor settings exceed their size limit.", "Die Editoreinstellungen überschreiten ihre Größengrenze.")),
            ("process3d.envelope.lane-refused", LocalizedLabel::native("These settings cannot be stored in this history lane.", "Diese Einstellungen lassen sich in dieser Verlaufsspur nicht speichern.")),
            ("process3d.mutation.refused", LocalizedLabel::native("The document's own rules refused this edit.", "Die eigenen Regeln des Dokuments haben diese Änderung abgelehnt.")),
            ("process3d.mutation.inapplicable", LocalizedLabel::native("This edit does not apply to the current document.", "Diese Änderung lässt sich auf das aktuelle Dokument nicht anwenden.")),
            ("process3d.envelope.mutation-limit", LocalizedLabel::native("This edit exceeds the document's size limit of {maximum} bytes.", "Diese Änderung überschreitet die Größengrenze des Dokuments von {maximum} Bytes.")),
            ("process3d.capability.stock-limit", LocalizedLabel::native("This stock does not satisfy the machine's limits for this operation.", "Das Rohteil erfüllt die Grenzen der Maschine für diese Operation nicht.")),
            ("process3d.stock.display-only", LocalizedLabel::native("This stock is a display-only mesh; load a closed solid to add process steps.", "Dieses Rohteil ist nur ein Anzeigenetz; für Prozessschritte ein geschlossenes Volumenmodell laden.")),
            ("process3d.step.input-unavailable", LocalizedLabel::native("Piece \"{id}\" does not exist or is already processed by another step.", "Teil \"{id}\" existiert nicht oder wird bereits von einem anderen Schritt bearbeitet.")),
            ("process3d.step.missing", LocalizedLabel::native("Step \"{id}\" does not exist.", "Schritt \"{id}\" existiert nicht.")),
            ("process3d.mutation.target-missing", LocalizedLabel::native("The step or machine this edit targets no longer exists.", "Der Schritt oder die Maschine, auf die sich diese Änderung bezieht, existiert nicht mehr.")),
            ("process3d.mutation.duplicate-id", LocalizedLabel::native("A step or machine with this id already exists.", "Ein Schritt oder eine Maschine mit dieser Kennung existiert bereits.")),
            ("process3d.mutation.input-invalid", LocalizedLabel::native("A step cannot take this piece as input: it is unknown, already consumed, or produced by a later step.", "Ein Schritt kann dieses Teil nicht als Eingang nehmen: Es ist unbekannt, bereits verbraucht oder entsteht erst in einem späteren Schritt.")),
            ("process3d.mutation.read-invalid", LocalizedLabel::native("A step cannot read this piece: it is unknown, already consumed, or not yet produced.", "Ein Schritt kann dieses Teil nicht lesen: Es ist unbekannt, bereits verbraucht oder noch nicht entstanden.")),
            ("process3d.mutation.routed-pass-invalid", LocalizedLabel::native("This routed pass is not valid for the step's input.", "Dieser Fräsgang ist für den Eingang des Schritts nicht gültig.")),
            ("process3d.stock.invalid-dimension", LocalizedLabel::native("Stock dimensions must name an existing dimension and be finite and positive.", "Rohteilmaße müssen ein vorhandenes Maß benennen sowie endlich und positiv sein.")),
            ("process3d.stock.invalid-pose", LocalizedLabel::native("The stock position and rotation must be finite.", "Position und Drehung des Rohteils müssen endlich sein.")),
        ]
    });
    &NOTICES
}
/// 🗣️ The text of one declared notice in `locale` with its `{name}` placeholders filled; the code itself when no notice declares it.
pub fn process3d_notice_text(code: &str, params: &[(&str, String)], locale: semio_ui_locale::Locale) -> String {
    let template = process3d_fault_notices().iter().find(|(known, _)| *known == code).map_or_else(|| code.to_owned(), |(_, label)| label.resolve(semio_ui_locale::Terminology::Native, locale).to_string());
    params.iter().fold(template, |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}
/// 🧯️ A fault of one declared notice: the English notice text with the params filled in is the diagnostic message, and the code plus params let the shell render the user's locale.
pub fn process3d_notice_fault(code: &str, params: &[(&str, String)]) -> Fault {
    let mut fault = params.iter().fold(Fault::new(FaultOrigin::App, FaultCode::new(code), String::new()), |fault, (name, value)| fault.with_param(*name, value.clone()));
    let template = process3d_fault_notices().iter().find(|(known, _)| *known == code).map_or_else(|| code.to_owned(), |(_, label)| label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string());
    fault.message = semio_framework::fill_fault_notice(&template, fault.params.as_deref()).unwrap_or(template);
    fault
}
//#endregion 🔖️Constants
//#region 🔧️Behavior
//#endregion 🔧️Behavior
//#region 🔧️Behavior
//#endregion 🔧️Behavior
//#region 🔧️Behavior
pub const PROCESS_CONTRIBUTION_MAX_BYTES: usize = 1024 * 1024;
pub const PROCESS_CONTRIBUTION_MAX_DEPTH: usize = 32;
pub const PROCESS_CONTRIBUTION_MAX_ITEMS: usize = 64 * 1024;
/// 📏️ Longest JSON string one contribution payload may carry. The localized `machinesJson` of the four
/// shipped `process-extension-*` bundles is 48 / 56 / 72 / 74 KB (measured 2026-12-07); a bound below the
/// largest silently refuses its catalog and the workshop shows built-ins only.
pub const PROCESS_CONTRIBUTION_MAX_STRING_BYTES: usize = 256 * 1024;

/// 🏭️ Installs the complete host-scoped Workshop catalog for the addressed Process app.
pub const PROCESS3D_WORKSHOP_CATALOG_COMMAND: &str = "installWorkshopCatalog";
const WORKSHOP_CATALOG_INPUT_BYTES: usize = 8 * 1024 * 1024;
const WORKSHOP_CATALOG_INPUT_ENTRIES: usize = 512;
const WORKSHOP_CATALOG_LEASE_BYTES: usize = 8 * std::mem::size_of::<usize>();

/// 📥️ Receives the typed host contribution array under the mounted app's original custody.
pub static PROCESS3D_ORIGINAL_WORKSHOP_CATALOG: semio_plugin::OriginalHostConfigurationDeclaration<Process3dConfigMutation> = semio_plugin::OriginalHostConfigurationDeclaration {
    maximum_input_bytes: WORKSHOP_CATALOG_INPUT_BYTES,
    maximum_output_bytes: semio_s_artifact_process_process3d_config::PROCESS3D_WORKSHOP_CATALOG_MAX_BYTES
        - semio_s_artifact_process_process3d_config::PROCESS3D_WORKSHOP_CATALOG_MAX_UNITS * WORKSHOP_CATALOG_LEASE_BYTES,
    projection: semio_plugin::OriginalHostConfigurationProjection::ContributionEntries(semio_plugin::OriginalContributionProjection {
        maximum_depth: PROCESS_CONTRIBUTION_MAX_DEPTH,
        maximum_items: PROCESS_CONTRIBUTION_MAX_ITEMS,
        maximum_string_bytes: PROCESS3D_WORKSHOP_CATALOG_MAX_UNIT_BYTES - WORKSHOP_CATALOG_LEASE_BYTES,
        topic: "process.machines",
        app_id: PROCESS_3D_PLAY_APP_ID,
        payload_fields: &["appId", "moduleId", "label", "iconId", "machinesJson"],
        excluded_module_ids: &[],
        require_complete_output: true,
        deduplicate_modules: false,
        maximum_modules: semio_s_artifact_process_process3d_config::PROCESS3D_WORKSHOP_CATALOG_MAX_UNITS,
    }),
    mutation: semio_plugin::OriginalHostConfigurationMutation::Entries(|entries| {
        Process3dConfigMutation::SetWorkshopCatalog(semio_s_artifact_process_process3d_config::Process3dConfigSetWorkshopCatalog { entries })
    }),
};

/// 📝️ Declares the named array accepted at the app's original host command boundary.
pub fn workshop_catalog_command_definition() -> semio_plugin::CommandDefinition {
    use semio_framework::manifest::ArgSchema;
    use semio_plugin::{ActionArgDef, CommandDefinition};
    let topic = ActionArgDef::object(
        "topicContribution",
        LocalizedLabel::native("Topic Contribution", "Themenbeitrag"),
        vec![
            ActionArgDef::text("topic", LocalizedLabel::native("Topic", "Thema")).required(),
            ActionArgDef::any("payload", LocalizedLabel::native("Payload", "Nutzdaten")).required(),
        ],
    ).required();
    let entries = ActionArgDef::with_schema(
        "entries",
        LocalizedLabel::native("Workshop Catalog Entries", "Werkstattkatalogeinträge"),
        ArgSchema::Array {
            items: Box::new(ArgSchema::Object {
                fields: vec![ActionArgDef::text("pluginId", LocalizedLabel::native("Plugin", "Plugin")).required(), topic],
            }),
            min_items: None,
            max_items: Some(WORKSHOP_CATALOG_INPUT_ENTRIES as _),
        },
    ).required();
    CommandDefinition::resumable_framework(
        PROCESS3D_WORKSHOP_CATALOG_COMMAND,
        LocalizedLabel::native("Install Workshop Catalog", "Werkstattkatalog installieren"),
        "host",
        "box",
        ActionKind::View,
    ).with_in_palette(false).with_args([entries])
}

pub fn process_json_envelope_is_bounded(input: &str) -> bool {
    process_json_extent_is_bounded(input, PROCESS_CONTRIBUTION_MAX_BYTES, PROCESS_CONTRIBUTION_MAX_STRING_BYTES)
}

fn process_json_extent_is_bounded(input: &str, maximum_bytes: usize, maximum_string_bytes: usize) -> bool {
    if input.len() > maximum_bytes {
        return false;
    }
    let mut depth = 0usize;
    let mut items = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut string_bytes = 0usize;
    let mut in_scalar = false;
    for byte in input.bytes() {
        if in_string {
            if escaped {
                string_bytes = string_bytes.saturating_add(1);
                escaped = false;
            } else if byte == b'\\' {
                string_bytes = string_bytes.saturating_add(1);
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            } else {
                string_bytes = string_bytes.saturating_add(1);
            }
            if string_bytes > maximum_string_bytes {
                return false;
            }
            continue;
        }
        if in_scalar {
            if byte.is_ascii_whitespace() || matches!(byte, b',' | b']' | b'}') {
                in_scalar = false;
            } else {
                continue;
            }
        }
        match byte {
            b'"' => {
                items = items.saturating_add(1);
                in_string = true;
                string_bytes = 0;
            }
            b'{' | b'[' => {
                items = items.saturating_add(1);
                depth = depth.saturating_add(1);
                if depth > PROCESS_CONTRIBUTION_MAX_DEPTH {
                    return false;
                }
            }
            b'}' | b']' => {
                let Some(next) = depth.checked_sub(1) else {
                    return false;
                };
                depth = next;
            }
            b':' | b',' => {}
            byte if byte.is_ascii_whitespace() => {}
            _ => {
                items = items.saturating_add(1);
                in_scalar = true;
            }
        }
        if items > PROCESS_CONTRIBUTION_MAX_ITEMS {
            return false;
        }
    }
    !in_string && !escaped && depth == 0
}
// 🚫️async: E1 pure — bounded JSON decode into operation-owned values, zero suspension points.
// `TopicContribution::decode` itself is still `fn` in
// `🧰️framework/🔨️modules/🛂️manifest/🦀️.rs` (out of this packet's path_scope); bridged via
// `semio_os_kernel::io::resolve_ready` (see `imperative_extension_sdk`'s identical bridge and this
// packet's lease-request for the SDK owner to revert `decode` to sync directly).
/// 🧩️ Distils one delivery unit of a host pack down to what THIS app can install: the `process.machines` entries
/// addressed to it, in host order, while the re-encoded unit still fits `maximum_bytes`. Linear: each entry is
/// encoded once. An addressed entry that does not fit is never dropped silently — see [`contribution_refusals`].
///
/// ⚖️ The app retains the roster it can act on, never the host's whole pack. A pack is cut from the
/// receiver's whole `consumes` closure — for the demonstrator that is `cad.computer` and
/// `sourcing.module` as well — and the host delivers it in bounded units; distilling at the
/// app boundary is what makes the two compatible (the `sourcing.module` lane's own precedent).
pub fn installable_contributions(contributions_json: &str, maximum_bytes: usize) -> String {
    let (kept, _) = addressed_contributions(contributions_json, maximum_bytes);
    if kept.is_empty() { "[]".to_string() } else { format!("[{}]", kept.join(",")) }
}
/// 🚧️ One addressed contribution the unit cannot carry: its extension and the encoded size it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContributionRefusal {
    pub extension: String,
    pub bytes: usize,
}
/// 🚧️ The addressed entries [`installable_contributions`] cannot keep within `maximum_bytes`, named by extension.
pub fn contribution_refusals(contributions_json: &str, maximum_bytes: usize) -> Vec<ContributionRefusal> {
    addressed_contributions(contributions_json, maximum_bytes).1
}
/// 🧯️ The localized refusal of a contribution too large for one command (`process3d.contributions.too-large`, en and de), naming its extension.
pub fn contribution_refusal_fault(refusal: &ContributionRefusal, maximum_bytes: usize) -> Fault {
    process3d_notice_fault("process3d.contributions.too-large", &[("extension", refusal.extension.clone()), ("bytes", refusal.bytes.to_string()), ("maximum", maximum_bytes.to_string())])
}
/// 📏️ The `setContributions` command wire around an empty `json` — the Rust twin of the TS `commandFrameBytes` in `🧾️contributions-json`.
const CONTRIBUTIONS_COMMAND_FRAME_BYTES: usize = r#"["setContributions",{"json":"","unit":99999,"unitCount":99999}]"#.len();
/// 📦️ A pack cut into bounded delivery units plus the entries refused — the Rust twin of the TS `splitContributionsPack`, pinned equal by `🧪️tests/🧫️fixtures/🔣️.json` of `🧾️contributions-json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContributionDelivery {
    pub units: Vec<String>,
    pub refused: Vec<ContributionRefusal>,
}
fn json_escaped_bytes(text: &str) -> usize {
    text.chars().map(|c| match c { '"' | '\\' | '\u{8}' | '\u{c}' | '\n' | '\r' | '\t' => 2, c if (c as u32) < 0x20 => 6, c => c.len_utf8() }).sum()
}
fn top_level_elements(json: &str) -> Vec<&str> {
    let (mut elements, mut depth, mut start, mut in_string, mut escaped) = (Vec::new(), 0usize, None::<usize>, false, false);
    for (index, byte) in json.bytes().enumerate() {
        if in_string {
            if escaped { escaped = false } else if byte == b'\\' { escaped = true } else if byte == b'"' {
                in_string = false;
                if depth == 1 { if let Some(from) = start.take() { elements.push(&json[from..=index]) } }
            }
            continue;
        }
        match byte {
            b'"' | b'[' | b'{' => {
                if depth == 1 && start.is_none() { start = Some(index) }
                if byte == b'"' { in_string = true } else { depth += 1 }
            }
            b']' | b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 1 { if let Some(from) = start.take() { elements.push(&json[from..=index]) } }
                else if depth == 0 { if let Some(from) = start.take() { elements.push(json[from..index].trim_end()) } }
            }
            b',' if depth == 1 => { if let Some(from) = start.take() { elements.push(json[from..index].trim_end()) } }
            byte if depth == 1 && start.is_none() && byte > b' ' => start = Some(index),
            _ => {}
        }
    }
    elements
}
/// ✂️ Cuts a scoped pack into bounded delivery units: greedy, in host order, whole entries only, every unit's `setContributions` command wire within `cap_bytes`.
/// An entry that alone exceeds the cap is refused by extension, never dropped; an empty pack yields no unit.
pub fn split_contribution_units(contributions_json: &str, cap_bytes: usize) -> ContributionDelivery {
    let frame = CONTRIBUTIONS_COMMAND_FRAME_BYTES + 2;
    let (mut units, mut refused, mut batch, mut batch_bytes) = (Vec::new(), Vec::new(), Vec::<&str>::new(), frame);
    for text in top_level_elements(contributions_json) {
        let bytes = json_escaped_bytes(text);
        if frame + bytes > cap_bytes {
            let extension = semio_framework::parse_contributions(&format!("[{text}]")).into_iter().next().map_or_else(String::new, |entry| entry.plugin_id);
            refused.push(ContributionRefusal { extension, bytes: frame + bytes });
            continue;
        }
        let added = bytes + usize::from(!batch.is_empty());
        if batch_bytes + added > cap_bytes {
            units.push(format!("[{}]", batch.join(",")));
            batch.clear();
            batch_bytes = frame;
        }
        batch_bytes += bytes + usize::from(!batch.is_empty());
        batch.push(text);
    }
    if !batch.is_empty() { units.push(format!("[{}]", batch.join(","))) }
    ContributionDelivery { units, refused }
}
fn addressed_contributions(contributions_json: &str, maximum_bytes: usize) -> (Vec<String>, Vec<ContributionRefusal>) {
    let mut kept: Vec<String> = Vec::new();
    let mut refused: Vec<ContributionRefusal> = Vec::new();
    if !process_json_envelope_is_bounded(contributions_json) {
        return (kept, refused);
    }
    let mut bytes = 2usize;
    for entry in semio_framework::parse_contributions(contributions_json) {
        let addressed = entry
            .topic_contribution
            .as_ref()
            .filter(|topic| topic.topic == "process.machines")
            .and_then(|topic| topic.decode::<ProcessMachinesTopicPayload>().ok())
            .is_some_and(|payload| payload.app_id == PROCESS_3D_PLAY_APP_ID);
        if !addressed {
            continue;
        }
        let encoded = semio_framework_pack_json::to_json_string(&entry);
        let next = bytes + encoded.len() + usize::from(!kept.is_empty());
        if next > maximum_bytes {
            refused.push(ContributionRefusal { extension: entry.plugin_id.clone(), bytes: encoded.len() + 2 });
            continue;
        }
        bytes = next;
        kept.push(encoded);
    }
    (kept, refused)
}
fn contributed_machine_catalogs(contributions_json: &str) -> Vec<ContributedMachineCatalog> {
    let maximum = PROCESS3D_WORKSHOP_CATALOG_MAX_UNIT_BYTES;
    if !process_json_extent_is_bounded(contributions_json, maximum, maximum) {
        return Vec::new();
    }
    let mut catalogs = Vec::new();
    for entry in semio_framework::parse_contributions(contributions_json) {
        let Some(payload) = entry.topic_contribution.as_ref().filter(|topic| topic.topic == "process.machines").and_then(|topic| topic.decode::<ProcessMachinesTopicPayload>().ok()) else {
            continue;
        };
        let (app_id, module_id, label, icon_id, machines_json) = (payload.app_id, payload.module_id, payload.label, payload.icon_id, payload.machines_json);
        if app_id != PROCESS_3D_PLAY_APP_ID {
            continue;
        }
        if !process_json_extent_is_bounded(&machines_json, maximum, maximum) {
            continue;
        }
        let Ok(machines) = semio_framework_pack_json::from_json_str::<Vec<WorkshopMachine>>(&machines_json, semio_framework_pack_json::JsonMemberPolicy::Reject) else {
            continue;
        };
        if machines.len() > PROCESS_CONTRIBUTION_MAX_ITEMS {
            continue;
        }
        catalogs.push(ContributedMachineCatalog::new(module_id, label, icon_id, machines));
    }
    catalogs
}
static CATALOG_DECODES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// 🔢️ How many contribution packs this process has decoded into catalogs — the work counter latency laws bound across renders.
pub fn catalog_decodes() -> usize {
    CATALOG_DECODES.load(std::sync::atomic::Ordering::Relaxed)
}

struct WorkshopCatalogMemo {
    lease_ids: Vec<u64>,
    decoded: std::sync::OnceLock<std::sync::Arc<Vec<MachineCatalogs>>>,
}

fn decode_workshop_catalogs(units: &[SharedUtf8]) -> std::sync::Arc<Vec<MachineCatalogs>> {
    CATALOG_DECODES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut catalogs: Vec<MachineCatalogs> = Vec::new();
    for contributed in units.iter().flat_map(|unit| contributed_machine_catalogs(unit.as_str())) {
        if let Some(index) = catalogs.iter().position(|catalog| catalog.catalog_id() == contributed.catalog_id()) {
            catalogs[index] = MachineCatalogs::from(contributed);
        } else {
            catalogs.push(MachineCatalogs::from(contributed));
        }
    }
    std::sync::Arc::new(catalogs)
}

/// 🧩️ Resolves active Workshops in host order and reuses up to four recently rendered rosters.
pub fn installed_catalogs(units: &[SharedUtf8]) -> std::sync::Arc<Vec<MachineCatalogs>> {
    use std::{collections::VecDeque, sync::{Arc, Mutex, OnceLock}};
    const ROSTER_LIMIT: usize = 4;
    static EMPTY: OnceLock<Arc<Vec<MachineCatalogs>>> = OnceLock::new();
    static MEMO: Mutex<VecDeque<Arc<WorkshopCatalogMemo>>> = Mutex::new(VecDeque::new());

    if units.is_empty() || workshop_catalog_bytes(units).is_none() {
        return Arc::clone(EMPTY.get_or_init(|| Arc::new(Vec::new())));
    }

    let (entry, evicted) = {
        let mut memo = MEMO.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let cached = memo.iter().position(|entry| {
            entry.lease_ids.len() == units.len()
                && entry.lease_ids.iter().zip(units).all(|(&id, unit)| unit.lease_id() == Some(id))
        }).and_then(|index| memo.remove(index));
        if let Some(entry) = cached {
            memo.push_front(Arc::clone(&entry));
            (entry, None)
        } else {
            let Some(lease_ids) = units.iter().map(SharedUtf8::lease_id).collect::<Option<Vec<_>>>() else {
                drop(memo);
                return decode_workshop_catalogs(units);
            };
            let entry = Arc::new(WorkshopCatalogMemo { lease_ids, decoded: OnceLock::new() });
            let evicted = if memo.len() == ROSTER_LIMIT { memo.pop_back() } else { None };
            memo.push_front(Arc::clone(&entry));
            (entry, evicted)
        }
    };
    drop(evicted);
    Arc::clone(entry.decoded.get_or_init(|| decode_workshop_catalogs(units)))
}
/// 🔎️ One machine, by catalog + machine id, with `catalog_id` stamped onto the snapshot — the
/// "install into workshop" lookup for the workshop configurator's add-machine action.
pub fn catalog_machine(units: &[SharedUtf8], catalog_id: &str, machine_id: &str) -> Option<WorkshopMachine> {
    let installed = installed_catalogs(units);
    let catalog = installed.iter().find(|catalog| catalog.catalog_id() == catalog_id)?;
    let mut machine = catalog.machines().into_iter().find(|machine| machine.id == machine_id)?;
    machine.catalog_id = Some(catalog_id.to_string());
    Some(machine)
}
//#endregion 🔧️Behavior

//#region 🔖️Process3dPlayApp
//#region 🧵️RetainedCommands
/// 📏️ One bounded delivery unit of the contributions run: what a single admitted `setContributions` command carries.
pub const PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES: usize = semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES;
/// 🧱️ How many full units the retained roster holds: the host delivers the shipped extensions as successive units, never as one command.
pub const PROCESS3D_CONFIG_CONTRIBUTIONS_LANE_UNITS: usize = 4;
/// 📏️ The retained `contributions_json` lane: every unit of one run, in order.
pub const PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES: usize = PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES * PROCESS3D_CONFIG_CONTRIBUTIONS_LANE_UNITS;
//#endregion 🧵️RetainedCommands
//#endregion 🔖️Process3dPlayApp

/// 🪪️ A collision-free installed capability selection row.
pub fn process3d_capability_row_id(machine: &str, capability: &str) -> String { format!("capability:{}:{}{}", machine.len(), machine, capability) }

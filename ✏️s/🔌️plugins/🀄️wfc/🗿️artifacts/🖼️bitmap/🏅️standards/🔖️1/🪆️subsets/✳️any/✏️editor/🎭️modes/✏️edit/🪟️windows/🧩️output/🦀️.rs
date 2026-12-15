//! 🧩 Bitmap editor — the OUTPUT window: the INFERRED bitmap, read-only. While a fill tool run is
//! live its tick payload is painted (with an explicit decided mask). Otherwise the pane reads the
//! SetSolve transient. A contradiction paints a labelled empty canvas rather than a silent black square.

use crate::editor::bitmap::modes::edit::tools::fill::{self as fill_tool, BitmapFillPayload};
use crate::editor::bitmap::modes::edit::windows::output::config::BitmapOutputWindowConfig;
use crate::editor::bitmap::transient::BitmapTransient;
use crate::schema::snapshot::{BitmapColor};
use crate::standards::v1::subsets::any::io::text::snapshot::{decode_base64, encode_base64};
use crate::BitmapSnapshot;
use semio_plugin::scene_surface;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionDefinition;
use semio_plugin::CommandDefinition;
use semio_plugin::ActionKind;
use semio_plugin::BuiltNode;
use semio_plugin::Canvas2dScene;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::OriginalToolRunView;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;

//#region 🔖️Constants
pub const WFC_BITMAP_WINDOW_OUTPUT: &str = "wfc-bitmap-output";
pub const BODY_KEY: &str = "wfc.bitmap.output";
const SURFACE_ID: &str = "wfc.bitmap.output";
//#endregion 🔖️Constants

/// 🪪️ Whether a dispatched `surfaceId` names THIS pane — the published id, or the `window:<window-kind-id>` the React host stamps its scene nodes with.
pub fn owns_surface(surface_id: &str) -> bool {
    surface_id == SURFACE_ID || surface_id.ends_with(WFC_BITMAP_WINDOW_OUTPUT)
}

//#region 🔖️Definition
/// 🧩 Stitched into the editor manifest by `crate::editor::bitmap::create_bitmap_editor`.
pub fn definition() -> WindowKindDefinition {
    let mut definition = WindowKindDefinition {
        initial_utility_id: None,
        id: WFC_BITMAP_WINDOW_OUTPUT.into(),
        label: LocalizedLabel::native("Output", "Ausgabe"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Canvas2d,
        icon_id: "grid-3x3".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    };
    definition.actions.extend([
        ActionDefinition::bounded_catalog("pin-preview", LocalizedLabel::native("Pin Solution", "Lösung anheften"), ActionKind::Mutation),
        ActionDefinition::bounded_catalog("solve", LocalizedLabel::native("Solve", "Berechnen"), ActionKind::Mutation),
        ActionDefinition::bounded_catalog("clear-pins", LocalizedLabel::native("Clear Pins", "Anheftungen entfernen"), ActionKind::Mutation),
    ]);
    definition.actions.extend(crate::editor::bitmap::modes::edit::windows::input::canvas_actions());
    for action in &mut definition.actions {
        action.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    }
    definition
}

/// 🧱️ The whole-artifact verbs of this window: commands every window of the artifact resolves, every one `Migrated`.
pub fn commands() -> Vec<CommandDefinition> {
    let mut commands = vec![
        CommandDefinition {
            args: vec![
                ActionArgDef::number("width", LocalizedLabel::native("Width", "Breite")).required().default_value(&24.0),
                ActionArgDef::number("height", LocalizedLabel::native("Height", "Höhe")).required().default_value(&24.0),
                ActionArgDef::toggle("periodic", LocalizedLabel::native("Periodic", "Periodisch")).default_value(&true),
            ],
            ..CommandDefinition::bounded_catalog("resize-output", LocalizedLabel::native("Resize Output", "Ausgabe skalieren"), "document", ActionKind::Mutation)
        },
        CommandDefinition {
            args: vec![
                ActionArgDef::number("x", LocalizedLabel::native("X", "X")).required().default_value(&0.0),
                ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")).required().default_value(&0.0),
                ActionArgDef::number("color", LocalizedLabel::native("Colour", "Farbe")).required().default_value(&0.0),
            ],
            ..CommandDefinition::bounded_catalog("pin-pixel", LocalizedLabel::native("Pin Pixel", "Pixel anheften"), "document", ActionKind::Mutation)
        },
        CommandDefinition {
            args: vec![
                ActionArgDef::number("x", LocalizedLabel::native("X", "X")).required().default_value(&0.0),
                ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")).required().default_value(&0.0),
            ],
            ..CommandDefinition::bounded_catalog("unpin-pixel", LocalizedLabel::native("Unpin Pixel", "Pixel lösen"), "document", ActionKind::Mutation)
        }
    ];
    for command in &mut commands {
        command.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    }
    commands
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🎬️ Encodes the inferred bitmap behind the semantic surface contract. A live fill payload wins over
/// the finished SetSolve cache. A cached solve whose extent no longer matches the document's own
/// output spec is DISCARDED rather than reshaped.
pub fn render(document: &BitmapSnapshot, transient: &BitmapTransient, config: &BitmapOutputWindowConfig, tool_run: Option<OriginalToolRunView<'_>>, current_revision: Option<[u8; 32]>, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    let payload=live_fill_payload(tool_run.filter(|run|current_revision==Some(run.identity.base_revision)));
    let scene = Canvas2dScene::base(0.0, 0.0, config.zoom, render_layers_fingerprint(document, transient, config, payload.as_ref().map(|(payload,revision)|(payload,*revision)), current_revision));
    scene_surface(SURFACE_ID, ContractSurfaceKind::Canvas2d, &scene, semio_plugin::surface_name(locale, "Output", "Ausgabe"), None)
}


struct PagedOutputMemo {
    revision: [u8; 32],
    transient: u64,
    config: BitmapOutputWindowConfig,
    pages: std::rc::Rc<semio_plugin::PreparedScenePages<Canvas2dScene>>,
}

thread_local! {
    static PAGED_OUTPUT: std::cell::RefCell<Option<PagedOutputMemo>> = const { std::cell::RefCell::new(None) };
}

/// 🔑️ A content hash of the solve cache, so the memo recognises it without cloning it.
fn transient_digest(transient: &BitmapTransient) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (&transient.output_pixels, transient.contradiction, transient.output_width, transient.output_height, &transient.source_revision).hash(&mut hasher);
    hasher.finish()
}

/// 🚚️ Publishes the exact output scene through the addressed window resource lane. The memo is keyed by the document's
/// canonical revision plus a hash of the solve cache, so a miss clones nothing; a live fill payload is never memoised.
pub fn render_with_resources(document: &BitmapSnapshot, transient: &BitmapTransient, config: &BitmapOutputWindowConfig, tool_run: Option<OriginalToolRunView<'_>>, current_revision: Option<[u8; 32]>, locale: semio_ui_locale::Locale, requests: &semio_plugin::WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    let payload = live_fill_payload(tool_run.filter(|run| current_revision == Some(run.identity.base_revision)));
    let key = current_revision.filter(|_| payload.is_none()).map(|revision| (revision, transient_digest(transient)));
    let cached = key.and_then(|(revision, digest)| PAGED_OUTPUT.with(|slot| slot.borrow().as_ref().filter(|memo| memo.pages.window_id() == requests.window_id && memo.revision == revision && memo.transient == digest && memo.config == *config).map(|memo| memo.pages.clone())));
    let pages = match cached {
        Some(pages) => pages,
        None => {
            let scene = Canvas2dScene::base(0.0, 0.0, config.zoom, render_layers_fingerprint(document, transient, config, payload.as_ref().map(|(payload, revision)| (payload, *revision)), current_revision));
            let pages = std::rc::Rc::new(semio_plugin::prepare_scene_pages(SURFACE_ID, &scene, requests.window_id)?);
            let memo = key.filter(|_| pages.payload_bytes() >= 512 * 1024).map(|(revision, digest)| PagedOutputMemo { revision, transient: digest, config: config.clone(), pages: pages.clone() });
            PAGED_OUTPUT.with(|slot| *slot.borrow_mut() = memo);
            pages
        }
    };
    semio_plugin::scene_surface_from_pages(SURFACE_ID, ContractSurfaceKind::Canvas2d, &pages, semio_plugin::surface_name(locale, "Output", "Ausgabe"), None, requests)
}

struct PayloadSource<'a>{view:semio_framework_tool_run::payload_stream::ToolRunPayloadView<'a>,cache:std::cell::Cell<(usize,[u8;64],usize)>}
impl semio_framework_pack_json::JsonReadSource for PayloadSource<'_>{
    fn byte_len(&self)->usize{self.view.total_bytes()}
    fn byte_at(&self,index:usize)->Option<u8>{
        if index>=self.view.total_bytes(){return None;}
        let (mut start,mut bytes,mut len)=self.cache.get();
        if index<start||index-start>=len{
            start=index/64*64;len=(self.view.total_bytes()-start).min(64);
            if len==64{bytes=self.view.read_fixed::<64>(start)?;}else{for (i,byte) in bytes.iter_mut().take(len).enumerate(){*byte=self.view.read_fixed::<1>(start+i)?[0];}}
            self.cache.set((start,bytes,len));
        }
        Some(bytes[index-start])
    }
}

fn decode_fill_source<S:semio_framework_pack_json::JsonReadSource+?Sized>(source:&S)->Option<BitmapFillPayload>{
    use semio_framework_value::retained_clone::{AuthoringWallet,RetainedCloneGrant};
    let nodes=source.byte_len().saturating_add(16);let bytes=nodes.saturating_mul(4096).min(isize::MAX as usize);
    let stock=RetainedCloneGrant{maximum_items:nodes.saturating_mul(64),maximum_copy_bytes:bytes,maximum_capacity_bytes:bytes,maximum_release_bytes:bytes,maximum_depth:semio_framework_pack_json::MAX_DEPTH as usize+4};
    let mut cursor=semio_framework_pack_json::JsonGrammarCursor::<semio_framework_pack_json::Value>::new(semio_framework_pack_json::JsonMemberPolicy::Reject);
    let mut accepted=|_|true;let mut control=semio_framework_value::NativeDecodeControl::new(bytes,&mut accepted);
    let mut wallet=AuthoringWallet::new(stock,(nodes as u128).saturating_mul(64));
    loop{let remaining=wallet.remaining();let units=wallet.remaining_work().min(4096) as u64;if units==0||remaining.maximum_items==0{return None;}
        let grant=RetainedCloneGrant{maximum_items:remaining.maximum_items.min(4096),..remaining};
        let turn=wallet.run(grant,units,|effect|cursor.step_source(source,units as usize,&mut control,effect,false)).ok()??;
        wallet.post(cursor.normal_step_progress()).ok()?;
        if let Some(value)=turn.output.ok()?{return BitmapFillPayload::decode_value(&value);}
        if cursor.last_turn_work()==0&&cursor.normal_step_progress()==Default::default(){return None;}
    }
}

/// 🏃️ Reads a complete non-terminal original fill payload without flattening its pages.
pub fn live_fill_payload(tool_run: Option<OriginalToolRunView<'_>>) -> Option<(BitmapFillPayload,[u8;32])> {
    let run=tool_run.filter(|run|run.tool_id==fill_tool::TOOL_ID&&!run.state.is_terminal())?;
    let payload=run.payload?;if !payload.complete(){return None;}
    Some((decode_fill_source(&PayloadSource{view:payload,cache:std::cell::Cell::new((0,[0;64],0))})?,run.identity.base_revision))
}

/// 🎨 Paint decided cells, then the burst. A collapse paints its colour even before the cell is
/// singleton. A discard paints that tried colour as a marker, including when the search has already
/// undone it, so the thinking stays on screen.
pub fn layers_from_fill_payload(document: &BitmapSnapshot, payload: &BitmapFillPayload, pins: &[crate::schema::snapshot::BitmapPinnedPixel]) -> String {
    let (indices, mask) = payload.render_indices();
    let cells = (payload.width as usize).saturating_mul(payload.height as usize);
    if indices.len() != cells || mask.len() != cells || payload.width == 0 {
        return crate::bitmap_layers_json("out", document.output.width, document.output.height, &document.input.palette, &[], pins);
    }
    let mut palette = document.input.palette.clone();
    let empty = u8::try_from(palette.len()).unwrap_or(u8::MAX);
    palette.push(BitmapColor { r: 0, g: 0, b: 0, a: 0 });
    let discard = u8::try_from(palette.len()).unwrap_or(u8::MAX);
    palette.push(BitmapColor { r: 255, g: 40, b: 160, a: 255 });
    let mut painted = vec![empty; cells];
    for (index, decided) in mask.iter().enumerate() {
        if *decided {
            painted[index] = indices[index];
        }
    }
    let mut markers = pins.to_vec();
    if !payload.done {
        let mut undone = vec![false; cells];
        for event in &payload.trace {
            let index = event.index as usize;
            if index >= cells {
                continue;
            }
            if event.color <= u32::from(u8::MAX) {
                painted[index] = event.color as u8;
            }
            undone[index] = event.discarded;
        }
        for (index, discarded) in undone.iter().enumerate() {
            if *discarded {
                let x = index as u32 % payload.width;
                let y = index as u32 / payload.width;
                markers.push(crate::schema::snapshot::BitmapPinnedPixel { x, y, color: u32::from(discard) });
            }
        }
    }
    crate::bitmap_layers_json("out", payload.width, payload.height, &palette, &painted, &markers)
}

/// 🩺 Contradiction answer: extent plus a distinct overlay id the empty canvas does not carry.
pub fn contradiction_layers(document: &BitmapSnapshot, pins: &[crate::schema::snapshot::BitmapPinnedPixel]) -> String {
    let mut layers = crate::bitmap_layers_json("out", document.output.width, document.output.height, &document.input.palette, &[], pins);
    if layers.ends_with(']') {
        layers.pop();
        if layers.len() > 1 && !layers.ends_with('[') {
            layers.push(',');
        }
        layers.push_str(r#"{"id":"out-contradiction","kind":"path","segments":[],"fill":{"kind":"solid","color":[0.85,0.2,0.2,0.35]}}]"#);
    }
    layers
}

/// 🧷️ Reconstructs a complete authored output without treating holes or conflicting pins as pixels.
fn complete_pinned_indices(document: &BitmapSnapshot) -> Option<Vec<u8>> {
    let width = document.output.width as usize;
    let count = width.checked_mul(document.output.height as usize)?;
    if count == 0 || document.pinned.len() != count {
        return None;
    }
    let mut indices = vec![0; count];
    let mut seen = vec![false; count];
    for pin in &document.pinned {
        if pin.x >= document.output.width || pin.y >= document.output.height || pin.color as usize >= document.input.palette.len() {
            return None;
        }
        let index = pin.y as usize * width + pin.x as usize;
        if seen[index] {
            return None;
        }
        seen[index] = true;
        indices[index] = u8::try_from(pin.color).ok()?;
    }
    Some(indices)
}

/// 🧪 Layer JSON fingerprint used by tests to tell empty, partial and finished paints apart.
pub fn render_layers_fingerprint(document: &BitmapSnapshot, transient: &BitmapTransient, config: &BitmapOutputWindowConfig, tool_run: Option<(&BitmapFillPayload,[u8;32])>, current_revision: Option<[u8; 32]>) -> String {
    let pins: &[crate::schema::snapshot::BitmapPinnedPixel] = if config.show_pins { &document.pinned } else { &[] };
    if let Some((payload,_)) = tool_run.filter(|(_,revision)| current_revision == Some(*revision)) {
        return layers_from_fill_payload(document, payload, pins);
    }
    let fresh = current_revision.is_some_and(|revision| transient.source_revision == encode_base64(&revision)) && transient.output_width == document.output.width && transient.output_height == document.output.height;
    if fresh && transient.contradiction && transient.output_pixels.is_none() {
        return contradiction_layers(document, pins);
    }
    let indices = if fresh { transient.output_pixels.as_deref().and_then(decode_base64) } else { None }.or_else(|| complete_pinned_indices(document)).unwrap_or_default();
    crate::bitmap_layers_json("out", document.output.width, document.output.height, &document.input.palette, &indices, pins)
}
//#endregion 🔖️Render

//#region 🧪Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪Tests

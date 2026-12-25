//! 🧩 Bitmap editor — the OUTPUT window: the INFERRED bitmap, where pixels are selected by click and marquee. While a
//! fill or collapse run is live its tick payload is painted. Otherwise the pane reads the solve cache and shows for
//! every other pixel what it can still become.

use crate::editor::bitmap::modes::edit::tools::fill::{self as fill_tool, BitmapFillPayload};
use crate::editor::bitmap::modes::edit::windows::output::board::{append_layers, board_layers, Board, BoardCell};
use crate::editor::bitmap::modes::edit::windows::output::config::BitmapOutputWindowConfig;
use crate::editor::bitmap::{interaction, propagation};
use crate::protocol::DomainSelection;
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

#[path = "🧮️board/🦀️.rs"]
pub mod board;

/// 🔢️ The digit-key actions: the n-th one pins the selected pixels to palette colour n − 1, the n-th candidate row of the inspector.
pub const CANDIDATE_IDS: [&str; 9] = ["pin-candidate-1", "pin-candidate-2", "pin-candidate-3", "pin-candidate-4", "pin-candidate-5", "pin-candidate-6", "pin-candidate-7", "pin-candidate-8", "pin-candidate-9"];

/// ⌨️ The arrow-key selection actions as `(action id, dx, dy, extends)`.
pub const STEP_ACTIONS: [(&str, i64, i64, bool); 8] = [
    ("select-left", -1, 0, false),
    ("select-right", 1, 0, false),
    ("select-up", 0, -1, false),
    ("select-down", 0, 1, false),
    ("extend-left", -1, 0, true),
    ("extend-right", 1, 0, true),
    ("extend-up", 0, -1, true),
    ("extend-down", 0, 1, true),
];

fn step_label(id: &str) -> LocalizedLabel {
    match id {
        "select-left" => LocalizedLabel::native("Select Pixel Left", "Pixel links auswählen"),
        "select-right" => LocalizedLabel::native("Select Pixel Right", "Pixel rechts auswählen"),
        "select-up" => LocalizedLabel::native("Select Pixel Above", "Pixel darüber auswählen"),
        "select-down" => LocalizedLabel::native("Select Pixel Below", "Pixel darunter auswählen"),
        "extend-left" => LocalizedLabel::native("Extend Selection Left", "Auswahl nach links erweitern"),
        "extend-right" => LocalizedLabel::native("Extend Selection Right", "Auswahl nach rechts erweitern"),
        "extend-up" => LocalizedLabel::native("Extend Selection Up", "Auswahl nach oben erweitern"),
        _ => LocalizedLabel::native("Extend Selection Down", "Auswahl nach unten erweitern"),
    }
}

/// 🎯️ The optional `cell` ids a hand-collapse action addresses; absent means the selection.
pub fn cells_arg() -> ActionArgDef {
    let mut cells = ActionArgDef::text("cells", LocalizedLabel::native("Pixels (empty = selection)", "Pixel (leer = Auswahl)"));
    cells.schema = semio_plugin::ArgSchema::Array { items: Box::new(cells.schema), min_items: None, max_items: None };
    cells
}

fn colors_arg() -> ActionArgDef {
    let mut colors = ActionArgDef::text("colors", LocalizedLabel::native("Allowed Colours", "Erlaubte Farben")).required();
    colors.schema = semio_plugin::ArgSchema::Array { items: Box::new(ActionArgDef::index("color", LocalizedLabel::native("Colour", "Farbe")).schema), min_items: Some(1), max_items: Some(256) };
    colors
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
        interactions: vec![semio_plugin::InteractionRef::new(crate::editor::bitmap::interaction::DOMAIN)],
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    };
    definition.actions.extend([
        ActionDefinition::bounded_catalog("solve", LocalizedLabel::native("Solve", "Lösen"), ActionKind::Mutation),
    ]);
    definition.actions.extend(STEP_ACTIONS.iter().map(|(id, ..)| ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog(*id, step_label(id), ActionKind::View) }));
    definition.actions.extend(CANDIDATE_IDS.iter().zip(1..).map(|(id, slot): (&&str, u32)| ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog(*id, LocalizedLabel::native(&format!("Pin Colour {slot}"), &format!("Farbe {slot} anheften")), ActionKind::Mutation) }));
    definition.actions.push(ActionDefinition { in_palette: false, ..ActionDefinition::bounded_catalog("select-all-cells", LocalizedLabel::native("Select All Pixels", "Alle Pixel auswählen"), ActionKind::View) });
    definition.actions.extend(crate::editor::bitmap::modes::edit::windows::input::canvas_actions());
    for action in &mut definition.actions {
        action.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    }
    definition
}

/// 🧱️ The whole-artifact verbs of this window: commands every window of the artifact resolves, every one `Migrated`.
pub fn commands() -> Vec<CommandDefinition> {
    let hand_command = |id: &str, en: &'static str, de: &'static str, args: Vec<ActionArgDef>| CommandDefinition { args, ..CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", ActionKind::Mutation) };
    let mut commands = vec![
        CommandDefinition {
            args: vec![
                ActionArgDef::number("width", LocalizedLabel::native("Width", "Breite")).required(),
                ActionArgDef::number("height", LocalizedLabel::native("Height", "Höhe")).required(),
                ActionArgDef::toggle("periodic", LocalizedLabel::native("Periodic", "Periodisch")),
            ],
            ..CommandDefinition::bounded_catalog("resize-output", LocalizedLabel::native("Resize Output", "Ausgabe skalieren"), "document", ActionKind::Mutation)
        },
        hand_command("collapse-selected", "Collapse Selected", "Auswahl kollabieren", vec![cells_arg()]),
        hand_command("pin-cells", "Pin Pixels", "Pixel anheften", vec![cells_arg(), ActionArgDef::index("color", LocalizedLabel::native("Colour", "Farbe")).required()]),
        hand_command("restrict-cells", "Restrict Pixels", "Pixel einschränken", vec![cells_arg(), colors_arg()]),
        hand_command("release-cells", "Release Pixels", "Pixel freigeben", vec![cells_arg()]),
        hand_command("keep-preview", "Keep Result", "Ergebnis übernehmen", vec![cells_arg(), ActionArgDef::text("pixels", LocalizedLabel::native("Solved Pixels", "Gelöste Pixel")), ActionArgDef::toggle("contradiction", LocalizedLabel::native("Contradiction", "Widerspruch")).default_value(&false)]),
    ];
    for command in &mut commands {
        command.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    }
    commands
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn scene(document: &BitmapSnapshot, config: &BitmapOutputWindowConfig, layers: String) -> Canvas2dScene {
    let centre = |held: Option<f64>, extent: u32| held.unwrap_or(f64::from(extent) * 0.5);
    Canvas2dScene::base(centre(config.camera_x, document.output.width), centre(config.camera_y, document.output.height), config.zoom, layers)
}

/// 🎬️ Encodes the inferred bitmap behind the semantic surface contract. A live fill payload wins over
/// the finished SetSolve cache. A cached solve whose extent no longer matches the document's own
/// output spec is DISCARDED rather than reshaped.
pub fn render(document: &BitmapSnapshot, transient: &BitmapTransient, config: &BitmapOutputWindowConfig, tool_run: Option<OriginalToolRunView<'_>>, current_revision: Option<[u8; 32]>, locale: semio_ui_locale::Locale, selection: Option<&DomainSelection>) -> UiAssemblyResult<BuiltNode> {
    let payload=live_fill_payload(tool_run.filter(|run|current_revision==Some(run.identity.base_revision)));
    let layers = render_layers(document, transient, config, payload.as_ref().map(|(payload,revision)|(payload,*revision)), current_revision, selection);
    scene_surface(SURFACE_ID, ContractSurfaceKind::Canvas2d, &scene(document, config, layers), semio_plugin::surface_name(locale, "Output", "Ausgabe"), None)
}

struct PagedOutputMemo {
    revision: [u8; 32],
    transient: u64,
    config: BitmapOutputWindowConfig,
    selection: Option<DomainSelection>,
    pages: std::rc::Rc<semio_plugin::PreparedScenePages<Canvas2dScene>>,
}

thread_local! {
    static PAGED_OUTPUT: std::cell::RefCell<Option<PagedOutputMemo>> = const { std::cell::RefCell::new(None) };
}

/// 🔑️ A content hash of the solve cache, so the memo recognises it without cloning it.
fn transient_digest(transient: &BitmapTransient) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (&transient.output_pixels, &transient.output_decided, transient.contradiction, transient.output_width, transient.output_height, &transient.source_revision).hash(&mut hasher);
    hasher.finish()
}

/// 🚚️ Publishes the exact output scene through the addressed window resource lane. The memo is keyed by the document's
/// canonical revision plus a hash of the solve cache, so a miss clones nothing; a live fill payload is never memoised.
pub fn render_with_resources(document: &BitmapSnapshot, transient: &BitmapTransient, config: &BitmapOutputWindowConfig, tool_run: Option<OriginalToolRunView<'_>>, current_revision: Option<[u8; 32]>, locale: semio_ui_locale::Locale, selection: Option<&DomainSelection>, requests: &semio_plugin::WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    let payload = live_fill_payload(tool_run.filter(|run| current_revision == Some(run.identity.base_revision)));
    let key = current_revision.filter(|_| payload.is_none()).map(|revision| (revision, transient_digest(transient)));
    let cached = key.and_then(|(revision, digest)| PAGED_OUTPUT.with(|slot| slot.borrow().as_ref().filter(|memo| memo.pages.window_id() == requests.window_id && memo.revision == revision && memo.transient == digest && memo.config == *config && memo.selection.as_ref() == selection).map(|memo| memo.pages.clone())));
    let pages = match cached {
        Some(pages) => pages,
        None => {
            let layers = render_layers(document, transient, config, payload.as_ref().map(|(payload, revision)| (payload, *revision)), current_revision, selection);
            let scene = scene(document, config, layers);
            let pages = std::rc::Rc::new(semio_plugin::prepare_scene_pages(SURFACE_ID, scene, requests.window_id)?);
            let memo = key.filter(|_| pages.payload_bytes() >= 512 * 1024).map(|(revision, digest)| PagedOutputMemo { revision, transient: digest, config: config.clone(), selection: selection.cloned(), pages: pages.clone() });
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

/// 🏃️ The fill run that is solving the shown document revision right now.
/// 🧷️ Whether the output still shows the pixels of a fill run in `state`: it goes on, or it was finalized. An aborted or
/// faulted run leaves nothing.
pub fn shows_fill_run(state: semio_framework_tool_run::ToolRunState) -> bool {
    use semio_framework_tool_run::ToolRunState;
    state == ToolRunState::Finalized || !state.is_terminal() && state != ToolRunState::Aborting
}

/// 👁️ The pixels the fill run shows as decided that no retained solve holds: of the run that goes on, or of one that was
/// finalized before every pixel was decided. `None` without such a run, then the retained solve is what is shown.
pub fn kept_assignment(tool_run: Option<OriginalToolRunView<'_>>, revision: Option<[u8; 32]>) -> Option<Vec<Option<u32>>> {
    let run = tool_run.filter(|run| run.tool_id == fill_tool::TOOL_ID && shows_fill_run(run.state))?;
    fill_tool::BitmapFillFolds::inspect(run.identity.id, &[])?;
    fill_tool::BitmapFillFolds::assignment(run.identity.id.app_instance_id, revision?)
}

pub fn live_fill_run(tool_run: Option<OriginalToolRunView<'_>>, revision: Option<[u8; 32]>) -> Option<semio_framework_tool_run::ToolRunId> {
    let run=tool_run.filter(|run|run.tool_id==fill_tool::TOOL_ID&&!run.state.is_terminal()&&run.state!=semio_framework_tool_run::ToolRunState::Aborting)?;
    let id=(revision==Some(run.identity.base_revision)).then_some(run.identity.id)?;
    live_fill_payload(tool_run).map(|_|id)
}

/// 🏃️ Reads the complete original payload of the fill run the output shows, without flattening its pages. A finalized run that
/// decided every pixel has handed them to the retained solve and is not read.
pub fn live_fill_payload(tool_run: Option<OriginalToolRunView<'_>>) -> Option<(BitmapFillPayload,[u8;32])> {
    let run=tool_run.filter(|run|run.tool_id==fill_tool::TOOL_ID&&shows_fill_run(run.state))?;
    let payload=run.payload?;if !payload.complete(){return None;}
    let mut payload=decode_fill_source(&PayloadSource{view:payload,cache:std::cell::Cell::new((0,[0;64],0))})?;
    if payload.revision!=0{let reached=if payload.parts<=1||payload.part+1==payload.parts{payload.revision}else{payload.revision-1};payload=fill_tool::BitmapFillFolds::view(run.identity.id,reached)?;}
    (run.state!=semio_framework_tool_run::ToolRunState::Finalized||!payload.done).then_some((payload,run.identity.base_revision))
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

/// 🧮️ What lies over the painted pixels: candidates of every open pixel, the search's activity and the selection.
fn board_of(document: &BitmapSnapshot, transient: &BitmapTransient, payload: Option<&BitmapFillPayload>, current_revision: Option<[u8; 32]>, selection: Option<&DomainSelection>) -> Board {
    let (width, height) = (document.output.width, document.output.height);
    let cells = (width as usize).saturating_mul(height as usize);
    let mut board = Board { width, height, cells: vec![None; cells], ..Default::default() };
    board.restricted = document.restricted.iter().map(|row| row.y * width + row.x).collect();
    board.restricted.dedup();
    board.selected = interaction::selected_pixels(document, selection).iter().map(|cell| cell.y * width + cell.x).collect();
    let (samples, colors) = (interaction::selected_samples(selection), interaction::selected_colors(selection));
    if let Some(payload) = payload {
        let counts = decode_base64(&payload.counts).unwrap_or_default();
        let blend = decode_base64(&payload.blend).unwrap_or_default();
        let decided = decode_base64(&payload.decided).unwrap_or_default();
        if counts.len() == cells && blend.len() == cells * 3 {
            for (index, cell) in board.cells.iter_mut().enumerate() {
                if counts[index] == 0 {
                    board.contradiction.push(index as u32);
                } else if decided.get(index) != Some(&1) {
                    *cell = Some(BoardCell { colors: counts[index], rgb: [blend[index * 3], blend[index * 3 + 1], blend[index * 3 + 2]] });
                }
            }
        }
        board.active = payload.active;
        board.wave = payload.wave.clone();
        board.backtrack = payload.backtrack.clone();
        board.contradiction.extend(payload.conflict.filter(|cell| !board.contradiction.contains(cell)));
        return board;
    }
    let assigned = propagation::shown_assignment(document, transient, current_revision);
    let Some(found) = propagation::candidates(document, assigned.as_deref(), current_revision) else { return board };
    for (index, (cell, domain)) in board.cells.iter_mut().zip(&found.domains).enumerate() {
        if assigned.as_ref().is_some_and(|assigned| assigned[index].is_some()) {
            continue;
        }
        let shares = crate::inferences::bitmap_color_shares(&found.model, &found.decoder, domain);
        if !shares.is_empty() {
            let rgb = crate::inferences::bitmap_blend(&document.input.palette, &shares);
            *cell = Some(BoardCell { colors: shares.len().min(usize::from(u8::MAX)) as u8, rgb: [rgb[0], rgb[1], rgb[2]] });
        }
    }
    board.contradiction = found.domains.iter().enumerate().filter(|(index, domain)| domain.is_all_zero() || found.contradiction == Some(*index)).map(|(index, _)| index as u32).collect();
    board.linked = propagation::linked_pixels(document, &found, &samples, &colors);
    board
}

/// 🧪 The layers without any selection, which tests read to tell empty, partial and finished paints apart.
pub fn render_layers_fingerprint(document: &BitmapSnapshot, transient: &BitmapTransient, config: &BitmapOutputWindowConfig, tool_run: Option<(&BitmapFillPayload,[u8;32])>, current_revision: Option<[u8; 32]>) -> String {
    render_layers(document, transient, config, tool_run, current_revision, None)
}

/// 🖼️ The complete layer list of the pane: painted pixels, the board over them and the marquee the host draws itself.
pub fn render_layers(document: &BitmapSnapshot, transient: &BitmapTransient, config: &BitmapOutputWindowConfig, tool_run: Option<(&BitmapFillPayload,[u8;32])>, current_revision: Option<[u8; 32]>, selection: Option<&DomainSelection>) -> String {
    let pins: &[crate::schema::snapshot::BitmapPinnedPixel] = if config.show_pins { &document.pinned } else { &[] };
    let live = tool_run.filter(|(_,revision)| current_revision == Some(*revision)).map(|(payload, _)| payload);
    let fresh = current_revision.is_some_and(|revision| transient.source_revision == encode_base64(&revision)) && transient.output_width == document.output.width && transient.output_height == document.output.height;
    let painted = if let Some(payload) = live {
        layers_from_fill_payload(document, payload, pins)
    } else if fresh && transient.contradiction && transient.output_pixels.is_none() {
        contradiction_layers(document, pins)
    } else {
        let assigned = propagation::shown_assignment(document, transient, current_revision).map(|assigned| assigned.iter().map(|color| color.map_or(u8::MAX, |color| color as u8)).collect::<Vec<u8>>());
        let indices = assigned.or_else(|| complete_pinned_indices(document)).unwrap_or_default();
        crate::bitmap_layers_json("out", document.output.width, document.output.height, &document.input.palette, &indices, pins)
    };
    let mut over = board_layers(&board_of(document, transient, live, current_revision, selection), config.zoom);
    over.push(semio_framework_pack_json::object([("id".to_string(), "out-marquee".into()), ("role".to_string(), "meta".into()), ("localDrag".to_string(), "rectangle".into())]));
    append_layers(painted, over)
}
//#endregion 🔖️Render

//#region 🧪Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪Tests

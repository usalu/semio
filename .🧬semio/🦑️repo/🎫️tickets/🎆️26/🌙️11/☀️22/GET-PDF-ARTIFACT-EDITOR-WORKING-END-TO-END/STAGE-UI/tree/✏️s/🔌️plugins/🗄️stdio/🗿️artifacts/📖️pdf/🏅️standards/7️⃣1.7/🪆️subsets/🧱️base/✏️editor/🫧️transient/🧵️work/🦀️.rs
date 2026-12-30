//! 🧵️ PDF view work: the retained work every view tool rides. It reduces one view intent over the current transient and publishes the next view on the transient lane only; the document is never touched.
//! [Retained command work](https://www.w3.org/TR/css-transforms-1/)

use crate::editor::pdf_view::transient::{PdfViewTransient, PdfViewTransientMutation, SetView};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, BoundedArtifactCommandWork};
use semio_plugin::{ArtifactEditor, EditorApp, Emit, EphemeralEmit, Fault};
use semio_s_artifact_stdio_contract::editing::{bounded_native_edit_work, BoundedNativeEditingEditor, SnapshotEditingCommand};
use semio_plugin::{built_to_component_tree, ArtifactView, ComponentTree, UiAssemblyResult};
use semio_s_artifact_stdio_pdf_page_editor::page::{self, indexed_hit_layers, is_view_action, reduce_view, view_intent, with_document_index, OverlayLayer, ViewIntent, ViewState, ZoomMode};
use semio_s_artifact_stdio_pdf_presence_lane::{interaction_samples, is_presence_action, PeerBoard, PeerSample, presence_intent, PresenceIntent, PresenceLane};
use semio_ui_locale::Locale;
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;
use std::borrow::Cow;
use std::marker::PhantomData;

//#region 🧵️ViewWork
/// 📐️ The viewport fits and zoom steps resolve against until the host reports its own; the host re-fits through the framing it is handed.
const NOMINAL_VIEWPORT: (f64, f64) = (1024.0, 768.0);
/// 🔁️ The request id of the effect that asks for the next search chunk.
const SEARCH_CONTINUATION_REQUEST: u64 = 117;
/// 🔁️ The request id of the effect that asks for the next slice of the signature check.
const SIGNATURE_CONTINUATION_REQUEST: u64 = 120;
/// 📨️ The request id of an effect that asks the host to run a page edit on the page window.
const PAGE_EDIT_REQUEST: u64 = 119;
/// 🖱️ The pointer tools of the page canvas: press (which also places an armed insert), drag, release and double click.
const POINTER_TOOLS: [&str; 4] = ["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick"];

/// 📨️ Asks the host to run `action` as the window of `window_kind`, which declares it, whichever window is active.
fn window_action(req: u64, window_kind: &str, action: &str, mut args: semio_framework_value::DslValue) -> semio_plugin::Effect {
    use semio_framework_value::DslValue;
    if let DslValue::Object(entries) = &mut args {
        for key in ["windowId", "windowKindId"] {
            entries.push((key.into(), DslValue::String(window_kind.into())));
        }
    }
    semio_plugin::Effect::DispatchAction { req: semio_plugin::RequestId(req), action: action.into(), args: Some(args), delay_ms: 0 }
}

/// 🎨️ Reads the complete index owner from a committed document render.
pub fn render_index_source<'a, P>(doc: &'a ArtifactView<'_, P>) -> Option<page::DocumentIndexSource<'a>> {
    let operation = doc.committed_render_operation()?;
    Some(page::DocumentIndexSource { instance: operation.app_instance_id, document: doc.parent_document_id()?, revision: operation.canonical_base_revision })
}

pub(crate) fn command_index_source(operation: &semio_plugin::AppOperationContext) -> page::DocumentIndexSource<'_> {
    page::DocumentIndexSource { instance: operation.app_instance_id, document: &operation.parent_document_id, revision: operation.canonical_base_revision }
}

/// 🔑️ Projects a canonical revision for non-cache publication consumers.
fn revision_key(canonical: &[u8]) -> Option<u64> {
    canonical.get(..8).and_then(|lane| lane.try_into().ok()).map(u64::from_be_bytes)
}

/// 🔒️ Returns the comparison for the exact document revision being rendered or addressed.
fn current_comparison(text: &str, source: Option<page::DocumentIndexSource<'_>>) -> Option<page::CompareReport> {
    let source = source?;
    page::CompareReport::decode(text).filter(|report| report.belongs_to(source.instance, source.document, source.revision))
}

/// 🔁️ Asks the host to dispatch the admitted cursor for the next search slice.
pub(crate) fn search_continuation(cursor: page::FindContinuation) -> semio_plugin::Effect {
    use semio_framework_value::DslValue;
    let args = DslValue::Object(vec![("text".into(), DslValue::String(cursor.wire()))]);
    semio_plugin::Effect::DispatchAction { req: semio_plugin::RequestId(SEARCH_CONTINUATION_REQUEST), action: page::CONTINUE_FIND.into(), args: Some(args), delay_ms: 0 }
}

/// 🎟️ Resumes an admitted Find slice and publishes any deferred navigation once.
pub(crate) fn view_navigation_step<A>(snapshot: &PdfSnapshot, current: &ViewState, source: Option<page::DocumentIndexSource<'_>>, value: &serde_json::Value, follow: impl FnOnce(&ViewState) -> Vec<A::PresenceMutation>) -> ArtifactCommandWorkStep<A>
where A: semio_plugin::ArtifactApp<Transient = PdfViewTransient, TransientMutation = PdfViewTransientMutation>,
{
    use semio_plugin::kernel::UiDirtyScope;
    let cursor = value["text"].as_str().and_then(page::FindContinuation::from_wire);
    let slice = source.zip(cursor).and_then(|(source, cursor)| page::continue_document_search(snapshot, current, source, cursor));
    let Some(update) = slice else { return ArtifactCommandWorkStep::Complete(Emit { ui_scope: UiDirtyScope::None, ..Default::default() }) };
    let effects = update.continuation.into_iter().map(search_continuation).collect();
    if let Some(page::FindDestination { active, page, anchor }) = update.navigation {
        let mut next = reduce_view(snapshot, current, &ViewIntent::ShowDestination { page, anchor, zoom: None }, NOMINAL_VIEWPORT, &[]);
        next.active = Some(active);
        let ephemeral = EphemeralEmit { transient: vec![PdfViewTransientMutation::SetView(set_view(&next))], presence: follow(&next), ..Default::default() };
        return ArtifactCommandWorkStep::CompleteWithEphemeral { emit: Emit { effects, ..Default::default() }, ephemeral };
    }
    let mut bodies = vec![page::VIEW_CONTROLS_BODY_KEY.into()];
    if update.visible { bodies.push(page::BODY_KEY.into()); }
    let ui_scope = UiDirtyScope::Partial { window_bodies: bodies, panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false };
    ArtifactCommandWorkStep::Complete(Emit { ui_scope, effects, ..Default::default() })
}

/// 🔃️ Starts a search slice when the query, case, visibility or indexed page layout changes.
pub(crate) fn restarts_find(previous: &ViewState, next: &ViewState) -> bool {
    previous.query != next.query || previous.match_case != next.match_case
        || (!next.query.is_empty()
            && (previous.layers != next.layers || page::PageLayout::of(previous) != page::PageLayout::of(next)))
}

/// 🧭️ Reduces a view command with the indexed hits needed for search navigation.
pub(crate) fn retained_view_step(snapshot: &PdfSnapshot, sheet: Option<&page::PageSheet>, current: &ViewState, intent: &ViewIntent, viewport: (f64, f64), source: Option<page::DocumentIndexSource<'_>>) -> ViewState {
    if !matches!(intent, ViewIntent::NextHit | ViewIntent::PreviousHit) {
        return reduce_view(snapshot, current, intent, viewport, &[]);
    }
    let forward = *intent == ViewIntent::NextHit;
    let required = if forward {
        current.active.map_or(Some(0), |active| active.checked_add(1))
    } else {
        current.active.filter(|&active| active > 0)
    };
    let sheet = sheet.map_or_else(|| std::borrow::Cow::Owned(page::PageSheet::of(snapshot, current)), std::borrow::Cow::Borrowed);
    with_document_index(snapshot, &sheet, source, &current.layers, |index| {
        if index.defer_find_navigation(current, forward) { return current.clone(); }
        let hits = index.results_through(snapshot, &current.query, current.match_case, required);
        let mut next = reduce_view(snapshot, current, intent, viewport, hits);
        if let Some(active) = next.active {
            next.anchor = index.find_destination(active).and_then(|destination| destination.anchor);
        }
        next
    })
}

/// 🔏️ Runs one slice of the signature check and, while more is wanted, asks the host for the next.
pub(crate) fn checked_signatures(snapshot: &PdfSnapshot, revision: Option<u64>, payload: &serde_json::Value) -> Vec<semio_plugin::Effect> {
    use semio_framework_value::DslValue;
    if !page::check_signatures(snapshot, revision.unwrap_or_default(), payload["text"].as_str().unwrap_or("")) {
        return Vec::new();
    }
    let args = DslValue::Object(vec![("text".into(), DslValue::String("continue".into()))]);
    vec![window_action(SIGNATURE_CONTINUATION_REQUEST, page::SIGNATURES_WINDOW_KIND_ID, page::CHECK_SIGNATURES, args)]
}

/// 🔌️ How an editor's native command carries one page-edit (action id and JSON payload).
pub trait ViewNative {
    fn page_edit(&self) -> Option<(&str, &str)>;
}

/// 🔌️ A command that can carry a view action.
pub trait ViewCarrier {
    fn view_edit(&self) -> Option<(&str, &str)>;
}

impl<N: ViewNative> ViewCarrier for SnapshotEditingCommand<N> {
    fn view_edit(&self) -> Option<(&str, &str)> {
        match self {
            SnapshotEditingCommand::Native(native) => native.page_edit(),
            _ => None,
        }
    }
}

/// 🔌️ Implements [`ViewNative`] for a native command enum whose `PageEdit { action, payload }` variant carries view actions.
#[macro_export]
macro_rules! view_native {
    ($command:ty) => {
        impl $crate::ViewNative for $command {
            fn page_edit(&self) -> Option<(&str, &str)> {
                match self {
                    Self::PageEdit { action, payload } => Some((action.as_str(), payload.as_str())),
                    _ => None,
                }
            }
        }
    };
}

/// 🔭️ The view a transient holds.
pub fn view_state(transient: &PdfViewTransient) -> ViewState {
    let mode = match transient.zoom_mode.as_str() {
        "fit-page" => ZoomMode::FitPage,
        "fit-width" => ZoomMode::FitWidth,
        "factor" => ZoomMode::Factor(f64::from(transient.zoom_permille) / 1000.0),
        "automatic" => ZoomMode::Automatic(f64::from(transient.zoom_permille) / 1000.0),
        _ => ZoomMode::ActualSize,
    };
    ViewState { placement: transient.placement.clone(), layers: transient.layers.clone(), anchor: page::PageAnchor::decode(&transient.anchor), tools: transient.tools.clone(), comparison: transient.comparison.clone(), comment_offset: transient.comment_offset, gesture: transient.gesture.clone(), editing: transient.editing.clone(), fixed: false, mode, page: transient.page as usize, shown: (transient.first_shown < transient.end_shown).then_some((transient.first_shown as usize, transient.end_shown as usize)), revision: transient.revision, query: transient.query.clone(), match_case: transient.match_case, active: transient.active.map(|at| at as usize), replacement: transient.replacement.clone() }
}

/// 🔭️ The mutation that makes the transient hold `view`.
pub fn set_view(view: &ViewState) -> SetView {
    let (zoom_mode, zoom_permille) = match view.mode {
        ZoomMode::FitPage => ("fit-page", 0),
        ZoomMode::FitWidth => ("fit-width", 0),
        ZoomMode::ActualSize => ("actual-size", 0),
        ZoomMode::Factor(factor) => ("factor", (factor * 1000.0).round() as u32),
        ZoomMode::Automatic(factor) => ("automatic", (factor * 1000.0).round() as u32),
    };
    let (first_shown, end_shown) = view.shown.map_or((0, 0), |(first, end)| (first as u32, end as u32));
    SetView { first_shown, end_shown, layers: view.layers.clone(), anchor: view.anchor.map(page::PageAnchor::encode).unwrap_or_default(), placement: view.placement.clone(), gesture: view.gesture.clone(), editing: view.editing.clone(), zoom_mode: zoom_mode.into(), zoom_permille, page: view.page as u32, revision: view.revision, query: view.query.clone(), match_case: view.match_case, active: view.active.map(|at| at as u32), replacement: view.replacement.clone(), tools: view.tools.clone(), comparison: view.comparison.clone(), comment_offset: view.comment_offset }
}

/// 🔬️ How an editor's own snapshot becomes the page model the view reduces over: borrowed for the 1.7 model, lifted for a dialect that stores less.
pub type PageLens<S> = for<'a> fn(&'a S) -> Result<Cow<'a, PdfSnapshot>, Fault>;

/// 🔬️ The lens of an editor whose snapshot already is the page model.
pub fn own_page(snapshot: &PdfSnapshot) -> Result<Cow<'_, PdfSnapshot>, Fault> {
    Ok(Cow::Borrowed(snapshot))
}

/// 🧵️ One view tool run: reduce, publish on the transient lane, settle.
pub struct ViewCommandWork<E: ArtifactEditor> {
    tool_id: &'static str,
    consumed: bool,
    lens: PageLens<E::Snapshot>,
    arranges: bool,
    editor: PhantomData<fn() -> E>,
}

impl<E: ArtifactEditor> ViewCommandWork<E> {
    pub fn new(tool_id: &'static str, lens: PageLens<E::Snapshot>, arranges: bool) -> Self {
        Self { tool_id, consumed: false, lens, arranges, editor: PhantomData }
    }
}

impl<E> ArtifactCommandWork<EditorApp<E>> for ViewCommandWork<E>
where
    E: ArtifactEditor<Transient = PdfViewTransient, TransientMutation = PdfViewTransientMutation> + 'static,
    E::Command: ViewCarrier,
    E::Presence: PresenceLane<Mutation = E::PresenceMutation>,
{
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &E::Command, _snapshot: &E::Snapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<E>>>) -> Option<usize> {
        command.view_edit().is_some_and(|(action, _)| is_view_action(action)).then_some(1)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn reports_progress(&self) -> bool {
        false
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<E>>, _cx: &mut semio_plugin::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<E>>, semio_plugin::__job::OriginalTurnFailure> {
        let settled: Result<_, Fault> = (|| {
            if std::mem::replace(&mut self.consumed, true) {
                return Err(Fault::from("pdf-view-work-repeated"));
            }
            let (action, payload) = input.command.view_edit().ok_or_else(|| Fault::from("pdf-view-route-mismatch"))?;
            let value: serde_json::Value = serde_json::from_str(payload).map_err(|_| Fault::from("pdf-view-payload-invalid"))?;
            let page_model = (self.lens)(input.snapshot)?;
            let index_source = Some(command_index_source(input.operation));
            if action == page::CHECK_SIGNATURES {
                let effects = checked_signatures(&page_model, revision_key(&input.operation.canonical_base_revision), &value);
                let ui_scope = semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: vec![page::SIGNATURES_BODY_KEY.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false };
                return Ok(ArtifactCommandWorkStep::Complete(Emit { ui_scope, effects, ..Default::default() }));
            }
            let page = if action == "go-to-page" { page::resolve_page(page_model.pages.len(), value["page"].as_u64().unwrap_or(0))? } else { 0 };
            let current = input.context.map(|context| view_state(context.transient.as_ref())).unwrap_or_default();
            if action == page::CONTINUE_FIND {
                return Ok(view_navigation_step(&page_model, &current, index_source, &value, |next| {
                    local_presence(input).follow(&page_model, &PresenceIntent::View { view: next.clone(), viewport: NOMINAL_VIEWPORT })
                }));
            }
            let intent = view_intent(action, page, &value).ok_or_else(|| Fault::from("pdf-view-route-mismatch"))?;
            if let ViewIntent::SetCommentOffset(offset) = intent {
                if current.comment_offset == Some(offset) {
                    return Ok(ArtifactCommandWorkStep::Complete(Emit { ui_scope: semio_plugin::kernel::UiDirtyScope::None, ..Default::default() }));
                }
                let next = ViewState { comment_offset: Some(offset), ..current };
                let ui_scope = semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: vec![page::COMMENTS_BODY_KEY.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false };
                return Ok(ArtifactCommandWorkStep::CompleteWithEphemeral {
                    emit: Emit { ui_scope, ..Default::default() },
                    ephemeral: EphemeralEmit { transient: vec![PdfViewTransientMutation::SetView(set_view(&next))], ..Default::default() },
                });
            }
            let forwarded = |effects| -> Result<ArtifactCommandWorkStep<EditorApp<E>>, Fault> { Ok(ArtifactCommandWorkStep::Complete(Emit { ui_scope: semio_plugin::kernel::UiDirtyScope::None, effects, ..Default::default() })) };
            match &intent {
                ViewIntent::ShowComparison(text) if !text.is_empty() => {
                    let Some(offered) = current_comparison(text, index_source) else { return forwarded(Vec::new()); };
                    if current_comparison(&current.comparison, index_source).is_some_and(|shown| shown.action_token() == offered.action_token()) {
                        return forwarded(Vec::new());
                    }
                }
                ViewIntent::GoToChange(_) => {
                    let report = current_comparison(&current.comparison, index_source);
                    if !report.is_some_and(|report| report.action_token() == value["extra"].as_str()) {
                        return forwarded(Vec::new());
                    }
                }
                _ => {}
            }
            let sheet = page::PageSheet::of(&page_model, &current);
            let selected = input.interaction.selection.get(page::OBJECT_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice());
            if current.placement == page::TEXT_TOOL {
                if let ViewIntent::Nudge(across, down) = intent {
                    let (next, effects) = page::keyboard_selection(&page_model, &sheet, &current, across, down);
                    return Ok(published(next, effects));
                }
                if matches!(intent, ViewIntent::DeleteSelection | ViewIntent::Arrange(_) | ViewIntent::EditText) {
                    return forwarded(Vec::new());
                }
            }
            if let ViewIntent::TextSelection(operation) = &intent {
                let ids = input.interaction.selection.get(page::TEXT_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice());
                if operation == "selectAll" {
                    let selection = page::TextSelection::all(&page_model, &current.layers);
                    let effect = page::selection_effect(&selection);
                    let gesture = page::TextGesture { selection, ..Default::default() }.encode();
                    return Ok(published(ViewState { gesture, ..current.clone() }, vec![effect]));
                }
                let held = page::TextGesture::decode(&page::reconciled_view(&page_model, &current, ids).gesture);
                let calls = held.map(|held| page::markup_calls(&page_model, &sheet, &held.selection, operation)).unwrap_or_default();
                return forwarded(calls.into_iter().map(|args| window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, "create-annotation", args)).collect());
            }
            if let Some((next, effects)) = tool_intent(&page_model, &current, &intent) {
                let emit = Emit { effects, ..Default::default() };
                return Ok(match next {
                    Some(next) => ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { transient: vec![PdfViewTransientMutation::SetView(set_view(&next))], ..Default::default() } },
                    None => ArtifactCommandWorkStep::Complete(emit),
                });
            }
            if let ViewIntent::Nudge(across, down) = intent {
                let changes = if self.arranges { page::nudge(&page_model, &sheet, selected, [f64::from(across), f64::from(down)], &current.layers) } else { Vec::new() };
                return forwarded((!changes.is_empty()).then(|| window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, "transform-objects", page::change_args(&changes))).into_iter().collect());
            }
            if intent == ViewIntent::Find {
                return forwarded(Vec::new());
            }
            if intent == ViewIntent::Print {
                return forwarded(vec![window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, "print-document", semio_framework_value::DslValue::from(serde_json::json!({})))]);
            }
            let mut effects = Vec::new();
            if action == "commit-text-edit" {
                let object = value["object"].as_str().unwrap_or("");
                if current.editing != object {
                    return forwarded(Vec::new());
                }
                let Some(text) = value["text"].as_str() else { return forwarded(Vec::new()); };
                if let Some(widget) = page::form_widget(&page_model, object) {
                    if matches!(&widget.control, page::FormControl::Text { value, .. } if value != text) {
                        effects.push(window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, "fill-form-field", semio_framework_value::DslValue::from(page::widget_fill_args(&widget, text))));
                    }
                } else if let Some(found) = page::find_object(&page_model, object).filter(|found| found.text != text) {
                    let args = serde_json::json!({ "page": page::page_number(found.page), "object": object, "text": text });
                    effects.push(window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, "set-text", semio_framework_value::DslValue::from(args)));
                }
            }
            if intent == ViewIntent::DeleteSelection {
                let calls = match selected.first().filter(|_| page::is_block(&page_model, selected)).and_then(|id| page::find_object(&page_model, id)) {
                    Some(first) => vec![semio_framework_value::DslValue::from(serde_json::json!({ "page": page::page_number(first.page), "object": page::block_ids(&page_model, &first.id).join(",") }))],
                    None => page::deletion_calls(selected),
                };
                return forwarded(calls.into_iter().map(|args| window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, "delete", args)).collect());
            }
            if let ViewIntent::Follow(key) = &intent {
                let Some(target) = page::follow_target(&page_model, key) else { return forwarded(Vec::new()) };
                let (next, effects) = followed(&page_model, &current, target);
                return Ok(match next {
                    Some(next) => ArtifactCommandWorkStep::CompleteWithEphemeral { emit: Emit { effects, ..Default::default() }, ephemeral: EphemeralEmit { transient: vec![PdfViewTransientMutation::SetView(set_view(&next))], ..Default::default() } },
                    None => forwarded(effects)?,
                });
            }
            if let ViewIntent::Arrange(operation) = &intent {
                let selected = input.interaction.selection.get(page::OBJECT_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice());
                return forwarded(page::arrange_call(selected, operation).into_iter().map(|args| window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, "arrange-objects", args)).collect());
            }
            if intent == ViewIntent::SetPlacement("page".into()) {
                let (name, args) = page::page_call(&page_model, current.page);
                return forwarded(vec![window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, name, args)]);
            }
            let mut next = retained_view_step(&page_model, Some(&sheet), &current, &intent, NOMINAL_VIEWPORT, index_source);
            if matches!(intent, ViewIntent::NextHit | ViewIntent::PreviousHit) && next == current {
                return forwarded(Vec::new());
            }
            if intent == ViewIntent::EditText {
                let Some(id) = page::editable_text(&page_model, &sheet, selected, &current.layers) else { return forwarded(Vec::new()) };
                (next.editing, next.gesture) = (id, String::new());
            }
            let continuation = if restarts_find(&current, &next) {
                let layout = page::PageLayout::of(&next);
                let next_sheet = (sheet.layout() != layout).then(|| page::PageSheet::arranged(&page_model, layout));
                with_document_index(&page_model, next_sheet.as_ref().unwrap_or(&sheet), index_source, &next.layers, |index| index.start_search(&page_model, &next.query, next.match_case))
            } else {
                None
            };
            let reported = matches!(intent, ViewIntent::ShowPageRange { .. });
            if reported && next == current {
                return forwarded(Vec::new());
            }
            effects.extend(page::text_tool_effects(&current, &next));
            let page_changed = next.page != current.page;
            let selects_page = action == "go-to-page" || page_changed && matches!(intent, ViewIntent::PreviousPage | ViewIntent::NextPage);
            if self.arranges && selects_page && !page_model.pages.is_empty() {
                effects.push(page::select_effect(&format!("p{}:paper", next.page), "replace"));
            }
            let turned = page_changed || next.mode != current.mode;
            let ui_scope = if reported {
                let bodies: &[&str] = match (page_changed, turned) {
                    (true, _) => &[page::BODY_KEY, page::VIEW_CONTROLS_BODY_KEY, page::TEXT_LAYER_BODY_KEY, page::OUTLINE_BODY_KEY, page::COMMENTS_BODY_KEY, page::INSPECTOR_BODY_KEY],
                    (false, true) => &[page::BODY_KEY, page::VIEW_CONTROLS_BODY_KEY, page::TEXT_LAYER_BODY_KEY],
                    (false, false) => &[page::BODY_KEY],
                };
                semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: bodies.iter().map(|body| (*body).into()).collect(), panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }
            } else if page::only_navigates(&current, &next) {
                let mut window_bodies: Vec<String> = [page::BODY_KEY, page::VIEW_CONTROLS_BODY_KEY, page::TEXT_LAYER_BODY_KEY, page::OUTLINE_BODY_KEY, page::COMMENTS_BODY_KEY].into_iter().map(str::to_owned).collect();
                if page_changed { window_bodies.push(page::INSPECTOR_BODY_KEY.into()); }
                semio_plugin::kernel::UiDirtyScope::Partial { window_bodies, panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: true, labels: false }
            } else {
                semio_plugin::kernel::UiDirtyScope::Full
            };
            effects.extend(continuation.into_iter().map(search_continuation));
            let presence = if reported && !turned { Default::default() } else { local_presence(input).follow(&page_model, &PresenceIntent::View { view: next.clone(), viewport: NOMINAL_VIEWPORT }) };
            Ok(ArtifactCommandWorkStep::CompleteWithEphemeral {
                emit: Emit { ui_scope, effects, ..Default::default() },
                ephemeral: EphemeralEmit { transient: vec![PdfViewTransientMutation::SetView(set_view(&next))], presence, ..Default::default() },
            })
        })();
        settled.map_err(semio_plugin::__job::OriginalTurnFailure::from)
    }
}

/// 🧰️ What an intent of the armed crop tool or of the page stamps asks for: the next view, if it changes, and the page edits to run. `None` for every other intent.
pub fn tool_intent(snapshot: &PdfSnapshot, view: &ViewState, intent: &ViewIntent) -> Option<(Option<ViewState>, Vec<semio_plugin::Effect>)> {
    let settings = page::ToolSettings::decode(&view.tools);
    let edit = |action: &str, args: serde_json::Value| window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, action, semio_framework_value::DslValue::from(args));
    let current = view.page.min(snapshot.pages.len().saturating_sub(1));
    let sheet = page::PageSheet::of(snapshot, view);
    let cropping = view.placement == page::CROP_MODE;
    let pending = |crop: page::PendingCrop| {
        let mut settings = settings.clone();
        settings.crop = Some(crop);
        let mut next = view.clone();
        next.tools = settings.encode();
        (Some(next), Vec::new())
    };
    let cropped = |page_index: usize, margins: String| {
        let mut next = view.clone();
        next.placement.clear();
        next.gesture.clear();
        next.tools = page::without_pending_crop(&view.tools);
        (Some(next), vec![edit("crop-pages", serde_json::json!({ "page": page::page_number(page_index), "text": margins, "extra": settings.crop_pages }))])
    };
    let apply = || settings.crop.and_then(|crop| page::crop_margins(snapshot, &sheet, crop.page, crop.rect).map(|[left, top, right, bottom]| cropped(crop.page, format!("{left} {top} {right} {bottom}")))).unwrap_or_default();
    let stepped = |intent: ViewIntent| (Some(reduce_view(snapshot, view, &intent, NOMINAL_VIEWPORT, &[])), Vec::new());
    if settings.presenting {
        match intent {
            ViewIntent::Nudge(across, down) => return Some(stepped(if i32::from(*across) + i32::from(*down) > 0 { ViewIntent::NextPage } else { ViewIntent::PreviousPage })),
            ViewIntent::EditText => return Some(stepped(ViewIntent::NextPage)),
            ViewIntent::DeleteSelection | ViewIntent::Arrange(_) => return Some(Default::default()),
            _ => {}
        }
    }
    Some(match intent {
        ViewIntent::ApplyCrop => apply(),
        ViewIntent::ResetCrop => cropped(settings.crop.map_or(current, |crop| crop.page), "reset".into()),
        ViewIntent::EditText if cropping => match settings.crop {
            Some(_) => apply(),
            None => page::default_crop(&sheet, current).map(pending).unwrap_or_default(),
        },
        ViewIntent::Nudge(across, down) if cropping => settings.crop.or_else(|| page::default_crop(&sheet, current)).map(|crop| pending(page::nudge_crop(&sheet, crop, *across, *down))).unwrap_or_default(),
        ViewIntent::ApplyStamp(stamp) => {
            let text = settings.stamp_text.trim();
            let (slot, text) = match stamp.as_str() {
                "header" => ("header-center", text),
                "footer" => ("footer-center", text),
                "page-number" => ("footer-right", if text.is_empty() { "{page} / {pages}" } else { text }),
                "watermark" => ("watermark", text),
                _ => return Some(Default::default()),
            };
            let effects = if text.is_empty() { Vec::new() } else { vec![edit("stamp-pages", serde_json::json!({ "object": slot, "text": text, "extra": settings.stamp_pages, "x": settings.stamp_start }))] };
            (None, effects)
        }
        ViewIntent::RemoveStamps => (None, vec![edit("remove-stamps", serde_json::json!({ "object": "" }))]),
        _ => return None,
    })
}

/// 🔤️ Publishes the view a text selection step leaves and repaints the canvas overlay and the text layer.
fn published<E>(view: ViewState, effects: Vec<semio_plugin::Effect>) -> ArtifactCommandWorkStep<EditorApp<E>>
where
    E: ArtifactEditor<Transient = PdfViewTransient, TransientMutation = PdfViewTransientMutation>,
{
    let ui_scope = semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: vec![page::BODY_KEY.into(), page::TEXT_LAYER_BODY_KEY.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false };
    ArtifactCommandWorkStep::CompleteWithEphemeral { emit: Emit { ui_scope, effects, ..Default::default() }, ephemeral: EphemeralEmit { transient: vec![PdfViewTransientMutation::SetView(set_view(&view))], ..Default::default() } }
}

/// 🧭️ The view and host effects following `target` leads to: a page is shown at its position, an address is opened by the host.
pub fn followed(snapshot: &PdfSnapshot, view: &ViewState, target: page::FollowTarget) -> (Option<ViewState>, Vec<semio_plugin::Effect>) {
    match target {
        page::FollowTarget::Address(url) => (None, vec![semio_plugin::Effect::OpenExternalUrl { url }]),
        page::FollowTarget::Page { page, anchor, zoom } => {
            let intent = ViewIntent::ShowDestination { page, anchor, zoom };
            (Some(reduce_view(snapshot, view, &intent, NOMINAL_VIEWPORT, &[])), Vec::new())
        }
    }
}

/// 🖱️ One pointer tool run: a press places the armed insert or starts a gesture, moves follow it on the transient lane, the release commits it once and a double click opens the text under the pointer.
pub struct PointerCommandWork<E: ArtifactEditor> {
    tool_id: &'static str,
    consumed: bool,
    editor: PhantomData<fn() -> E>,
}

impl<E> ArtifactCommandWork<EditorApp<E>> for PointerCommandWork<E>
where
    E: ArtifactEditor<Snapshot = PdfSnapshot, Transient = PdfViewTransient, TransientMutation = PdfViewTransientMutation> + 'static,
    E::Command: ViewCarrier,
{
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &E::Command, _snapshot: &E::Snapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<E>>>) -> Option<usize> {
        command.view_edit().is_some_and(|(action, _)| action == self.tool_id).then_some(1)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn reports_progress(&self) -> bool {
        false
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<E>>, _cx: &mut semio_plugin::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<E>>, semio_plugin::__job::OriginalTurnFailure> {
        let settled: Result<_, Fault> = (|| {
            if std::mem::replace(&mut self.consumed, true) {
                return Err(Fault::from("pdf-pointer-work-repeated"));
            }
            let (_, payload) = input.command.view_edit().ok_or_else(|| Fault::from("pdf-pointer-route-mismatch"))?;
            let view = input.context.map(|context| view_state(context.transient.as_ref())).unwrap_or_default();
            let selected = input.interaction.selection.get(page::OBJECT_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice());
            let step = page::pointer_step(input.snapshot, selected, &view, page::PointerMode::Edit, self.tool_id, payload)?;
            if let Some(target) = step.follow {
                let (next, effects) = followed(input.snapshot, &view, target);
                let emit = Emit { effects, ..Default::default() };
                return Ok(match next {
                    Some(next) => ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { transient: vec![PdfViewTransientMutation::SetView(set_view(&next))], ..Default::default() } },
                    None => ArtifactCommandWorkStep::Complete(emit),
                });
            }
            let mut effects = step.effects;
            if !step.changes.is_empty() {
                effects.push(window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, "transform-objects", page::change_args(&step.changes)));
            }
            if let Some((name, args)) = step.placement {
                effects.push(window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, name, args));
            }
            let ui_scope = if step.view.is_none() && effects.is_empty() {
                semio_plugin::kernel::UiDirtyScope::None
            } else {
                let mut window_bodies = vec![page::BODY_KEY.into()];
                if let Some(next) = &step.view {
                    if next.tools != view.tools || next.page != view.page {
                        window_bodies.push(page::VIEW_CONTROLS_BODY_KEY.into());
                    }
                    if next.page != view.page {
                        window_bodies.extend([page::TEXT_LAYER_BODY_KEY, page::OUTLINE_BODY_KEY, page::COMMENTS_BODY_KEY, page::INSPECTOR_BODY_KEY].map(str::to_owned));
                    }
                }
                semio_plugin::kernel::UiDirtyScope::Partial { window_bodies, panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }
            };
            let emit = Emit { ui_scope, effects, ..Default::default() };
            Ok(match step.view {
                Some(next) => ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { transient: vec![PdfViewTransientMutation::SetView(set_view(&next))], ..Default::default() } },
                None => ArtifactCommandWorkStep::Complete(emit),
            })
        })();
        settled.map_err(semio_plugin::__job::OriginalTurnFailure::from)
    }
}

fn local_presence<E: ArtifactEditor + 'static>(input: &ArtifactCommandInputs<'_, EditorApp<E>>) -> E::Presence {
    input.context.and_then(|context| context.presence_view()).map(|view| view.local.clone()).unwrap_or_default()
}

/// 👥️ One presence tool run: the collaborator's pointer or caret becomes the next presence, published on the presence lane only; the document and the view are never touched.
pub struct PresenceCommandWork<E: ArtifactEditor> {
    tool_id: &'static str,
    consumed: bool,
    lens: PageLens<E::Snapshot>,
    editor: PhantomData<fn() -> E>,
}

impl<E: ArtifactEditor> PresenceCommandWork<E> {
    pub fn new(tool_id: &'static str, lens: PageLens<E::Snapshot>) -> Self {
        Self { tool_id, consumed: false, lens, editor: PhantomData }
    }
}

impl<E> ArtifactCommandWork<EditorApp<E>> for PresenceCommandWork<E>
where
    E: ArtifactEditor + 'static,
    E::Command: ViewCarrier,
    E::Presence: PresenceLane<Mutation = E::PresenceMutation>,
{
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &E::Command, _snapshot: &E::Snapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<E>>>) -> Option<usize> {
        command.view_edit().is_some_and(|(action, _)| is_presence_action(action)).then_some(1)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn reports_progress(&self) -> bool {
        false
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<E>>, _cx: &mut semio_plugin::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<E>>, semio_plugin::__job::OriginalTurnFailure> {
        let settled: Result<_, Fault> = (|| {
            if std::mem::replace(&mut self.consumed, true) {
                return Err(Fault::from("pdf-presence-work-repeated"));
            }
            let (action, payload) = input.command.view_edit().ok_or_else(|| Fault::from("pdf-presence-route-mismatch"))?;
            let value: serde_json::Value = serde_json::from_str(payload).map_err(|_| Fault::from("pdf-presence-payload-invalid"))?;
            let page_model = (self.lens)(input.snapshot)?;
            let intent = presence_intent(action, &value, page_model.pages.len()).map_err(page::page_fault)?.ok_or_else(|| Fault::from("pdf-presence-route-mismatch"))?;
            let presence = local_presence(input).follow(&page_model, &intent);
            Ok(ArtifactCommandWorkStep::CompleteWithEphemeral { emit: Emit::default(), ephemeral: EphemeralEmit { presence, ..Default::default() } })
        })();
        settled.map_err(semio_plugin::__job::OriginalTurnFailure::from)
    }
}

/// 🧵️ The work of `tool_id` over a page model reached through `lens`: the view work for a view tool, `fallback` for every other tool.
pub fn lifted_view_work<E>(tool_id: &'static str, lens: PageLens<E::Snapshot>, fallback: impl FnOnce(&'static str) -> Box<dyn ArtifactCommandWork<EditorApp<E>>>) -> Box<dyn ArtifactCommandWork<EditorApp<E>>>
where
    E: ArtifactEditor<Transient = PdfViewTransient, TransientMutation = PdfViewTransientMutation> + 'static,
    E::Command: ViewCarrier,
    E::Presence: PresenceLane<Mutation = E::PresenceMutation>,
{
    page_view_work::<E>(tool_id, lens, false, fallback)
}

fn page_view_work<E>(tool_id: &'static str, lens: PageLens<E::Snapshot>, arranges: bool, fallback: impl FnOnce(&'static str) -> Box<dyn ArtifactCommandWork<EditorApp<E>>>) -> Box<dyn ArtifactCommandWork<EditorApp<E>>>
where
    E: ArtifactEditor<Transient = PdfViewTransient, TransientMutation = PdfViewTransientMutation> + 'static,
    E::Command: ViewCarrier,
    E::Presence: PresenceLane<Mutation = E::PresenceMutation>,
{
    if is_view_action(tool_id) {
        Box::new(ViewCommandWork::<E>::new(tool_id, lens, arranges))
    } else if is_presence_action(tool_id) {
        Box::new(PresenceCommandWork::<E>::new(tool_id, lens))
    } else {
        fallback(tool_id)
    }
}

/// 🧵️ [`lifted_view_work`] for an editor whose snapshot is the page model.
pub fn view_work<E>(tool_id: &'static str, fallback: impl FnOnce(&'static str) -> Box<dyn ArtifactCommandWork<EditorApp<E>>>) -> Box<dyn ArtifactCommandWork<EditorApp<E>>>
where
    E: ArtifactEditor<Snapshot = PdfSnapshot, Transient = PdfViewTransient, TransientMutation = PdfViewTransientMutation> + 'static,
    E::Command: ViewCarrier,
    E::Presence: PresenceLane<Mutation = E::PresenceMutation>,
{
    if POINTER_TOOLS.contains(&tool_id) {
        return Box::new(PointerCommandWork::<E> { tool_id, consumed: false, editor: PhantomData });
    }
    page_view_work::<E>(tool_id, own_page, true, fallback)
}

/// 🧾️ Refuses a Find edit before reducing it if the rendered source has changed.
pub fn validate_find_replace_command(command: &impl ViewCarrier, operation: Option<&semio_plugin::AppOperationContext>) -> Result<(), Fault> {
    match command.view_edit() {
        Some((action @ ("replace-match" | "replace-all"), payload)) => page::verify_find_replacement_source(action, payload, operation),
        _ => Ok(()),
    }
}

fn checked_find_replace_reduce<E: BoundedNativeEditingEditor>(
    command: &E::Command,
    snapshot: &E::Snapshot,
    _config: &E::Config,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<E>>>,
    operation: &semio_plugin::AppOperationContext,
) -> Result<Emit<E::Mutation, E::ConfigMutation, E::DraftMutation>, Fault>
where E::Command: ViewCarrier
{
    if !matches!(command.view_edit(), Some(("replace-match" | "replace-all", _))) { return Err(Fault::from("pdf-find-route-mismatch")); }
    validate_find_replace_command(command, Some(operation))?;
    E::finalize_edit_emission(E::native_edit_mutations(command, snapshot)?, snapshot, operation)
}

/// 🧵️ [`view_work`] over the shared bounded native edit work, for editors with no further native work.
pub fn bounded_view_work<E>(tool_id: &'static str) -> Box<dyn ArtifactCommandWork<EditorApp<E>>>
where
    E: BoundedNativeEditingEditor<Snapshot = PdfSnapshot, Transient = PdfViewTransient, TransientMutation = PdfViewTransientMutation> + 'static,
    E::Command: ViewCarrier,
    E::Presence: PresenceLane<Mutation = E::PresenceMutation>,
{
    view_work::<E>(tool_id, |tool| {
        if tool == page::COMPARE_TOOLS[0] {
            return Box::new(page::CompareWork::<EditorApp<E>>::new(
                |command| match command.view_edit() {
                    Some(("compare-document", payload)) => Some(payload),
                    _ => None,
                },
                E::NATIVE_MAXIMUM_WORK_ITEMS,
            ));
        }
        if matches!(tool, "replace-match" | "replace-all") { return Box::new(BoundedArtifactCommandWork::new(tool, checked_find_replace_reduce::<E>, E::native_edit_extent)); }
        bounded_native_edit_work::<E>(tool)
    })
}
/// 🔌️ The page window painter an editor's main window supplies: snapshot, selected object, view, viewport, highlights.
pub type MainRender = fn(&PdfSnapshot, &[String], &ViewState, (f64, f64), Vec<OverlayLayer>, &semio_plugin::ViewModel, Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode>;

/// 🖼️ Renders the bodies every PDF editor shares (page window through the view, thumbnails, text layer, inspector); `None` for any other body.
pub fn render_page_body(body_key: &str, doc: &ArtifactView<'_, PdfSnapshot>, controller: &str, interaction: Option<&semio_plugin::app::InteractionView<'_>>, transient: Option<&PdfViewTransient>, view_model: &semio_plugin::ViewModel, locale: Locale, main: MainRender) -> Option<UiAssemblyResult<ComponentTree>> {
    render_page_body_of(body_key, doc.snapshot, &|| semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc), render_index_source(doc), controller, interaction, transient, view_model, locale, main, doc.has_local_operation("compare-document"))
}

/// 🖼️ [`render_page_body`] over a page model the caller already holds, with the publication revision asked for only when a body needs it.
#[allow(clippy::too_many_arguments)]
pub fn render_page_body_of(body_key: &str, snapshot: &PdfSnapshot, revision: &dyn Fn() -> UiAssemblyResult<semio_plugin::UiPublicationRevision>, index_source: Option<page::DocumentIndexSource<'_>>, controller: &str, interaction: Option<&semio_plugin::app::InteractionView<'_>>, transient: Option<&PdfViewTransient>, view_model: &semio_plugin::ViewModel, locale: Locale, main: MainRender, compare_pending: bool) -> Option<UiAssemblyResult<ComponentTree>> {
    render_page_body_peers(body_key, snapshot, revision, index_source, controller, interaction, transient, view_model, locale, main, compare_pending, &|interaction| interaction_samples(interaction, page::OBJECT_DOMAIN, &page::object_page_of(snapshot)))
}

/// 👥️ [`render_page_body_of`] with the collaborators supplied by `samples` from the interaction view; editors that receive typed presence pass [`typed_samples`] here.
#[allow(clippy::too_many_arguments)]
pub fn render_page_body_peers(body_key: &str, snapshot: &PdfSnapshot, revision: &dyn Fn() -> UiAssemblyResult<semio_plugin::UiPublicationRevision>, index_source: Option<page::DocumentIndexSource<'_>>, controller: &str, interaction: Option<&semio_plugin::app::InteractionView<'_>>, transient: Option<&PdfViewTransient>, view_model: &semio_plugin::ViewModel, locale: Locale, main: MainRender, compare_pending: bool, samples: &dyn Fn(&semio_plugin::app::InteractionView<'_>) -> Vec<PeerSample>) -> Option<UiAssemblyResult<ComponentTree>> {
    let selected = interaction.map_or(&[][..], |interaction| interaction.selection(page::OBJECT_DOMAIN).ids.as_slice());
    let peers = || interaction.map_or_else(PeerBoard::default, |interaction| PeerBoard::of_samples(samples(interaction)));
    let built = match body_key {
        page::BODY_KEY => {
            let text = interaction.map_or(&[][..], |interaction| interaction.selection(page::TEXT_DOMAIN).ids.as_slice());
            let view = page::reconciled_view(snapshot, &transient.map(view_state).unwrap_or_default(), text);
            let framed = if view.placement == page::TEXT_TOOL { &[][..] } else { selected };
            let overlay = peers().overlay(0, view.page as u32);
            let shown = page::shown_pages(snapshot, &view);
            let layers = with_document_index(snapshot, &page::PageSheet::of(snapshot, &view), index_source, &view.layers, |index| {
                let mut layers = if view.query.is_empty() {
                    Vec::new()
                } else if index_source.is_some() {
                    index.search_highlight_layers(snapshot, &view.query, view.match_case, shown.clone(), view.active)
                } else {
                    index.preview_search_highlights(snapshot, &view.query, view.match_case, shown.clone())
                };
                layers.extend(page::peer_overlay_layers(index, snapshot, &overlay));
                if let Some(report) = current_comparison(&view.comparison, index_source) {
                    let (marked, _) = page::shown_hits(&report.active_hits(), None, &shown);
                    layers.extend(indexed_hit_layers(index, snapshot, &marked, Some(0)));
                }
                layers
            });
            main(snapshot, framed, &view, NOMINAL_VIEWPORT, layers, view_model, locale)
        }
        page::VIEW_CONTROLS_BODY_KEY => return Some(render_view_body(snapshot, index_source, controller, transient, true, &page::PLACEMENT_KINDS, locale)),
        page::THUMBNAILS_BODY_KEY => {
            let overlay = peers().overlay(0, 0);
            page::render_thumbnail_strip_marked(snapshot, &semio_plugin::TreeWindows::for_body(view_model, body_key), controller, page::OBJECT_DOMAIN, locale, selected, &mut page::page_pictures(snapshot, &page::PageSheet::of(snapshot, &transient.map(view_state).unwrap_or_default()), &transient.map(view_state).unwrap_or_default().layers), &|page| overlay.on_page(page as u32).iter().map(|mark| mark.caption(locale)).collect())
        }
        page::TEXT_LAYER_BODY_KEY => {
            let hovered = interaction.and_then(|interaction| interaction.hover(page::OBJECT_DOMAIN, "pointer").ids.first().map(String::as_str));
            let view = transient.map(view_state).unwrap_or_default();
            let text = interaction.map_or(&[][..], |interaction| interaction.selection(page::TEXT_DOMAIN).ids.as_slice());
            let view = page::reconciled_view(snapshot, &view, text);
            page::render_text_layer_reporting(snapshot, controller, view.page, hovered, &view.layers, locale, page::selection_report(snapshot, &view, locale))
        }
        page::COMMENTS_BODY_KEY => page::render_comments(snapshot, controller, transient.map_or(0, |transient| transient.page as usize), transient.and_then(|transient| transient.comment_offset), locale),
        page::OUTLINE_BODY_KEY => page::render_outline(snapshot, &semio_plugin::TreeWindows::for_body(view_model, body_key), controller, transient.map_or(0, |transient| view_state(transient).page), true, locale),
        page::LAYERS_BODY_KEY => page::render_layers(snapshot, &semio_plugin::TreeWindows::for_body(view_model, body_key), controller, &transient.map(view_state).unwrap_or_default().layers, true, locale),
        page::SIGNATURES_BODY_KEY => page::render_signatures(snapshot, revision().ok().map(|revision| revision.0), controller, locale),
        page::COMPARE_BODY_KEY => {
            let comparison = transient.map_or("", |transient| transient.comparison.as_str());
            let report = current_comparison(comparison, index_source);
            page::render_compare(report.as_ref(), &semio_plugin::TreeWindows::for_body(view_model, body_key), controller, locale, compare_pending, !comparison.is_empty() && report.is_none())
        }
        page::ACCESSIBILITY_BODY_KEY => {
            let view = transient.map(view_state).unwrap_or_default();
            let sheet = page::PageSheet::of(snapshot, &view);
            let findings = with_document_index(snapshot, &sheet, index_source, &view.layers, |index| index.accessibility_findings(snapshot));
            page::render_accessibility(snapshot, &findings, &semio_plugin::TreeWindows::for_body(view_model, body_key), controller, true, locale)
        }
        page::ATTACHMENTS_BODY_KEY => page::render_attachments(snapshot, &semio_plugin::TreeWindows::for_body(view_model, body_key), controller, true, locale),
        page::INSPECTOR_BODY_KEY => revision().and_then(|revision| page::render_inspector(snapshot, transient.map_or(0, |view| view.page as usize), (!selected.is_empty()).then(|| selected.join(",")).as_deref(), &semio_plugin::TreeWindows::for_body(view_model, body_key), controller, revision, locale)),
        _ => return None,
    };
    Some(built.map(built_to_component_tree))
}

/// 🧭️ The view controls body over `snapshot`, offering to insert `placements`.
pub fn render_view_body(snapshot: &PdfSnapshot, index_source: Option<page::DocumentIndexSource<'_>>, controller: &str, transient: Option<&PdfViewTransient>, replaces: bool, placements: &[&str], locale: Locale) -> UiAssemblyResult<ComponentTree> {
    let view = transient.map(view_state).unwrap_or_default();
    let (search, hit) = if view.query.is_empty() || index_source.is_none() {
        (None, None)
    } else {
        with_document_index(snapshot, &page::PageSheet::of(snapshot, &view), index_source, &view.layers, |index| {
            let (progress, hits) = index.results(snapshot, &view.query, view.match_case);
            (Some(progress), page::select_find_hit(&view, hits).cloned())
        })
    };
    let editing = match (replaces, index_source) {
        (false, _) => page::FindEditing::Hidden,
        (true, Some(source)) => page::FindEditing::Committed { source, hit: hit.as_ref() },
        (true, None) => page::FindEditing::Unavailable,
    };
    page::render_view_controls_of(editing, controller, &view, snapshot.pages.len(), page::resolve_zoom(snapshot, &view, NOMINAL_VIEWPORT), search, placements, page::stamped_pages(snapshot), locale).map(built_to_component_tree)
}

/// 🫧️ Declares the two stores a transient lane needs inside an `ArtifactEditor` impl.
#[macro_export]
macro_rules! view_lane_stores {
    () => {
        fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn semio_plugin::plugin_app_close_prelude::store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
            Some(semio_plugin::bounded_transient_preparation_factory::<Self::Transient, Self::TransientMutation>())
        }
        fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn semio_plugin::plugin_app_close_prelude::store::SnapshotRetirementFactory<Self::Transient>>> {
            Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Transient>())
        }
    };
}
//#endregion 🧵️ViewWork

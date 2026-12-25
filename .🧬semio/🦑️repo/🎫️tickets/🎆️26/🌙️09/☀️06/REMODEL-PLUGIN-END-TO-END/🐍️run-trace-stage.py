"""Stages the finalized-run preview release and the starved UI progress fix: base/ = the file in ~/.rb/rm, new/ = that file changed."""
import pathlib, shutil, textwrap
home = pathlib.Path.home(); rm = home / ".rb/rm"; work = home / ".rb/work/run-trace"
TR = "🧰️framework/🔨️modules/⏯️tool-run"
P = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
PT = f"{P}/⏯️tool-run"

def stage(rel, text):
    for side in ("base", "new"):
        (work / side / rel).parent.mkdir(parents=True, exist_ok=True)
    if (rm / rel).exists():
        shutil.copyfile(rm / rel, work / "base" / rel)
    (work / "new" / rel).write_text(text)

def source(rel):
    return (rm / rel).read_text()

def swap(text, old, new, rel):
    assert text.count(old) == 1, (rel, old[:80], text.count(old))
    return text.replace(old, new)

rel = f"{TR}/🚦️lifecycle/🦀️.rs"
stage(rel, swap(source(rel), "/// 🎰️ The reducer's view of the single per-instance ledger slot.", '''/// 👻️ Whether a run's trace is drawn. A mutating run's trace previews the content it is about to publish, so it gives way once
/// that content is in the document: when the publication is complete. A read-only run's trace is its result and stays.
/// Cases: `🧪️tests/🧫️fixtures/👻️trace-visibility.json`.
pub fn tool_run_shows_trace(state: ToolRunState, mutating: bool, published: bool) -> bool {
    !(mutating && (state == ToolRunState::Finalized || state == ToolRunState::Finalizing && published))
}

/// 🎰️ The reducer's view of the single per-instance ledger slot.''', rel))

rel = f"{TR}/🚦️lifecycle/🟦️.ts"
stage(rel, swap(source(rel), "/** ⚙️ The pure §2.2 reducer of one run slot;", '''/** 👻️ Whether a run's trace is drawn: a mutating run's trace previews the content it publishes and gives way once that content is in the document; a read-only run's trace is its result and stays. */
export function toolRunShowsTrace(state: ToolRunState, mutating: boolean, published: boolean): boolean {
  return !(mutating && (state === "finalized" || (state === "finalizing" && published)));
}

/** ⚙️ The pure §2.2 reducer of one run slot;''', rel))

states = ["starting", "running", "paused", "complete", "finalizing", "finalized", "aborting", "aborted", "faulted"]
rows = []
for state in states:
    for mutating in (True, False):
        for published in ((False, True) if state in ("finalizing", "finalized") else (False,)):
            shown = not (mutating and (state == "finalized" or state == "finalizing" and published))
            rows.append(f'    {{ "state": "{state}", "mutating": {str(mutating).lower()}, "published": {str(published).lower()}, "shown": {str(shown).lower()} }}')
rel = f"{TR}/🧪️tests/🧫️fixtures/👻️trace-visibility.json"
stage(rel, '{\n  "schema": "semio.framework.tool-run.trace-visibility-law.v1",\n  "cases": [\n' + ",\n".join(rows) + "\n  ]\n}\n")

rel = f"{TR}/🧬️schema/🔣️.json"
definition = '''
    "ToolRunTraceVisibilityLaw": {
      "type": "object",
      "additionalProperties": false,
      "required": ["schema", "cases"],
      "properties": {
        "schema": { "const": "semio.framework.tool-run.trace-visibility-law.v1" },
        "cases": {
          "type": "array",
          "minItems": 1,
          "items": {
            "type": "object",
            "additionalProperties": false,
            "required": ["state", "mutating", "published", "shown"],
            "properties": {
              "state": { "enum": ["starting", "running", "paused", "complete", "finalizing", "finalized", "aborting", "aborted", "faulted"] },
              "mutating": { "type": "boolean" },
              "published": { "type": "boolean" },
              "shown": { "type": "boolean" }
            }
          }
        }
      }
    },'''
stage(rel, swap(source(rel), '"$defs": {', '"$defs": {' + definition, rel))

rel = f"{TR}/🧪️tests/🧪️conformance/🟦️.ts"
text = source(rel)
text = swap(text, 'import { isToolRunTerminal, ', 'import { toolRunShowsTrace } from "../../🚦️lifecycle/🟦️.ts";\nimport traceVisibility from "../🧫️fixtures/👻️trace-visibility.json";\nimport { isToolRunTerminal, ', rel)
text = text.rstrip("\n") + '''

describe("tool run trace visibility", () => {
  test("the shared cases hold and match the schema", () => {
    const validate = new Ajv({ strict: false }).compile({ $defs: schema.$defs, $ref: "#/$defs/ToolRunTraceVisibilityLaw" });
    expect(validate(traceVisibility), JSON.stringify(validate.errors)).toBe(true);
    for (const row of traceVisibility.cases) expect(toolRunShowsTrace(row.state as never, row.mutating, row.published), JSON.stringify(row)).toBe(row.shown);
  });
});
'''
stage(rel, text)

rel = f"{TR}/🧪️tests/🔬️unit/🦀️.rs"
stage(rel, source(rel).rstrip("\n") + '''

#[test]
fn a_trace_is_drawn_as_the_shared_cases_say() {
    let law: Value = serde_json::from_str(crate::fixture_text("🧪️tests/🧫️fixtures/👻️trace-visibility.json")).expect("trace visibility cases");
    for row in law["cases"].as_array().expect("cases") {
        let state = ToolRunState::parse(row["state"].as_str().expect("state")).expect("a lifecycle state");
        assert_eq!(tool_run_shows_trace(state, row["mutating"].as_bool().expect("mutating"), row["published"].as_bool().expect("published")), row["shown"].as_bool().expect("shown"), "{row}");
    }
}
''')

rel = f"{PT}/📒️driver-and-ledger/🦀️.rs"
text = source(rel)
text = swap(text, '''            Some(entry) => entry.trace.delta_after(cursor, byte_budget),''', '''            Some(entry) => Self::entry_trace_delta(entry, cursor, byte_budget)?,''', rel)
text = swap(text, '''        let delta = entry.trace.delta_after(cursor, byte_budget);
        let backlog = delta.next < entry.trace.next_page();''', '''        let delta = Self::entry_trace_delta(entry, cursor, byte_budget);
        let backlog = delta.as_ref().is_some_and(|delta| delta.next < entry.trace.next_page() && !(delta.clear && delta.pages.is_empty()));''', rel)
text = swap(text, '''            self.ui_dirty = true;
        }
        tool_run_trace_lane_text(&delta)
    }''', '''            self.ui_dirty = true;
        }
        tool_run_trace_lane_text(&delta?)
    }''', rel)
text = swap(text, "    /// 📼️ Base64url (unpadded) `ToolRunTraceDelta`", '''    /// 👻️ What a window holding `cursor` receives of `entry`'s trace: the pages after it, or one clear once the run's published
    /// result shows in its place ([`semio_framework_tool_run::tool_run_shows_trace`]). The records stay for the panel until
    /// the run is dismissed.
    fn entry_trace_delta(entry: &ToolRunEntry<A>, cursor: Option<ToolRunTraceCursor>, byte_budget: usize) -> Option<ToolRunTraceDelta> {
        if semio_framework_tool_run::tool_run_shows_trace(entry.slot.state, entry.definition.mutating, entry.finalize.as_ref().is_some_and(|finalize| finalize.published)) {
            return Some(entry.trace.delta_after(cursor, byte_budget));
        }
        cursor.is_none_or(|cursor| cursor.page > 0).then(|| ToolRunTraceDelta { identity: entry.identity, clear: true, next: 0, pages: Vec::new() })
    }

    /// 📼️ Base64url (unpadded) `ToolRunTraceDelta`''', rel)
stage(rel, text)

rel = f"{P}/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs"
text = source(rel)
start = "    let mut leftover = None;\n    if let Some(progress) = app.take_typed_operation_ui_progress() {"
end = "    app.publish_local_interaction_query_reply(&mut output.frames, 4);\n    Ok((output, leftover))\n}"
a = text.index(start); b = text.index(end, a)
text = text[:a] + "    let leftover = push_typed_operation_ui_progress(app, &mut output);\n" + text[b:]
text = swap(text, "if output.ownership_receipt_pending(){return Ok((output,None))}", "if output.ownership_receipt_pending(){let leftover=if pages.is_some(){push_tool_run_ui_progress(app,&mut output)}else{None};return Ok((output,leftover))}", rel)
text = swap(text, '''        output.bind_window_posting(before,cx.retained_progress(),reserved,original,recipient,pending_admission)?;
        return Ok((output, None));''', '''        output.bind_window_posting(before,cx.retained_progress(),reserved,original,recipient,pending_admission)?;
        let leftover = if pages.is_some() { push_tool_run_ui_progress(app, &mut output) } else { None };
        return Ok((output, leftover));''', rel)
helpers = '''/// 🖼️ Frames the UI progress the app owes its host and answers the interaction view it carried.
fn push_typed_operation_ui_progress<PA: PluginApp>(app: &mut PA, output: &mut PluginExchangeOutput) -> Option<TypedOperationLeftover> {
    let progress = app.take_typed_operation_ui_progress()?;
    output.frames.push(::semio_framework_async::poll::resolve_ready(protocol::encode_app_frame(&protocol::AppFrame::Invocation {
        in_reply_to: 0,
        output: progress.leftover.as_ref().map(|leftover| encode_wire_serialized(&leftover.view)).unwrap_or_default(),
        diagnostics: Vec::new(),
        ui_scope: encode_wire_serialized(&progress.ui_scope),
        history_patch: progress.history_patch.as_ref().map(encode_wire_serialized).unwrap_or_default(),
        messages: Vec::new(),
        mutations: Vec::new(),
        inverse_group: Vec::new(),
    })));
    progress.leftover
}
/// 🚰️ A tool run retiring its owners posts a receipt on every turn, for as many turns as it has owners: what the app owes the
/// screen leaves beside that receipt instead of waiting for the last one.
fn push_tool_run_ui_progress<PA: PluginApp>(app: &mut PA, output: &mut PluginExchangeOutput) -> Option<TypedOperationLeftover> {
    if output.tool_run_receipt.is_none() {
        return None;
    }
    push_typed_operation_ui_progress(app, output)
}

'''
text = swap(text, "fn advance_typed_operation_output_inner<PA: PluginApp>(", helpers + "fn advance_typed_operation_output_inner<PA: PluginApp>(", rel)
stage(rel, text)

part = f"{P}/🧪️tests/🔬️tool-run-part-1"
law = f"{part}/👻️finalized-preview-and-dismiss/🦀️.rs"
neighbour = source(f"{part}/🧸️toy-job-ticks-abort-and-finalize/🦀️.rs")
identity = next(l for l in neighbour.split("\n") if l.strip().startswith("let identity:semio_os_kernel"))
setup = f'''    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{{
    let (mounted_policy,maximum_identity_bytes)=toy_fixture_caller_policy();
    let mut observer=|_|true;
{identity}
    let mut caller=ToyFixtureCaller{{context:cx,policy:mounted_policy,identity,receipts:Vec::new()}};
    let fixture = fixture();
    let mut app = toy_app(number(&fixture["finalize"]["units"]), &mut caller).await;
    start(&mut app, text(&fixture["toolId"]), &mut caller).await;
    pump_until(&mut app, "run completes", |app| app.tool_runs.state() == Some(ToolRunState::Complete) && !app.tool_runs.has_pending_work(), &mut caller).await;
'''
teardown = '''    close(&mut app, &mut caller);
    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}
'''
body = '''// 👻️ A finalized run's preview gives way to its published result, and dismissing it answers at once.

/// 📨️ The lane `trace_delta` answers for `cursor`, decoded.
fn trace_of(app: &ToyApp, cursor: Option<ToolRunTraceCursor>) -> Option<ToolRunTraceDelta> {
    app.tool_run_trace_delta(cursor).map(|lane| ToolRunTraceDelta::decode(&base64_codec::base64_url_decode(&lane).expect("base64url")).expect("one ToolRunTraceDelta"))
}

/// ⚖️ LAW: once a mutating run's publication is in the document, every window drops its trace in one clear, never before the
/// content is there; the run's records and steps stay readable until Dismiss.
#[semio_framework_async_macros::async_test]
async fn a_published_run_clears_its_preview_from_every_window_and_keeps_its_steps() {
''' + setup + '''    let (_, first) = render_world(&mut app, None, &mut caller).await;
    let mut cursor = cursor_after(&first.expect("the previewing window receives the trace"));
    while let Some(next) = render_world(&mut app, Some(cursor), &mut caller).await.1 {
        cursor = cursor_after(&next);
    }
    assert!(cursor.page > 0, "the window holds the preview");
    let edits = app.stores.store.envelope().vcs.edits.len();
    let records = app.tool_runs.trace().expect("trace").len();
    assert!(records > 0);
    run_action(&mut app, "toolRunFinalize", &mut caller).await;
    for turn in 0.. {
        assert!(turn < 100_000, "the finalize settles");
        let released = trace_of(&app, Some(cursor)).is_some_and(|delta| delta.clear && delta.pages.is_empty() && delta.next == 0);
        let published = app.stores.store.envelope().vcs.edits.len() > edits;
        assert!(!released || published, "the preview left before its content arrived: an empty scene would flash");
        if app.tool_runs.state() == Some(ToolRunState::Finalized) {
            assert!(released && published, "a finalized run draws no preview");
            break;
        }
        advance_toy(&mut app, &mut caller).await.expect("finalize turn");
    }
    let (_, cleared) = render_world(&mut app, Some(cursor), &mut caller).await;
    let cleared = cleared.expect("the window is told to clear");
    assert!(cleared.clear && cleared.pages.is_empty() && cleared.next == 0);
    assert!(render_world(&mut app, Some(cursor_after(&cleared)), &mut caller).await.1.is_none(), "a cleared window costs nothing more");
    assert_eq!(app.tool_runs.trace().expect("trace").len(), records, "the panel still reads the run's records");
    assert!(app.tool_runs.steps().is_some(), "the panel still reads the run's steps");
''' + teardown + '''
/// ⚖️ LAW: a run that ends without publishing keeps its preview until it is dismissed, as before.
#[semio_framework_async_macros::async_test]
async fn an_aborted_run_keeps_its_preview_until_it_is_dismissed() {
''' + setup + '''    run_action(&mut app, "toolRunAbort", &mut caller).await;
    pump_until(&mut app, "abort settles", |app| app.tool_runs.state() == Some(ToolRunState::Aborted), &mut caller).await;
    assert!(trace_of(&app, None).is_some_and(|delta| delta.clear && !delta.pages.is_empty()), "an aborted run's preview stays drawn");
''' + teardown + '''
/// ⚖️ LAW: what a tool run owes the screen leaves the reactor while the run still retires its owners, one receipt a turn: the
/// scope is not held back until the last one.
#[semio_framework_async_macros::async_test]
async fn the_screen_is_answered_while_a_tool_run_still_retires() {
''' + setup + '''    run_action(&mut app, "toolRunFinalize", &mut caller).await;
    pump_until(&mut app, "finalize completes", |app| app.tool_runs.state() == Some(ToolRunState::Finalized), &mut caller).await;
    assert!(app.tool_runs.has_pending_work(), "the finalized run still has owners to retire, and the scope of its release is owed");
    let mut pages = semio_plugin_reactor_lifecycle::result_publication::NativeResultPages::new();
    let instance = toy_meta().instance_id;
    let (mut answered, mut retired, mut waiting) = (None, None, 0_usize);
    let started = std::time::Instant::now();
    for turn in 0..1_000_000_usize {
        let output = semio_plugin_runtime_ops::ops_typed_operations::advance_typed_operation_output(&mut app, instance, &mut pages, &mut caller.identity, caller.context).expect("reactor turn");
        if answered.is_none() && !output.frames.is_empty() { answered = Some(turn); }
        if output.tool_run_receipt.is_some() { waiting += 1; }
        if !app.tool_runs.has_pending_work() { retired = Some(turn); break; }
    }
    eprintln!("finalized run: screen answered after {answered:?} turns, retired after {retired:?} turns ({waiting} with a receipt), {:?}", started.elapsed());
    assert!(answered.is_some_and(|turn| turn <= 4), "the screen waited {answered:?} turns behind a retirement of {retired:?}");
    let dismissed = std::time::Instant::now();
    assert_eq!(run_action(&mut app, "toolRunDismiss", &mut caller).await.get("toolRun").and_then(DslValue::as_str), Some("clearTrace"));
    let mut turns = 0_usize;
    while app.tool_runs.has_pending_work() {
        assert!(turns < 1_000_000, "the dismissed run retires");
        advance_toy(&mut app, &mut caller).await.expect("retirement turn");
        turns += 1;
    }
    assert!(app.tool_runs.slot().is_none());
    eprintln!("dismissed run retired after {turns} turns in {:?}", dismissed.elapsed());
''' + teardown
stage(law, body)

rel = f"{P}/🧷️companions/🧲️tests-06-2/📦️packages/🦀️rust/Cargo.toml"
stage(rel, source(rel))
rel = f"{P}/🧷️companions/🥭️tests-13/📦️packages/🦀️rust/Cargo.toml"
text = source(rel)
lines = ['semio-plugin-reactor-lifecycle = { path = "../../../../⚛️reactor/📨️pending/📦️packages/🦀️rust", features = ["artifact-app-testing", "original-actor-context-testing"] }',
         'semio-plugin-runtime-ops = { path = "../../../../⚛️reactor/🏃️runtime/🧰️ops/📦️packages/🦀️rust", features = ["artifact-app-testing", "original-actor-context-testing"] }']
for line in lines:
    if line.split(" = ")[0] not in text:
        text = swap(text, "[dev-dependencies]\n", "[dev-dependencies]\n" + line + "\n", rel)
stage(rel, text)

reload = f"{part}/💾️finalized-run-reload/🦀️.rs"
stage(reload, (home / ".rb/work/reopen-history/new" / reload).read_text())
six = f"{P}/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6"
stage(f"{six}/👻️trace-visibility/🦀️.rs", '''/// ⚖️ LAW: a run's trace is drawn as the shared tool-run cases say.
#[test]
fn a_tool_run_trace_is_drawn_as_the_shared_cases_say() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/⏯️tool-run/🧪️tests/🧫️fixtures/👻️trace-visibility.json")).expect("trace visibility cases");
    for row in law["cases"].as_array().expect("cases") {
        let state = semio_framework_tool_run::ToolRunState::parse(row["state"].as_str().expect("state")).expect("a lifecycle state");
        let shown = semio_framework_tool_run::tool_run_shows_trace(state, row["mutating"].as_bool().expect("mutating"), row["published"].as_bool().expect("published"));
        assert_eq!(shown, row["shown"].as_bool().expect("shown"), "{row}");
    }
}
''')
stage(f"{six}/🦀️.rs", source(f"{six}/🦀️.rs").rstrip("\n") + '\ninclude!("👻️trace-visibility/🦀️.rs");\n')
rel = f"{P}/🧷️companions/🔧️tests-11-2/📦️packages/🦀️rust/Cargo.toml"
text = source(rel)
if "semio-framework-tool-run = " not in text:
    text = swap(text, "[dev-dependencies]\n", "[dev-dependencies]\nsemio-framework-tool-run = { workspace = true }\n", rel)
stage(rel, text)

index = f"{part}/🦀️.rs"
stage(index, source(index).rstrip("\n") + '\ninclude!("👻️finalized-preview-and-dismiss/🦀️.rs");\ninclude!("💾️finalized-run-reload/🦀️.rs");\n')
print("staged")

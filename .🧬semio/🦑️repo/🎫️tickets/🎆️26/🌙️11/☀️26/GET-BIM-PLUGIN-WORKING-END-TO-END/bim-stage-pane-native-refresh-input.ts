import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import Parser from "web-tree-sitter";

const ticket = import.meta.dirname, generated = join(ticket, "🗑️generated");
const sourcePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const nativePin = "c39cd7f151d3d564eb9c6c108d20753f63e998d151f6f4c795ff03a3bdfe8b13";
const pollPin = "4903e55ffa015a4b79991bf3b625090086faa2e1ba9a49d2caab8cfcb5b22431";
const output = join(generated, "bim-pane-native-refresh-input-reviewed-stage");
const previous = join(generated, "bim-pane-native-actor-candidate");
const sha = (data: string | Buffer) => Bun.SHA256.hash(data, "hex");
async function pinned(path: string, pin: string) {
  const bytes = await readFile(path);
  assert.equal(sha(bytes), pin, path);
  return JSON.parse(bytes.toString());
}
const { root } = await pinned(join(generated, "bim-candidate-source-1625.json"), sourcePin);
type Row = { path: string; before: string | null; after: string; source: "object"; stage: "host" };
const prior = new Map<string, Row>((await pinned(join(previous, "review.json"), nativePin)).changes.map((row: Row) => [row.path, row]));
await pinned(join(generated, "bim-pane-refresh-poll-stage", "review.json"), pollPin);
const os = "🧰️framework/🛍️products/💻️os/🔨️modules/";
const plugin = os + "🔌️plugin/";
const kernel = "🧰️framework/🔨️modules/🎠️kernel/";
const changes: Row[] = [];
const objects = new Map<string, string>();
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));

function replace(source: string, before: string, after: string) {
  assert.equal(source.split(before).length, 2, before);
  return source.replace(before, after);
}
function syntax(text: string): string[] {
  const tree = parser.parse(text)!;
  const errors: string[] = [];
  function visit(node: typeof tree.rootNode) {
    if (node.type === "ERROR" || node.isMissing()) errors.push(node.text);
    else if (node.hasError()) for (const child of node.children) visit(child);
  }
  visit(tree.rootNode);
  tree.delete();
  return errors;
}
function add(path: string, before: string | null, content: string) {
  const after = sha(content);
  changes.push({ path, before, after, source: "object", stage: "host" });
  objects.set(after, content);
}
async function edit(path: string, transform: (source: string) => string) {
  const row = prior.get(path);
  const bytes = await readFile(row ? join(previous, row.after) : join(root, path));
  const before = sha(bytes), original = bytes.toString();
  if (row) assert.equal(before, row.after, path);
  const next = transform(original);
  assert.notEqual(next, original, path);
  if (path.endsWith(".rs")) assert.deepEqual(syntax(next), syntax(original), path);
  add(path, before, next);
}

await edit(plugin + "🧬️schema/📜️events.wit", s => {
  s = replace(s, "  use ui.{surface-ref};", "  use ui.{surface-ref};\n  use pane-render-proof.{pane-refresh-request};");
  s = replace(s, "  record surface-hidden-event {", `  /// 🪟 A dedicated refresh with the verified window context of its issued pane request.
  record pane-refresh-event {
    request: pane-refresh-request,
    window: surface-visible-event,
  }
  record surface-hidden-event {`);
  return replace(s, "    window-selection-control(window-selection-control-event),",
    "    window-selection-control(window-selection-control-event),\n    pane-refresh(pane-refresh-event),");
});
const window = await readFile(join(ticket, "bim-pane-refresh-native-window.rs"), "utf8");
assert.deepEqual(syntax(window), []);
add(kernel + "📤️return/pane-refresh-window.rs", null, window);
const inputSchema = await readFile(join(ticket, "bim-pane-refresh-native-input.schema.json"), "utf8");
assert.equal(JSON.parse(inputSchema).tag, "pane-refresh");
add(kernel + "📤️return/pane-refresh-input.schema.json", null, inputSchema);
await edit(kernel + "🦀️.rs", s => {
  s = replace(s, "    StagedFormRequested {\n        instance: u32,", "    PaneRefresh { request: PaneRefreshRequest, window: PaneRefreshWindow },\n    StagedFormRequested {\n        instance: u32,");
  return replace(s, "impl TurnResult {", `#[path = "📤️return/pane-refresh-window.rs"]
mod pane_refresh_window;
pub use pane_refresh_window::{PaneRefreshWindow, PANE_BODY_KEY_MAXIMUM_BYTES, PANE_TARGET_MAXIMUM_BYTES, PANE_VIEW_MAXIMUM_BYTES, valid_pane_refresh};

impl TurnResult {`);
});

const lift = await readFile(join(ticket, "bim-pane-refresh-native-lift.rs"), "utf8");
await edit(plugin + "⚛️reactor/🧬️wit-bridge/🎟️event-lift/🦀️.rs", s => {
  s = replace(s, "events as ev, instance_lifetime as life, types, ui", "events as ev, instance_lifetime as life, pane_render_proof as pane_proof, types, ui");
  s = replace(s, "pub fn event_from_value(", lift + "\npub fn event_from_value(");
  s = replace(s, "    let val = payload(val)?;\n    Ok(match tag.as_str() {\n        \"mounted-download-control\"",
    "    if tag == \"pane-refresh\" { closed_natural_fields(value, &[\"tag\", \"val\"])?; }\n    let val = payload(val)?;\n    Ok(match tag.as_str() {\n        \"pane-refresh\" => ev::Event::PaneRefresh(pane_refresh(val)?),\n        \"mounted-download-control\"");
  return s;
});

await edit(plugin + "⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs", s => {
  s = replace(s, "            wit::Event::SurfaceVisible(visible) => visible.body_key.len() + visible.view_state.len(),",
    `            wit::Event::SurfaceVisible(visible) => visible.body_key.len() + visible.view_state.len(),
            wit::Event::PaneRefresh(event) => event.window.view_state.len()
                .saturating_add(event.window.body_key.len()).saturating_add(event.window.surface.surface.len())
                .saturating_add(event.request.window_id.len()).saturating_add(event.request.window_kind_id.len()),`);
  return replace(s,
    '        W::SurfaceVisible(payload) => Event::SurfaceVisible { surface: format!("{}:{}", payload.surface.instance, payload.surface.surface), body_key: payload.body_key, view_state: payload.view_state },',
    `        W::SurfaceVisible(payload) => Event::SurfaceVisible { surface: format!("{}:{}", payload.surface.instance, payload.surface.surface), body_key: payload.body_key, view_state: payload.view_state },
        W::PaneRefresh(payload) => {
            use semio_framework::kernel::{PaneRefreshRequest, PaneRefreshWindow, PaneRenderSurface};
            let request = payload.request;
            let window = payload.window;
            Event::PaneRefresh {
                request: PaneRefreshRequest { lifetime: wit_lifetime_to_kernel(request.lifetime), transition_sequence: request.transition_sequence,
                    pane_epoch: request.pane_epoch, refresh_id: request.refresh_id, window_id: request.window_id, window_kind_id: request.window_kind_id },
                window: PaneRefreshWindow { surface: PaneRenderSurface { instance: window.surface.instance, surface: window.surface.surface },
                    body_key: window.body_key, view_state: window.view_state },
            }
        },`);
});

await edit(plugin + "⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs", s =>
  replace(s, 'Event::SurfaceVisible(_)=>"surface-visible",', 'Event::SurfaceVisible(_)=>"surface-visible",Event::PaneRefresh(_)=>"pane-refresh",'));
await edit(plugin + "⚛️reactor/🔄️turn/📨️event-dispatch/🦀️.rs", s =>
  replace(s, "            Event::SurfaceHidden { surface } => {", `            Event::PaneRefresh { request, window } => {
                let key = native_close_key(runtime, request.lifetime.instance_id)?;
                if key.lifetime() != request.lifetime || !semio_framework::kernel::valid_pane_refresh(&request, &window) {
                    return Err(reactor_close_fault("pane refresh does not match the live actor and surface").into());
                }
                return Err(reactor_close_fault("pane refresh has no authenticated scheduler owner").into());
            }
            Event::SurfaceHidden { surface } => {`));

await edit(plugin + "🖥️host/🔗️wit-bindings/🔀️conversion/🦀️.rs", s =>
  replace(s, '        Event::StagedFormRequested { .. } => unreachable!', `        Event::PaneRefresh { request, window } => {
            use super::wit_pane_render;
            wit_events::Event::PaneRefresh(wit_events::PaneRefreshEvent {
                request: wit_pane_render::PaneRefreshRequest {
                    lifetime: kernel_lifetime_to_wit(request.lifetime), transition_sequence: request.transition_sequence,
                    pane_epoch: request.pane_epoch, refresh_id: request.refresh_id, window_id: request.window_id.clone(), window_kind_id: request.window_kind_id.clone(),
                },
                window: wit_events::SurfaceVisibleEvent {
                    surface: wit_ui::SurfaceRef { instance: window.surface.instance, surface: window.surface.surface.clone() },
                    body_key: window.body_key.clone(), view_state: window.view_state.clone(),
                },
            })
        }
        Event::StagedFormRequested { .. } => unreachable!`));

await edit(plugin + "🖥️host/🧬️component-codec/🎟️retained-turn/🦀️.rs", s =>
  replace(s, '  W::SurfaceVisible(visible)=>serde_json::json!({"tag":"surface-visible","val":{"surface":wire_surface(&visible.surface),"bodyKey":visible.body_key,"viewState":visible.view_state}}),',
    `  W::SurfaceVisible(visible)=>serde_json::json!({"tag":"surface-visible","val":{"surface":wire_surface(&visible.surface),"bodyKey":visible.body_key,"viewState":visible.view_state}}),
  W::PaneRefresh(event)=>serde_json::json!({"tag":"pane-refresh","val":{
    "request":{"lifetime":wire_lifetime(&event.request.lifetime),"transitionSequence":event.request.transition_sequence,
      "paneEpoch":event.request.pane_epoch,"refreshId":event.request.refresh_id,
      "windowId":event.request.window_id,"windowKindId":event.request.window_kind_id},
    "window":{"surface":wire_surface(&event.window.surface),"bodyKey":event.window.body_key,"viewState":event.window.view_state}
  }}),`));

await edit(plugin + "🖥️host/🔁️poll/📥️events/🦀️.rs", s => {
  s = replace(s, "Event,MessageEndpoint,CommandPageCursor", "Event,PaneRefreshRequest,PaneRefreshWindow,PaneRenderSurface,MessageEndpoint,CommandPageCursor");
  s = replace(s, "Body(&'a Event),Purpose(", "Body(&'a Event),PaneRequest(&'a PaneRefreshRequest),PaneWindow(&'a PaneRefreshWindow),PaneSurface(&'a PaneRenderSurface),Purpose(");
  s = replace(s, 'Event::SurfaceVisible{..}=>"surfaceVisible",', 'Event::SurfaceVisible{..}=>"surfaceVisible",Event::PaneRefresh{..}=>"paneRefresh",');
  s = replace(s, '    Event::SurfaceVisible{surface,body_key,view_state}=>fields!(index;"surface"=>Self::Text(surface),"bodyKey"=>Self::Text(body_key),"viewState"=>Self::Bytes(view_state)),',
    `    Event::SurfaceVisible{surface,body_key,view_state}=>fields!(index;"surface"=>Self::Text(surface),"bodyKey"=>Self::Text(body_key),"viewState"=>Self::Bytes(view_state)),
    Event::PaneRefresh{request,window}=>fields!(index;"request"=>Self::PaneRequest(request),"window"=>Self::PaneWindow(window)),`);
  s = replace(s, '   Self::Poll(v)=>fields!(index;', `   Self::PaneRequest(v)=>fields!(index;"lifetime"=>Self::Lifetime(v.lifetime),"transitionSequence"=>uint(v.transition_sequence),"paneEpoch"=>uint(v.pane_epoch),"refreshId"=>uint(v.refresh_id),"windowId"=>Self::Text(&v.window_id),"windowKindId"=>Self::Text(&v.window_kind_id)),
   Self::PaneWindow(v)=>fields!(index;"surface"=>Self::PaneSurface(&v.surface),"bodyKey"=>Self::Text(&v.body_key),"viewState"=>Self::Bytes(&v.view_state)),
   Self::PaneSurface(v)=>fields!(index;"instance"=>uint(v.instance),"surface"=>Self::Text(&v.surface)),
   Self::Poll(v)=>fields!(index;`);
  return replace(s, "if match node{Node::Open", "if match node{Node::Event(Event::PaneRefresh{request,window})=>!semio_framework_kernel::valid_pane_refresh(request,window),Node::Open");
});

await mkdir(output);
for (const [hash, content] of objects) await writeFile(join(output, hash), content, { flag: "wx" });
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", sourcePin, nativePin, pollPin, changes }, null, 2) + "\n";
await writeFile(join(output, "review.json"), review, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(review), paths: changes.length, nativePin, pollPin }));

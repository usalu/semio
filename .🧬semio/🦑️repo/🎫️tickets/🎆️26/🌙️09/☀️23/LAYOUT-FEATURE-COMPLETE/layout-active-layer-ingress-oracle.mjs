/** 📥️ Verifies exact-window capture, route scope and language-neutral ingress destinations. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { createRequire } from "node:module";
const { find, filter } = createRequire(import.meta.url)("lodash");
const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const framework = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const read = (root, path) => readFile(join(root, path), "utf8");
const [law, drop, files, bridge, selector, clipboard, app, reserve, source, capture] = await Promise.all([
  read(editor, "🧪️tests/🔬️unit/authoring-ingress.json").then(JSON.parse),
  read(editor, "🎮️commands/📥️canvas-drop/🦀️.rs"),
  read(editor, "🎮️commands/📂️import-file/🦀️.rs"),
  read(editor, "🔀️args-bridge/🦀️.rs"),
  read(editor, "🖼️canvas/🦀️.rs"),
  read(editor, "📋️clipboard/🦀️.rs"),
  read(editor, "🕹️layout-play-app/🦀️.rs"),
  read(framework, "🧵️instance/🏷️reserved/🦀️.rs"),
  read(framework, "📜️declaration/📋️clipboard/🦀️.rs"),
  read(framework, "🧵️instance/🖼️render/📥️staging/🏷️reserved-jobs/🦀️.rs"),
]);
const original = { page: "page-1", layer: "top", revision: 1 };
const liveFocus = { page: "page-1", layer: "current", revision: 2 };
const state = [
  { id: "lower", visible: true, locked: false },
  { id: "top", visible: true, locked: false },
  { id: "current", visible: true, locked: false },
];
const layers = () => filter(state, { visible: true, locked: false });
const select = ({ layer }) => find(layers(), {id:layer})?.id ?? layers()[0]?.id;
assert.notEqual(select(original), select(liveFocus));
for (const row of law.routes) {
  if (row.hide) state[1].visible = false;
  assert.equal(select(structuredClone(original)), row.target === "preferred" ? "top" : "lower", row.action);
}
assert.equal(law.chooser, "setActiveLayer");
assert.equal(law.linked.kind, "png");
assert.equal(law.file.payload.startsWith("data:image/png;base64,"), true);

for (const [file, fragment] of [
  [reserve, 'matches!(action, "copy" | "cut" | "paste") && view.window_id.is_some()'],
  [capture, 'capture.take_into(&mut owner.window_authority,cx)'],
  [capture, 'window_config:owner.window_authority.take()'],
  [source, 'window:request.window_config.as_ref().map(|authority| &authority.snapshot)'],
  [source, 'if cx.is_cancelled(){return JobOutcomeBorrow::admit_cancelled(cx)'],
  [source, 'E::paste_emit_into(document,config,&view,&fragment,&placement)'],
  [selector, 'snapshot.window_kind_id() == LAYOUT_PLAY_WINDOW_BLUEPRINT'],
  [app, 'crate::canvas::window_authoring_layer(cfg.window), Some(entered)'],
  [app, 'crate::canvas::window_authoring_layer(cfg.window), None'],
  [clipboard, 'resolve_placement_layer(page, preference)'],
  [files, 'canvas_drop::place_file(&command.name, &command.payload, command.picture_original()?'],
  [app, 'canvas_drop::place_file("drawing.svg"'],
  [drop, 'resolve_placement_layer(page, config.authoring_layer())'],
  [drop, 'document_id == source_document_id.as_str()'],
  [drop, 'payload.artifact_ref.is_empty() && payload.proxy_data_url.is_empty()'],
  [drop, 'return Err(crate::faults::MEDIA_UNSUPPORTED.fault())'],
  [bridge, 'artifact_ref.is_none() && proxy_data_url.is_none()'],
]) assert.ok(file.includes(fragment), fragment);
console.log(law.routes.length + " independent ingress cases preserve the captured preference, fallback and custody");

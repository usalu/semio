const fs = require("node:fs");
const crypto = require("node:crypto");
const base = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const page = base + "🧵️retained-command-factories/🖼️page-drawing/🦀️.rs";
const dispatcher = base + "🧵️retained-command-factories/🖍️drawing-gesture-dispatch/🦀️.rs";
const factory = base + "🧵️retained-command-factories/🦀️.rs";
const root = base + "🧵️retained-page-drawing/🦀️.rs";
const manifest = base + "🧵️retained-page-drawing/📦️packages/🦀️rust/Cargo.toml";
const editorManifest = base + "📦️packages/🦀️rust/Cargo.toml";
const workspace = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.toml";
const files = [page, dispatcher, factory, editorManifest, workspace];
const originals = new Map(files.map(p => [p, fs.readFileSync(p, "utf8")]));
const output = new Map(originals);
function one(p, before, after) {
  const text = output.get(p), at = text.indexOf(before);
  if (at < 0 || text.indexOf(before, at + before.length) >= 0) throw Error("Guard failed: " + p + ": " + before.slice(0, 100));
  output.set(p, text.slice(0, at) + after + text.slice(at + before.length));
}
function all(p, before, after, count) {
  const parts = output.get(p).split(before);
  if (parts.length - 1 !== count) throw Error("Guard count failed: " + p + ": " + before + " found " + (parts.length - 1));
  output.set(p, parts.join(after));
}
one(page, "use super::*;", [
"use std::mem::size_of;",
"use semio_s_artifact_layout_layout_editor_commands::{canvas_pointer_down, canvas_pointer_move, canvas_pointer_up};",
"use semio_s_artifact_layout_layout_editor_commands::config::LayoutConfigMutation;",
"use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint;",
"use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::{LAYOUT_PLAY_BODY_BLUEPRINT, config::LayoutWindowConfig};",
"use semio_framework_job::StepContext;",
"use semio_plugin::{AppOperationContext, Emit, WindowConfigSnapshot};",
"use semio_plugin::app::ChildContentView;",
"use semio_plugin::retained_command::ArtifactCommandSnapshotRead;",
"use semio_s_artifact_layout_layout_model::{LayoutBounds, snapshot::LayoutSnapshot};",
"use semio_s_artifact_layout_layout_mutations::LayoutMutation;",
"/// 🧾️ Borrows the original command roots for one retained turn.",
"pub struct PageDrawingInput<'a, 'read> {",
" pub snapshot: &'a LayoutSnapshot,",
" pub snapshot_read: &'a ArtifactCommandSnapshotRead<'read, LayoutSnapshot>,",
" pub operation: &'a AppOperationContext,",
" pub context: Option<PageDrawingContext<'a>>,",
"}",
"/// 🪟️ Borrows the invoking window and genuine child content.",
"#[derive(Clone, Copy)]",
"pub struct PageDrawingContext<'a> {",
" pub children: &'a ChildContentView,",
" pub window_config: Option<&'a WindowConfigSnapshot>,",
" pub window_id: Option<&'a str>,",
"}",
"/// 📨️ Typed borrowed messages include the unrelated route for the selection guard.",
"pub enum PageDrawingCommand<'a> {",
" Down(&'a mut canvas_pointer_down::CanvasPointerDown),",
" Move(&'a mut canvas_pointer_move::CanvasPointerMove),",
" Up(&'a mut canvas_pointer_up::CanvasPointerUp),",
" Patch(&'a mut semio_s_artifact_layout_layout_editor_commands::patch_page::PatchPage),",
" Other,",
"}"
].join("\n"));
all(page, "pub(super)", "pub", 7);
one(page, "fn take(command: &mut LayoutCommand) -> Option<Self>", "fn take(command: &mut PageDrawingCommand<'_>) -> Option<Self>");
for (const [a,b] of [["LayoutCommand::CanvasPointerDown(value)", "PageDrawingCommand::Down(value)"],["LayoutCommand::CanvasPointerMove(value)", "PageDrawingCommand::Move(value)"],["LayoutCommand::CanvasPointerUp(value)", "PageDrawingCommand::Up(value)"]]) one(page,a,b);
all(page, "std::mem::replace(value, canvas_pointer_", "std::mem::replace(*value, canvas_pointer_", 3);
one(page, "context: &semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<LayoutPlayApp>>", "context: PageDrawingContext<'_>");
all(page, "context.view_state.as_ref().and_then(|view|view.window_id.as_deref())", "context.window_id", 2);
one(page, "pub fn receive(&mut self,command:&mut LayoutCommand,shape_active:bool", "pub fn receive(&mut self,command:&mut PageDrawingCommand<'_>,shape_active:bool");
one(page, "matches!(command, LayoutCommand::CanvasPointerDown(_) | LayoutCommand::CanvasPointerMove(_) | LayoutCommand::CanvasPointerUp(_))", "matches!(command, PageDrawingCommand::Down(_) | PageDrawingCommand::Move(_) | PageDrawingCommand::Up(_))");
one(page, "let LayoutCommand::PatchPage(payload)=command else", "let PageDrawingCommand::Patch(payload)=command else");
one(page, "StagedSourceAdmission::owned(std::mem::take(payload))", "StagedSourceAdmission::owned(std::mem::take(*payload))");
all(page, "&semio_plugin::retained_command::ArtifactCommandInputs<'_,EditorApp<LayoutPlayApp>>", "&PageDrawingInput<'_, '_>", 2);
all(page, "context.window_config.as_ref()", "context.window_config", 5);
all(page, "&context.children", "context.children", 5);
one(page, "pub fn begin_close(&mut self){self.closing=true}", "pub fn terminal_is_empty(&self)->bool{self.owners.terminal_is_empty()}\n pub fn begin_close(&mut self){self.closing=true}");
one(dispatcher, "pub(super) enum PageDrawingGestureAdvance", "pub(crate) enum PageDrawingGestureAdvance");
one(dispatcher, "pub(super) fn dispatch_page_drawing_gesture", "pub(crate) fn dispatch_page_drawing_gesture");
one(factory, '#[path="🖼️page-drawing/🦀️.rs"]mod page_drawing;\n#[path = "🖍️drawing-gesture-dispatch/🦀️.rs"]\nmod drawing_gesture_dispatch;', "use semio_s_artifact_layout_layout_page_drawing::page_drawing;");
one(factory, "self.page_drawing.receive(command, self.shape_utility.is_some(), cx)", [
"{",
"        use page_drawing::PageDrawingCommand;",
"        let mut message = match command {",
"            LayoutCommand::CanvasPointerDown(value) => PageDrawingCommand::Down(value),",
"            LayoutCommand::CanvasPointerMove(value) => PageDrawingCommand::Move(value),",
"            LayoutCommand::CanvasPointerUp(value) => PageDrawingCommand::Up(value),",
"            LayoutCommand::PatchPage(value) => PageDrawingCommand::Patch(value),",
"            _ => PageDrawingCommand::Other,",
"        };",
"        self.page_drawing.receive(&mut message, self.shape_utility.is_some(), cx)",
"    }"
].join("\n"));
one(factory, "self.page_drawing.owners.terminal_is_empty()", "self.page_drawing.terminal_is_empty()");
one(factory, "if let Some(emit) = self.page_drawing.step(input, cx, shape)? {", [
"let context = input.context.map(|context| page_drawing::PageDrawingContext {",
"                children: &context.children,",
"                window_config: context.window_config.as_ref(),",
"                window_id: context.view_state.as_ref().and_then(|view| view.window_id.as_deref()),",
"            });",
"            let drawing_input = page_drawing::PageDrawingInput {",
"                snapshot: input.snapshot,",
"                snapshot_read: &input.snapshot_read,",
"                operation: input.operation,",
"                context,",
"            };",
"            if let Some(emit) = self.page_drawing.step(&drawing_input, cx, shape)? {"
].join("\n"));
const member = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-page-drawing/📦️packages/🦀️rust";
one(workspace, "members = [", "members = [\n    \"" + member + "\",");
one(workspace, "[workspace.dependencies.semio-s-artifact-layout-layout-editor-commands]", "[workspace.dependencies.semio-s-artifact-layout-layout-page-drawing]\npath = \"" + member + "\"\n\n[workspace.dependencies.semio-s-artifact-layout-layout-editor-commands]");
one(editorManifest, "semio-s-artifact-layout-layout-editor-commands = { workspace = true }", "semio-s-artifact-layout-layout-editor-commands = { workspace = true }\nsemio-s-artifact-layout-layout-page-drawing = { workspace = true }");
output.set(root, ["//! 🖼️ Retained original Page Drawing command and gesture ownership.",
'#[path = "../🧵️retained-command-factories/🖼️page-drawing/🦀️.rs"]', "pub mod page_drawing;",
'#[path = "../🧵️retained-command-factories/🖍️drawing-gesture-dispatch/🦀️.rs"]', "mod drawing_gesture_dispatch;", ""].join("\n"));
const deps = ["semio-framework", "semio-framework-job", "semio-framework-value", "semio-framework-io-ports", "semio-plugin", "semio-s-artifact-layout-layout-editor-commands", "semio-s-artifact-layout-layout-engine", "semio-s-artifact-layout-layout-model", "semio-s-artifact-layout-layout-mutations", "semio-s-artifact-draw-drawing-editor", "semio-s-artifact-draw-drawing-model", "semio-s-artifact-draw-drawing-mutations"];
output.set(manifest, ["[package]", 'workspace = "../../../../../../../.."', 'name = "semio-s-artifact-layout-layout-page-drawing"', "version.workspace = true", "edition.workspace = true", "rust-version.workspace = true", 'description = "Retained Layout Page Drawing commands"', "", "[lints]", "workspace = true", "", "[lib]", 'path = "../../🦀️.rs"', "", "[dependencies]", ...deps.map(d => d + " = { workspace = true }"), "", "[dev-dependencies]", "semio-framework-canvas = { workspace = true }", "semio-os-kernel = { workspace = true, features = [\"mutation-testing\", \"protocol-laws\"] }", "semio-plugin = { workspace = true, features = [\"artifact-app-testing\"] }", "serde_json = { workspace = true }", ""].join("\n"));
if (fs.existsSync(root) || fs.existsSync(manifest)) throw Error("Candidate destination already exists");
for (const p of [root, manifest]) console.log("new candidate " + p + " bytes=" + Buffer.byteLength(output.get(p)));
for (const p of files) {
  const text = output.get(p);
  if (p === page && (/EditorApp<LayoutPlayApp>|LayoutCommand::/.test(text))) throw Error("Application type remains in retained owner");
  const digest = crypto.createHash("sha256").update(originals.get(p)).digest("hex").slice(0, 12);
  console.log("candidate " + p + " original=" + digest + " bytes=" + Buffer.byteLength(text));
}
const fingerprint = crypto.createHash("sha256");
for (const p of files) fingerprint.update(p).update("\0").update(originals.get(p)).update("\0");
const preimage = fingerprint.digest("hex");
console.log("preimage sha256=" + preimage);
if (process.argv[2] === "--apply") {
  if (process.argv[3] !== "--preimage=" + preimage) throw Error("Expected the exact preimage SHA-256 printed by --check");
  for (const p of files) if (fs.readFileSync(p, "utf8") !== originals.get(p)) throw Error("Concurrent change: " + p);
  for (const p of [root, manifest]) fs.mkdirSync(require("node:path").dirname(p), {recursive:true});
  for (const p of [...files, root, manifest]) fs.writeFileSync(p, output.get(p));
  console.log("Applied guarded candidate. Native compilation and behavioral tests are still required.");
} else if (process.argv[2] !== undefined && process.argv[2] !== "--check") throw Error("Expected --check or --apply");
else console.log("Checked guards only; no source files written.");

module.exports = {output, originals, page, dispatcher, factory, root, manifest};

import { readFile } from "node:fs/promises";
import { readFileSync, writeFileSync } from "node:fs";
import assert from "node:assert/strict";
const root = new URL("../../../../../../../", import.meta.url);
const base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/";
const files = {
  panel: "🖼️page/🗂️panels/🦀️.rs",
  work: "🫧️transient/🧵️work/🦀️.rs",
  editor: "🦀️.rs",
  kit: "🧰️kit/🧾️pdf17/🦀️.rs",
  reader: "🫧️transient/🔭️reader/🦀️.rs"
};
const mode = process.argv[2] ?? "--check";
if (!["--check", "--parse", "--apply"].includes(mode) || process.argv.length > 3) throw Error("Usage: compare-progress-patch-draft.mjs [--check|--parse|--apply]");
const paths = Object.fromEntries(Object.entries(files).map(([name, path]) => [name, new URL(base + path, root)]));
const originalText = Object.fromEntries(await Promise.all(Object.entries(paths).map(async ([name, file]) => [name, await readFile(file, "utf8")])));
const source = { ...originalText };
const checks = [
  ["panel", "pub fn render_compare(comparison: &str, windows: &TreeWindows<'_>, controller_id: &str, locale: Locale)"],
  ["panel", 'let mut sections = vec![section("pdf-compare-actions", label("Actions", "Aktionen"), actions)?];'],
  ["work", "pub fn render_page_body(body_key: &str, doc: &ArtifactView<'_, PdfSnapshot>"],
  ["work", "pub fn render_page_body_of(body_key: &str, snapshot: &PdfSnapshot"],
  ["work", "pub fn render_page_body_peers(body_key: &str, snapshot: &PdfSnapshot"],
  ["work", "page::COMPARE_BODY_KEY => page::render_compare("],
  ["editor", "fn operation_progress_scope() -> semio_plugin::kernel::UiDirtyScope"],
  ["editor", 'semio_s_artifact_stdio_pdf_view_lane::render_page_body_peers(body_key, doc.snapshot,'],
  ["kit", 'semio_s_artifact_stdio_pdf_view_lane::render_page_body_peers(body_key, doc.snapshot,'],
  ["kit", "fn render_with_peers("],
  ["reader", "crate::work::render_page_body_peers(body_key, snapshot, revision,"]
];
for (const [file, anchor] of checks) {
  const count = source[file].split(anchor).length - 1;
  assert.equal(count, 1, `${file}: expected exactly one anchor ${anchor}, got ${count}`);
}
assert.equal(source.kit.includes("fn operation_progress_scope("), false, "kit scope now exists; rebase required");
console.log(`Validated ${checks.length} distinct production anchors; no product files were written.`);
console.log("Patch needs native compilation and mounted tree-layout/a11y verification before application.");
const scope = `pub fn compare_progress_scope() -> semio_plugin::kernel::UiDirtyScope {
    semio_plugin::kernel::UiDirtyScope::Partial {
        window_bodies: vec![INSPECTOR_BODY_KEY.into(), COMPARE_BODY_KEY.into()], panel_bodies: Vec::new(),
        utilities: false, tools: false, engagements: false, measures: false, labels: false,
    }
}

`;
const original = `    fn operation_progress_scope() -> semio_plugin::kernel::UiDirtyScope {
        semio_plugin::kernel::UiDirtyScope::Partial {
            window_bodies: vec![crate::editor::page::INSPECTOR_BODY_KEY.into()], panel_bodies: Vec::new(),
            utilities: false, tools: false, engagements: false, measures: false, labels: false,
        }
    }

`;
const replacement = `    fn operation_progress_scope() -> semio_plugin::kernel::UiDirtyScope {
        crate::editor::page::compare_progress_scope()
    }

`;
function replaceOnce(file, before, after) {
  assert.equal(source[file].split(before).length, 2, `changed or ambiguous ${file} patch anchor`);
  source[file] = source[file].replace(before, after);
}
replaceOnce("panel", "fn panel_definition(id: &str", scope + "fn panel_definition(id: &str");
replaceOnce("editor", original, replacement);
replaceOnce("kit", "    fn render_with_peers(\n", replacement + "    fn render_with_peers(\n");
for (const file of ["panel", "editor", "kit"]) assert.ok(source[file].includes("compare_progress_scope()"));
console.log("Simulated shared progress-scope patch across panel, editor and kit in memory; no files written.");
const framework = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
paths.view = new URL(framework + "📜️declaration/👁️view/🔭️artifact-view/🦀️.rs", root);
paths.surface = new URL(framework + "🧵️instance/🪢️members/📥️staging/🖼️render-surface/🦀️.rs", root);
for (const name of ["view", "surface"]) source[name] = originalText[name] = await readFile(paths[name], "utf8");
replaceOnce("view", "    operations: &'a [ArtifactOperationProgress],\n", "    operations: &'a [ArtifactOperationProgress],\n    local_operation_owner: Option<(&'a str, u32)>,\n");
assert.equal(source.view.split("operations: &[], linked_window_config:").length - 1, 4, "view constructors changed");
source.view = source.view.replaceAll("operations: &[], linked_window_config:", "operations: &[], local_operation_owner: None, linked_window_config:");
replaceOnce("view", "    pub fn operations(&self) -> &[ArtifactOperationProgress] {", `    pub fn with_local_operation_owner(mut self, actor: &'a str, instance: Option<u32>) -> Self {
        self.local_operation_owner = instance.map(|id| (actor, id));
        self
    }

    pub fn has_local_operation(&self, tool: &str) -> bool {
        self.local_operation_owner.is_some_and(|(actor, instance)| self.operations.iter().any(|operation| operation.tool_id == tool && operation.actor == actor && operation.app_instance_id == instance))
    }

    pub fn operations(&self) -> &[ArtifactOperationProgress] {`);
replaceOnce("surface", "            .with_operations(&operation_progress)\n", "            .with_operations(&operation_progress)\n            .with_local_operation_owner(self.stores.store.local_actor_id().0.as_str(), self.tools.live_runtime_instance_id)\n");
replaceOnce("work", "controller, interaction, transient, view_model, locale, main)\n}", "controller, interaction, transient, view_model, locale, main, doc.has_local_operation(\"compare-document\"))\n}");
replaceOnce("work", "locale: Locale, main: MainRender) -> Option<UiAssemblyResult<ComponentTree>> {\n    render_page_body_peers", "locale: Locale, main: MainRender, compare_pending: bool) -> Option<UiAssemblyResult<ComponentTree>> {\n    render_page_body_peers");
replaceOnce("work", "view_model, locale, main, &|interaction| interaction_samples", "view_model, locale, main, compare_pending, &|interaction| interaction_samples");
replaceOnce("work", "locale: Locale, main: MainRender, samples: &dyn Fn", "locale: Locale, main: MainRender, compare_pending: bool, samples: &dyn Fn");
replaceOnce("work", "controller, locale),\n        page::ACCESSIBILITY_BODY_KEY", "controller, locale, compare_pending),\n        page::ACCESSIBILITY_BODY_KEY");
for (const file of ["editor", "kit"]) replaceOnce(file, "main::render_windowed, &|interaction|", "main::render_windowed, doc.has_local_operation(\"compare-document\"), &|interaction|");
replaceOnce("reader", "locale, page::render_view_hosted, &|_|", "locale, page::render_view_hosted, false, &|_|");
replaceOnce("panel", "pub fn render_compare(comparison: &str, windows: &TreeWindows<'_>, controller_id: &str, locale: Locale)", "pub fn render_compare(comparison: &str, windows: &TreeWindows<'_>, controller_id: &str, locale: Locale, pending: bool)");
replaceOnce("panel", '    tree("pdf-compare", sections)\n}', `    let tree = tree("pdf-compare", sections)?;
    let mut root = semio_ui_contract::column().try_id("pdf-compare-root").map_err(|_| error("pdf.compare.root-id"))?;
    if pending {
        let text = semio_ui_contract::text(semio_ui_contract::Label(UiText::clipped(label("Comparing…", "Vergleich läuft…"))))
            .live(semio_ui_contract::Liveness::Polite)
            .try_id("pdf-compare-status").map_err(|_| error("pdf.compare.status-id"))?
            .try_build().map_err(|_| error("pdf.compare.status"))?;
        root = root.try_child(text).map_err(|_| error("pdf.compare.status-child"))?;
    }
    root.try_child(tree).map_err(|_| error("pdf.compare.tree-child"))?.try_build().map_err(|_| error("pdf.compare.root"))
}`);
console.log("Simulated scoped owner, shared render threading and sibling live-status changes in memory; product files untouched.");
paths.canvas14 = new URL("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/4️⃣1.4/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️canvas/🦀️.rs", root);
source.canvas14 = originalText.canvas14 = await readFile(paths.canvas14, "utf8");
replaceOnce("canvas14", "view_model, locale, render_fixed_view)\n}", "view_model, locale, render_fixed_view, false)\n}");
replaceOnce("canvas14", "view_model, locale, render_fixed_view, &|interaction|", "view_model, locale, render_fixed_view, false, &|interaction|");
console.log("Simulated both PDF 1.4 lifted-render call sites with false Compare status.");
if (mode !== "--check") {
  const { spawnSync } = await import("node:child_process");
  for (const [name, text] of Object.entries(source)) {
    const result = spawnSync("rustc", ["-Z", "unpretty=normal", "--edition=2021", "-"], { cwd: root, input: text, encoding: "utf8", maxBuffer: 32 * 1024 * 1024 });
    if (result.error || result.status !== 0) throw Error(`${name}: rustc parse failed: ${result.error?.message ?? result.stderr}`);
    console.log(`rustc parsed ${name}`);
  }
}

if (mode === "--apply") {
  for (const [name, file] of Object.entries(paths)) assert.equal(readFileSync(file, "utf8"), originalText[name], `${name} changed during staged patch validation`);
  for (const [name, text] of Object.entries(source)) writeFileSync(paths[name], text);
  console.log(`Applied Compare progress scope and live status to ${Object.keys(source).length} files.`);
}

import fs from "node:fs";
import { spawnSync } from "node:child_process";

const editor = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor";
const files = new Map();

function change(name, from, to) {
  const path = editor + "/" + name;
  const source = files.get(path) ?? fs.readFileSync(path, "utf8");
  if (source.split(from).length !== 2) throw Error("Page navigation anchor absent or ambiguous: " + name + " " + from);
  files.set(path, source.replace(from, () => to));
}

const inspector = "🖼️page/🪟️windows/🦀️.rs";
change(inspector, "pub fn render_inspector(\n    snapshot: &PdfSnapshot,\n    selected:", "pub fn render_inspector(\n    snapshot: &PdfSnapshot,\n    current_page: usize,\n    selected:");
change(inspector, "    let heading = match &object {\n        None => format!(\"{} {}\", label(\"Page\", \"Seite\"), page_number(page_index.unwrap_or(0))),",
  "    let page_index = current_page.min(snapshot.pages.len().saturating_sub(1));\n    let heading = match &object {\n        None => format!(\"{} {}\", label(\"Page\", \"Seite\"), page_number(page_index)),");
change(inspector, "        let page_index = page_index.unwrap_or(0);\n        let page = snapshot.pages.get(page_index);",
  "        let page = snapshot.pages.get(page_index);");

const work = "🫧️transient/🧵️work/🦀️.rs";
change(work, "page::render_inspector(snapshot, (!selected.is_empty())",
  "page::render_inspector(snapshot, transient.map_or(0, |view| view.page as usize), (!selected.is_empty())");
change(work,
  "            let page_changed = next.page != current.page;\n            let turned = page_changed || next.mode != current.mode;",
  "            let page_changed = next.page != current.page;\n" +
  "            let selects_page = action == \"go-to-page\" || page_changed && matches!(intent, ViewIntent::PreviousPage | ViewIntent::NextPage);\n" +
  "            if self.arranges && selects_page && !page_model.pages.is_empty() {\n" +
  "                effects.push(page::select_effect(&format!(\"p{}:paper\", next.page), \"replace\"));\n" +
  "            }\n" +
  "            let turned = page_changed || next.mode != current.mode;");
change(work,
  "                    (true, _) => &[page::BODY_KEY, page::VIEW_CONTROLS_BODY_KEY, page::TEXT_LAYER_BODY_KEY, page::OUTLINE_BODY_KEY, page::COMMENTS_BODY_KEY],",
  "                    (true, _) => &[page::BODY_KEY, page::VIEW_CONTROLS_BODY_KEY, page::TEXT_LAYER_BODY_KEY, page::OUTLINE_BODY_KEY, page::COMMENTS_BODY_KEY, page::INSPECTOR_BODY_KEY],");
change(work,
  "                let bodies = [page::BODY_KEY, page::VIEW_CONTROLS_BODY_KEY, page::TEXT_LAYER_BODY_KEY, page::OUTLINE_BODY_KEY, page::COMMENTS_BODY_KEY];\n                semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: bodies.iter().map(|body| (*body).into()).collect(),",
  "                let mut window_bodies: Vec<String> = [page::BODY_KEY, page::VIEW_CONTROLS_BODY_KEY, page::TEXT_LAYER_BODY_KEY, page::OUTLINE_BODY_KEY, page::COMMENTS_BODY_KEY].into_iter().map(str::to_owned).collect();\n" +
  "                if page_changed { window_bodies.push(page::INSPECTOR_BODY_KEY.into()); }\n" +
  "                semio_plugin::kernel::UiDirtyScope::Partial { window_bodies,");

change(work,
  "                if step.view.as_ref().is_some_and(|next| next.tools != view.tools) {\n                    window_bodies.push(page::VIEW_CONTROLS_BODY_KEY.into());\n                }",
  "                if let Some(next) = &step.view {\n" +
  "                    if next.tools != view.tools || next.page != view.page {\n" +
  "                        window_bodies.push(page::VIEW_CONTROLS_BODY_KEY.into());\n" +
  "                    }\n" +
  "                    if next.page != view.page {\n" +
  "                        window_bodies.extend([page::TEXT_LAYER_BODY_KEY, page::OUTLINE_BODY_KEY, page::COMMENTS_BODY_KEY, page::INSPECTOR_BODY_KEY].map(str::to_owned));\n" +
  "                    }\n" +
  "                }");

const pointer = "🖼️page/🖐️manipulation/🦀️.rs";
change(pointer, "pub struct Manipulation {", "pub struct Manipulation {\n    focus_page: Option<usize>,");
change(pointer,
  '    let paper = sheet.page_at(pointer.x, pointer.y).map(|page| format!("p{page}:paper"));\n    let effects = match paper {\n        _ if extend => Vec::new(),\n        Some(id) => vec![select_effect(&id, "replace")],',
  '    let paper = sheet.page_at(pointer.x, pointer.y);\n    let effects = match paper {\n        _ if extend => Vec::new(),\n        Some(page) => vec![select_effect(&format!("p{page}:paper"), "replace")],');
change(pointer,
  '    Manipulation { effects, gesture: opened(Gesture::new(GestureKind::Marquee, sheet, pointer, chosen)), ..Default::default() }',
  '    Manipulation { effects, focus_page: if primary && !extend { paper } else { None }, gesture: opened(Gesture::new(GestureKind::Marquee, sheet, pointer, chosen)), ..Default::default() }');
change(pointer,
  '            PointerStep { effects: pressed.effects, view: next(&|view| view.gesture.clone_from(&gesture)), ..Default::default() }',
  [
    '            let view = next(&|view| {',
    '                view.gesture.clone_from(&gesture);',
    '                if let Some(page) = pressed.focus_page.filter(|page| *page != view.page) {',
    '                    view.page = page;',
    '                    view.anchor = None;',
    '                    view.comment_offset = None;',
    '                }',
    '            });',
    '            PointerStep { effects: pressed.effects, view, ..Default::default() }',
  ].join("\n"));

const thumbnails = "🖼️page/🔭️view/🖼️thumbnails/🦀️.rs";
const originalSelection = [
  '        let targets = json!([{ "granularity": "object", "id": thumbnail.target }]).to_string();',
  '        let mut selection = UiMapBuilder::try_new().ok_or_else(|| error("pdf.thumbnails.selection"))?;',
  '        for (key, value) in [("domainId", object_domain), ("targets", targets.as_str()), ("merge", "replace"), ("method", "pick")] {',
  '            selection.try_insert(key.to_owned(), UiValue::Text(UiText::clipped(value))).map_err(|_| error("pdf.thumbnails.selection"))?;',
  '        }',
  '',
].join("\n");
change(thumbnails, originalSelection, "");
change(thumbnails,
  '            .target(semio_plugin::activation_target((action(semio_plugin::INTERACTION_SELECT_ACTION_ID)?, Some(UiValue::Map(selection.finish()))))?)\n            .try_on_with(ui::Trigger::Drop',
  '            .target(semio_plugin::activation_target((action("go-to-page")?, Some(numbers(&[("page", page_number(page) as f64)])?)))?)\n            .try_on_with(ui::Trigger::Drop');
change(thumbnails,
  "one tree section of page rows, because a tree renders only its sections. " +
  "\`object_domain\` is the page editor's object selection domain; activating a row selects that page in it.",
  "one tree section of page rows. Activating a row navigates to its page; the editor's page-navigation command also selects the corresponding paper. " +
  "\`object_domain\` identifies the selection used for batch page actions.");

const unit = "🖼️page/🧪️tests/🔬️unit/🦀️.rs";
for (const selected of ["Some(&text.id)", "Some(&image.id)", "None", 'Some("p1:paper")', 'Some("p0:paper")']) {
  change(unit, "render_inspector(&snapshot, " + selected, "render_inspector(&snapshot, 0, " + selected);
}
change(unit,
  '    let inspector = render_inspector(&snapshot, 0, Some("p1:paper"), &semio_plugin::TreeWindows::unhosted(), "s.stdio.pdf@1.7/*#editor", semio_plugin::UiPublicationRevision(17), Locale::En).unwrap();\n    let mut shown = Vec::new();\n    let mut bindings = Vec::new();\n    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(inspector), |node| collect_inspector(node, &mut bindings, &mut shown));\n    assert!(shown.iter().any(|value| value == "140"));\n    assert!(shown.iter().any(|value| value == "Subject of the PDF"));\n    for name in ["insert-page", "move-page", "remove-page"] { assert!(bindings.iter().any(|value| value == name)); }',
  [
    '    let point = serde_json::json!({"x": 10.0, "y": 336.0, "screenX": 10.0, "screenY": 336.0, "button": 0.0});',
    '    let picked = pointer_step(&snapshot, &[], &ViewState::default(), PointerMode::Edit, "canvasPointerDown", &point.to_string()).unwrap();',
    '    assert_eq!(picked.view.map(|view| view.page), Some(1));',
    '    for (current_page, selection) in [(1, Some("p0:paper")), (1, None), (99, None)] {',
    '        let inspector = render_inspector(&snapshot, current_page, selection, &semio_plugin::TreeWindows::unhosted(), "s.stdio.pdf@1.7/*#editor", semio_plugin::UiPublicationRevision(17), Locale::En).unwrap();',
    '        let mut shown = Vec::new();',
    '        let mut bindings = Vec::new();',
    '        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(inspector), |node| collect_inspector(node, &mut bindings, &mut shown));',
    '        assert!(shown.iter().any(|value| value == "140"));',
    '        assert!(shown.iter().any(|value| value == "Subject of the PDF"));',
    '        for name in ["insert-page", "move-page", "remove-page"] { assert!(bindings.iter().any(|value| value == name)); }',
    '    }',
  ].join("\n"));
change(unit,
  '            assert!(section.children.iter().all(|row| row.children.is_empty()), "a strip without pictures or a selection holds bare page rows");',
  '            assert!(section.children.iter().all(|row| row.children.is_empty()), "a strip without pictures or a selection holds bare page rows");\n' +
  '            assert!(section.children.iter().all(|row| action_names(row).iter().any(|action| action == "go-to-page")));');
change("🖼️page/🧪️tests/🔬️unit/🪟️inspector-sections.rs", "render_inspector(snapshot, selected,", "render_inspector(snapshot, 0, selected,");
change("🖼️page/🧪️tests/🔬️unit/📝️native-page-edit/🦀️.rs", 'render_inspector(&snapshot, Some("p0:paper"),', 'render_inspector(&snapshot, 0, Some("p0:paper"),');

for (const [file, source] of files) {
  const parsed = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--crate-name", "navigation", "--edition=2024", "-Zparse-crate-root-only=yes", "-"], { input: source, encoding: "utf8" });
  if (parsed.status !== 0) throw Error(file + "\n" + (parsed.stderr || parsed.error));
}
if (process.argv.includes("--apply")) for (const [file, source] of files) fs.writeFileSync(file, source);
console.log(JSON.stringify({ parsed: files.size, applied: process.argv.includes("--apply") }));

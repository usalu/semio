import fs from "node:fs";
import { spawnSync } from "node:child_process";

const editor = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/";
const next = new Map();

function change(file, before, after) {
  const path = editor + file;
  const source = next.get(path) ?? fs.readFileSync(path, "utf8");
  if (source.split(before).length !== 2) throw Error("Empty PDF state anchor mismatch: " + file);
  next.set(path, source.replace(before, () => after));
}

const view = "🧭️view-controls/🦀️.rs";
change(view,
  '    let current = view.page.min(pages.saturating_sub(1));\n    let page_label = format!("{} (1–{})", label("Page number", "Seitenzahl"), pages.max(1));',
  [
    '    if pages == 0 {',
    '        let mut available = vec![line("pdf-view-page-count", empty_label(locale), false)?];',
    '        if placements.contains(&"page") {',
    '            available.push(choice("pdf-view-insert-page", label("Insert page", "Seite einfügen"), controller_id, "page", "")?);',
    '        }',
    '        return view_rows(vec![family("pdf-view-family-view", label("View", "Ansicht"), true,',
    '            vec![group("pdf-view-pages", label("Pages", "Seiten"), available)?])?]);',
    '    }',
    '    let current = view.page.min(pages - 1);',
    '    let page_label = format!("{} (1–{pages})", label("Page number", "Seitenzahl"));',
  ].join("\n"));
change(view,
  '    let mut column = ui::column().try_id("pdf-view-rows")',
  '    view_rows(rows)\n}\n\nfn view_rows(rows: Vec<semio_ui_contract::BuiltNode>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {\n' +
  '    let mut column = ui::column().try_id("pdf-view-rows")');

const inspector = "🪟️windows/🦀️.rs";
change(inspector,
  '    let page_index = current_page.min(snapshot.pages.len().saturating_sub(1));',
  '    let empty = snapshot.pages.is_empty();\n    let page_index = current_page.min(snapshot.pages.len().saturating_sub(1));');
change(inspector,
  '    let heading = match &object {\n        None => format!',
  '    let heading = match &object {\n        None if empty => empty_label(locale).into(),\n        None => format!');
change(inspector, '    if object.is_none() {\n        fixed.push(inspector_note', '    if object.is_none() && !empty {\n        fixed.push(inspector_note');
change(inspector,
  '        let mut page_actions = vec![("pdf-insert-page", "insert-page", "plus", label("Insert page after", "Seite danach einfügen"),',
  '        let insert = if empty { label("Insert first page", "Erste Seite einfügen") } else { label("Insert page after", "Seite danach einfügen") };\n' +
  '        let mut page_actions = vec![("pdf-insert-page", "insert-page", "plus", insert,');
change(inspector,
  '        let authoring = authoring_actions(page_index, size, locale);\n        let link = link_field(size);',
  '        let mut authoring = authoring_actions(page_index, size, locale);\n' +
  '        if empty { authoring.retain(|row| matches!(row.action, "merge-pick" | "remove-hidden-information")); }\n' +
  '        let link = page.map(|_| link_field(size));');
change(inspector,
  '        sections.push(inspector_section(windows, "pdf-object-page", label("Page settings", "Seiteneinstellungen"), true, setup.len(), |index| field(&setup, index))?);',
  '        if !empty {\n            sections.push(inspector_section(windows, "pdf-object-page", label("Page settings", "Seiteneinstellungen"), true, setup.len(), |index| field(&setup, index))?);\n        }');
change(inspector,
  'true, authoring.len() + 1, |index| match authoring.get(index) {\n            Some(row) => action_row(row, controller_id),\n            None => field_row(page_index, "", &link, controller_id, publication_revision, locale),',
  'true, authoring.len() + usize::from(link.is_some()), |index| match authoring.get(index) {\n' +
  '            Some(row) => action_row(row, controller_id),\n' +
  '            None => link.as_ref().map_or_else(|| Err(inspector_error("pdf.object.field")), |link| field_row(page_index, "", link, controller_id, publication_revision, locale)),');

const unit = "🧪️tests/🔬️unit/🦀️.rs";
change(unit,
  '/// 🪟 The strip of a document without pages still renders:',
  [
    '#[test]',
    'fn zero_page_document_offers_insertion_and_only_document_inspector_actions() {',
    '    let snapshot = PdfSnapshot::default();',
    '    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();',
    '    let controller = "s.stdio.pdf@1.7/*#editor";',
    '    for locale in [Locale::En, Locale::De] {',
    '        let view = render_view_controls(controller, &ViewState::default(), 0, 1.0, None, &["page", "text"], locale).unwrap();',
    '        let mut bindings = std::collections::BTreeSet::new();',
    '        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(view), |node| bound_actions(node, &mut bindings));',
    '        assert!(bindings.contains("set-placement"));',
    '        assert!(!bindings.contains("go-to-page"));',
    '        let mut bindings = std::collections::BTreeSet::new();',
    '        visit_inspector(&snapshot, None, controller, locale, &mut |node| bound_actions(node, &mut bindings));',
    '        assert!(bindings.contains("insert-page") && bindings.contains("set-info-field") && bindings.contains("merge-pick"));',
    '        assert!(!bindings.contains("set-page-rotation") && !bindings.contains("create-annotation") && !bindings.contains("remove-page"));',
    '    }',
    '}',
    '',
    '/// 🪟 The strip of a document without pages still renders:',
  ].join("\n"));

for (const [file, source] of next) {
  const parsed = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--crate-name", "navigation", "--edition=2024", "-Zparse-crate-root-only=yes", "-"], { input: source, encoding: "utf8" });
  if (parsed.status !== 0) throw Error(file + "\n" + (parsed.stderr || parsed.error));
}
if (process.argv.includes("--apply")) for (const [file, source] of next) fs.writeFileSync(file, source);
console.log(JSON.stringify({ parsed: next.size, applied: process.argv.includes("--apply") }));

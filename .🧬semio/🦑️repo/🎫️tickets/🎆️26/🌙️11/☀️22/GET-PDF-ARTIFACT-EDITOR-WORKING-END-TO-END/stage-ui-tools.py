"""Discoverable tools (defect 10), shortcut list and internal names (16, 17), German and polish (18)."""
import json
exec(open(__import__("pathlib").Path(__file__).with_name("stage-ui-edit.py")).read())
P = "✏️editor/🖼️page/"
W = P + "🪟️windows/🦀️.rs"

edit(W, "WindowLayoutNode::Split { axis: Axis::Vertical, size: Some(0.58), children: vec![stack(0.2, &[VIEW_CONTROLS_WINDOW_KIND_ID]), stack(0.8, &[main_window_kind_id])] },\n            stack(0.26, &[INSPECTOR_WINDOW_KIND_ID, TEXT_LAYER_WINDOW_KIND_ID, COMMENTS_WINDOW_KIND_ID, semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_WINDOW_KIND_ID, semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_WINDOW_KIND_ID]),",
     "stack(0.58, &[main_window_kind_id]),\n            WindowLayoutNode::Split { axis: Axis::Vertical, size: Some(0.26), children: vec![stack(0.64, &[VIEW_CONTROLS_WINDOW_KIND_ID]), stack(0.36, &[INSPECTOR_WINDOW_KIND_ID, TEXT_LAYER_WINDOW_KIND_ID, COMMENTS_WINDOW_KIND_ID, semio_s_artifact_stdio_contract::editing::SNAPSHOT_DETAILS_WINDOW_KIND_ID, semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_WINDOW_KIND_ID])] },")
edit(W, "WindowLayoutNode::Split { axis: Axis::Vertical, size: Some(0.66), children: vec![stack(0.18, &[VIEW_CONTROLS_WINDOW_KIND_ID]), stack(0.82, &[main_window_kind_id])] },\n            stack(0.34, &[",
     "stack(0.66, &[main_window_kind_id]),\n            WindowLayoutNode::Split { axis: Axis::Vertical, size: Some(0.34), children: vec![stack(0.55, &[VIEW_CONTROLS_WINDOW_KIND_ID]), stack(0.45, &[")
edit(W, "semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_WINDOW_KIND_ID]),\n        ] },\n    };\n    semio_plugin::create_named_layout", "semio_s_artifact_stdio_contract::editing::SNAPSHOT_SOURCE_WINDOW_KIND_ID])] },\n        ] },\n    };\n    semio_plugin::create_named_layout")
edit(W, "/// 🪟️ The default layout: navigation tabs left, the page with its controls in the wide centre, object and text tabs right.", "/// 🪟️ The default layout: navigation tabs left, the page in the wide centre, the tools above the object and text tabs right.")
edit(W, "/// 📲️ The tablet layout: the page with its controls beside one side pane of tabs;", "/// 📲️ The tablet layout: the page beside one side pane with the tools above the tabs;")

D = '''/// 🙈️ Verbs that take object ids, resource names or raw PDF values. Panels, the canvas and agents dispatch them; the command list does not offer them.
const PANEL_ONLY_COMMANDS: [&str; 56] = ['''
hidden = ["set-text", "move", "resize", "delete", "arrange-objects", "set-text-style", "set-text-block", "replace-match", "set-fill", "set-stroke", "set-image", "set-info-field", "set-annotation", "set-annotation-style", "set-annotation-border", "set-annotation-markup", "set-annotation-kind", "set-annotation-appearance", "set-form-settings", "set-form-field", "set-field-data", "fill-form-field", "set-extra-entry", "set-page-extra", "set-entry", "set-catalog-entry", "set-trailer-entry", "set-indirect-object", "set-mesh-reference", "set-glyph", "set-font", "set-font-size", "set-font-reference", "set-font-metrics", "set-graphics-state", "set-pattern", "set-color-space", "set-properties", "set-image-mask", "set-form-content", "set-resource-detail", "set-output-intent", "set-open-action", "set-document-id", "set-mark-info", "set-metadata", "set-page-box", "set-page-user-unit", "set-optional-content", "set-embedded-file", "remove-embedded-file", "set-named-destination", "remove-named-destination", "compare-document", "set-outline", "set-encryption"]
assert len(hidden) == 56, len(hidden)
edit(W, "/// ✏️ The document edit verbs: one action per edit", D + ", ".join(f'"{name}"' for name in hidden) + "];\n\n/// ✏️ The document edit verbs: one action per edit")
edit(W, "    } else { action }).collect()\n}", "    } else { action }).map(|action| {\n        let offered = action.in_palette && !PANEL_ONLY_COMMANDS.contains(&action.id.as_str());\n        action.with_in_palette(offered)\n    }).collect()\n}")

fixture = tree / (B + P + "🧪️tests/🔬️unit/🧪️palette.json")
fixture.parent.mkdir(parents=True, exist_ok=True)
fixture.write_text(json.dumps({"hidden": hidden, "offered": ["insert-text", "insert-image", "insert-page", "remove-page", "crop-pages", "stamp-pages", "merge-pick", "extract-pages", "protect-document", "print-document", "export-document"]}, ensure_ascii=False) + "\n")
law = tree / (B + P + "🧪️tests/🔬️unit/🧭️palette/🦀️.rs")
law.parent.mkdir(parents=True, exist_ok=True)
law.write_text('''//! 🧭️ The command list offers user verbs only, against the neutral fixture.

use super::*;

#[test]
fn the_command_list_offers_no_verb_that_needs_an_object_id() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️palette.json")).unwrap();
    let definitions = edit_command_definitions();
    for (key, offered) in [("hidden", false), ("offered", true)] {
        for id in fixture[key].as_array().unwrap() {
            let id = id.as_str().unwrap();
            let definition = definitions.iter().find(|definition| definition.id == id).unwrap_or_else(|| panic!("{id}: undeclared"));
            assert_eq!(definition.in_palette, offered, "{id}");
        }
    }
}
''')
U = P + "🧪️tests/🔬️unit/🦀️.rs"
edit(U, '#[path = "📝️form-widgets/🦀️.rs"]', '#[path = "🧭️palette/🦀️.rs"]\nmod command_palette;\n\n#[path = "📝️form-widgets/🦀️.rs"]')

V = P + "🧭️view-controls/🦀️.rs"
edit(V, 'label: LocalizedLabel::native("Navigate and find", "Navigieren und Suchen"),', 'label: LocalizedLabel::native("Tools", "Werkzeuge"),')
edit(V, '    viewing.extend(shortcuts);\n', '    if edits {\n        viewing.push(group("pdf-view-document", label("Document", "Dokument"), vec![button("pdf-view-print", label("Print", "Drucken"), controller_id, "print", false)?])?);\n    }\n    viewing.extend(shortcuts);\n')
edit(V, 'family("pdf-view-family-find", label("Find and replace", "Suchen und ersetzen"), !view.query.is_empty(), ', 'family("pdf-view-family-find", label("Find and replace", "Suchen und ersetzen"), true, ')
edit(V, 'label("Text", "Text"), [TEXT_TOOL, "text", "note", "freeText", "stamp"]', 'label("Text and comments", "Text und Kommentare"), [TEXT_TOOL, "text", "note", "freeText", "stamp"]')
edit(V, 'label("Shapes and drawing", "Formen und Zeichnen")', 'label("Shapes, images and drawing", "Formen, Bilder und Zeichnen")')
edit(V, 'label("Page tools", "Seitenwerkzeuge")', 'label("Pages, headers and crop", "Seiten, Kopfzeilen und Zuschnitt")')
text = (tree / (B + V)).read_text()
if "Drag to set its size" not in text:
    text = text.replace('"Click on a page to place it. Escape cancels. The actions form takes exact values.", "Zum Platzieren auf eine Seite klicken. Escape bricht ab.', '"Click on a page to place it. Drag to set its size. Escape cancels. The actions form takes exact values.", "Zum Platzieren auf eine Seite klicken. Ziehen legt die Größe fest. Escape bricht ab.')
    text = text.replace('        rows.push(line("pdf-view-placement", hint, true)?);', '        rows.insert(if hint.is_empty() { rows.len() } else { 0 }, line("pdf-view-placement", hint, true)?);')
    (tree / (B + V)).write_text(text)

R = P + "🧭️view-controls/🧰️tool-rows/🦀️.rs"
edit(R, 'shortcuts = Some(group("pdf-view-shortcut-list", label("Keyboard shortcuts", "Tastenkürzel"), keys)?);', '''let mut list = ui::column().try_id("pdf-view-shortcut-list").map_err(|_| controls_error("pdf.view.group-id"))?.try_label(label("Keyboard shortcuts", "Tastenkürzel")).map_err(|_| controls_error("pdf.view.group-label"))?;
        for key in keys {
            list = list.try_child(key).map_err(|_| controls_error("pdf.view.group-child"))?;
        }
        shortcuts = Some(list.try_build().map_err(|_| controls_error("pdf.view.group"))?);''')

F = P + "🧪️tests/🔬️unit/🧪️view-controls.json"
edit(F, '"pdf-view-insert-page": "Insert page"\n', '"pdf-view-insert-page": "Insert page",\n      "pdf-view-print": "Print"\n')
edit(F, '"pdf-view-insert-page": "Seite einfügen"\n', '"pdf-view-insert-page": "Seite einfügen",\n      "pdf-view-print": "Drucken"\n')
edit(F, '"wrapped": ["pdf-view-pages", ', '"wrapped": ["pdf-view-pages", "pdf-view-document", ')

H = P + "🔭️view/🖼️thumbnails/🦀️.rs"
edit(H, 'format!("{} {} / {count} ({}x{})", label(locale, "Page", "Seite"), page_number(page), thumbnail.width, thumbnail.height)', 'format!("{} {} / {count}", label(locale, "Page", "Seite"), page_number(page))')

L = P + "♿️text-layer/🦀️.rs"
edit(L, "} else if object.text.is_empty() {", "} else if object.text.is_empty() || !matches!(object.kind, ObjectKind::Text | ObjectKind::Annotation) {")

S = P + "🗺️scene/🦀️.rs"
edit(S, "if !item.object.text.is_empty() {\n                    layers.push(json!({ \"id\": format!(\"{}.label\"", "if item.object.kind == ObjectKind::Annotation && !item.object.text.is_empty() {\n                    layers.push(json!({ \"id\": format!(\"{}.label\"")

I = P + "🔎️inspector/🦀️.rs"
edit(I, '("pdf-page-trapped", "Trapped", "Überfüllt", "trapped"', '("pdf-page-trapped", "Trapped", "Trapping", "trapped"')

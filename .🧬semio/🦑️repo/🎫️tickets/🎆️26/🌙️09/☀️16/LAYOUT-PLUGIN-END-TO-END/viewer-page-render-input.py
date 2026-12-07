from pathlib import Path
import difflib
import sys

root = Path(__file__).resolve().parents[7]
viewer = root / '✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer'
paths = [viewer / '🦀️.rs', viewer / '🎭️modes/👁️view/🪟️windows/👁️preview/🦀️.rs', viewer / '🎭️modes/👁️view/🪟️windows/👁️preview/🧪️tests/🔬️unit/🦀️.rs']
original = {path:path.read_text() for path in paths}
changed = dict(original)

def replace(path, before, after):
    value = changed[path]
    if value.count(before) != 1:
        raise SystemExit(f'expected exactly one current source anchor in {path}: {before!r}')
    changed[path] = value.replace(before, after, 1)

app, preview, test = paths
replace(app, 'preview::BODY_KEY => preview::render(doc.snapshot, view_state.locale)?,', 'preview::BODY_KEY => preview::render(doc.snapshot, &preview::config::current(_cfg).active_page_id, view_state.locale)?,')
replace(preview, 'fn viewer_canvas_layers(doc: &LayoutSnapshot) -> String {\n    let Some(page) = doc.pages.first() else {', 'fn viewer_canvas_layers(doc: &LayoutSnapshot, active_page_id: &str) -> String {\n    let Some(page) = crate::viewer_page(doc, active_page_id) else {')
replace(preview, 'pub fn render(doc: &LayoutSnapshot, locale: semio_plugin::Locale)', 'pub fn render(doc: &LayoutSnapshot, active_page_id: &str, locale: semio_plugin::Locale)')
replace(preview, 'layers_json: viewer_canvas_layers(doc)', 'layers_json: viewer_canvas_layers(doc, active_page_id)')
replace(preview, '//#region 🧪️Tests', '#[path = "🎚️config/🦀️.rs"]\npub mod config;\n\n//#region 🧪️Tests')
replace(test, 'render(&document, semio_plugin::Locale::En)', 'render(&document, "", semio_plugin::Locale::En)')
replace(test, 'viewer_canvas_layers(&document)', 'viewer_canvas_layers(&document, "")')
for path in paths:
    print(''.join(difflib.unified_diff(original[path].splitlines(True), changed[path].splitlines(True), fromfile=str(path), tofile=str(path))))
if '--apply' in sys.argv:
    for path in paths:
        if path.read_text() != original[path]:
            raise SystemExit(f'concurrent source changed: {path}')
    for path in paths:
        path.write_text(changed[path])

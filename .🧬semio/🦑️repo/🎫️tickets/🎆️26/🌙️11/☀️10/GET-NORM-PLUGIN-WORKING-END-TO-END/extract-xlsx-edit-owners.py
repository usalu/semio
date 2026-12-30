from pathlib import Path
import os, tomllib

xlsx = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
base = xlsx / "🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
editor = base / "✏️editor"
main = base / "📦️packages/🦀️rust"
nav = editor / "🔎️find"
rules = editor / "🧭️edit-rules"
base_manifest = main / "Cargo.toml"
base_data = tomllib.loads(base_manifest.read_text())
deps = base_data["dependencies"]
def write(p, old, new):
    text = p.read_text()
    if old not in text: raise RuntimeError(f"missing expected content in {p}")
    p.write_text(text.replace(old, new))
def manifest(folder, name, lib, names):
    path = folder / "📦️packages/🦀️rust"
    path.mkdir(parents=True, exist_ok=True)
    workspace = os.path.relpath(xlsx, path)
    lines = ["[package]", f'workspace = "{workspace}"', f'name = "{name}"',
        "version.workspace = true", "edition.workspace = true", "rust-version.workspace = true",
        'description = "📊 XLSX editor feature owner."', "", "[package.metadata.semio]", 'role = "artifact"',
        "", "[lints]", "workspace = true", "", "[lib]", f'path = "{lib}"', "", "[dependencies]"]
    for name in names:
        spec = deps[name]
        if spec.get("workspace"):
            lines.append(f'{name} = {{ workspace = true }}')
        else:
            target = (main / spec["path"]).resolve()
            rel = os.path.relpath(target, path.resolve())
            lines.append(f'{name} = {{ path = "{rel}" }}')
    lines += ["", "[dev-dependencies]", "serde_json = { workspace = true }", ""]
    (path / "Cargo.toml").write_text("\n".join(lines))
    return path

common = ["semio-os-kernel", "semio-plugin", "semio-s-artifact-stdio-contract",
 "semio-s-artifact-stdio-xml", "semio-s-artifact-stdio-zip",
 "semio-s-artifact-stdio-xlsx-base-commands", "semio-s-artifact-stdio-xlsx-base-inferences",
 "semio-s-artifact-stdio-xlsx-base-model", "semio-s-artifact-stdio-xlsx-worksheet-pin", "semio-ui-locale"]
nav_deps = common + ["semio-s-artifact-stdio-xlsx-base-number-format", "semio-framework-value"]
rules_deps = common + ["semio-s-artifact-stdio-xlsx-base-mutations", "semio-framework-value"]
navpkg = manifest(nav, "semio-s-artifact-stdio-xlsx-navigation", "../../🦀️.rs", nav_deps)
rulespkg = manifest(rules, "semio-s-artifact-stdio-xlsx-edit-rules", "../../host.rs", rules_deps)
(rules / "host.rs").write_text('//! 🧭 XLSX workbook editing rules and command planning.\n#[path = "🦀️.rs"]\npub mod edit_rules;\n#[path = "../🎮️commands/workbook.rs"]\npub mod workbook_commands;\n')
(nav / "cell-selection.rs").write_text('//! 🎯 Worksheet cell selection identities.\nuse semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_letter;\n/// 🕹️ Worksheet cell interaction domain.\npub const CELLS_DOMAIN: &str = "cells";\n/// 📍 Worksheet cell granularity.\npub const CELL_GRANULARITY: &str = "cell";\n/// 🧭 Identifies a cell by worksheet relationship and position.\npub fn cell_id(relationship_id: &str, row: u32, column: u32) -> String { format!("{relationship_id}!{}{row}", column_letter(column)) }\n')
p = nav / "🦀️.rs"
p.write_text(p.read_text() + '#[path = "cell-selection.rs"]\npub mod cell_selection;\n')
write(nav / "selection.rs", "use crate::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::{cell_id, CELLS_DOMAIN, CELL_GRANULARITY};", "use crate::cell_selection::{cell_id, CELLS_DOMAIN, CELL_GRANULARITY};")
write(nav / "selection.rs", "crate::worksheet_pin::windows::BODY_KEY", "semio_s_artifact_stdio_xlsx_worksheet_pin::windows::BODY_KEY")
write(nav / "job.rs", "crate::editor::xlsx::standards::v_ecma_376::subsets::base::number_format::", "semio_s_artifact_stdio_xlsx_base_number_format::")
write(rules / "🦀️.rs", "crate::worksheet_pin::", "semio_s_artifact_stdio_xlsx_worksheet_pin::")
write(rules / "🦀️.rs", "super::workbook_commands::FAULT_NOTICES", "crate::workbook_commands::FAULT_NOTICES")
workbook = editor / "🎮️commands/workbook.rs"
write(workbook, "use super::{Locale, XlsxEditorCommand, XlsxMutation, XlsxSnapshot};", "use semio_ui_locale::Locale;\nuse semio_s_artifact_stdio_xlsx_base_commands::XlsxEditorCommand;\nuse semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;\nuse semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;")
clip = editor / "📋️clipboard/🦀️.rs"
text = clip.read_text()
start = text.index("/// 🕹️ The framework interaction domain")
end = text.index("use crate::worksheet_pin", start)
text = text[:start] + "pub use semio_s_artifact_stdio_xlsx_navigation::cell_selection::{cell_id, CELLS_DOMAIN, CELL_GRANULARITY};\n" + text[end:]
start = text.index("/// 🧭️ Resolves the selected relationship")
end = text.index("\nfn invalid(", start)
text = text[:start] + text[end:]
clip.write_text(text)
component = editor / "🦀️.rs"
write(component, '#[path = "🧭️edit-rules/🦀️.rs"]\npub mod edit_rules;', 'pub use semio_s_artifact_stdio_xlsx_edit_rules::edit_rules;')
write(component, '#[path = "🎮️commands/workbook.rs"]\npub mod workbook_commands;', 'pub use semio_s_artifact_stdio_xlsx_edit_rules::workbook_commands;')
lib = main / "🦀️.rs"
write(lib, '#[path = "../../✏️editor/🔎️find/🦀️.rs"]\n                        pub mod find;', 'pub use semio_s_artifact_stdio_xlsx_navigation as find;')
s = base_manifest.read_text()
s = s.replace("[dependencies]\n", '[dependencies]\nsemio-s-artifact-stdio-xlsx-navigation = { path = "../../✏️editor/🔎️find/📦️packages/🦀️rust" }\nsemio-s-artifact-stdio-xlsx-edit-rules = { path = "../../✏️editor/🧭️edit-rules/📦️packages/🦀️rust" }\n', 1)
base_manifest.write_text(s)
ws = xlsx / "Cargo.toml"
s = ws.read_text()
insert = "".join('    "' + os.path.relpath(path, xlsx) + '",\n' for path in (navpkg, rulespkg))
s = s.replace("members = [\n", "members = [\n" + insert, 1)
ws.write_text(s)

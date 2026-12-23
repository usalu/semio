"""Mounts the sequence tsv and xlsx leaves, declares the kinds once and adds the crate dependencies (run once from the repo root)."""
import pathlib, re
art = pathlib.Path("✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence")
subset = art / "🏅️standards/🔖️1/🪆️subsets/✳️any"

def edit(path, old, new, count=1):
    source = path.read_text()
    assert old in source, f"{path}: {old[:60]!r}"
    path.write_text(source.replace(old, new, count))

mirror = subset / "🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"
source = mirror.read_text()
for side, direction in (("📥️import/🧩️deserializers", "deserializers"), ("📤️export/🧵️serializers", "serializers")):
    lines = source.split("\n")
    start = next(i for i, l in enumerate(lines) if f"🚪️io/{side}/🗿️artifacts/📊️csv/" in l)
    head = next(i for i in range(start, 0, -1) if lines[i].strip() == "pub mod csv {") - 1
    indent = len(lines[head]) - len(lines[head].lstrip())
    depth, end = 0, head + 1
    while True:
        depth += lines[end].count("{") - lines[end].count("}")
        if depth == 0 and "}" in lines[end]:
            break
        end += 1
    block = "\n".join(lines[head:end + 1])
    added = []
    for name, module, folder in (("tsv", "v_iana", "📑️tsv/🔖️iana"), ("xlsx", "v_ecma_376", "📕️xlsx/🔖️ecma-376")):
        added.append(block.replace("pub mod csv {", f"pub mod {name} {{").replace("v_rfc4180", module).replace("📊️csv/🔖️rfc4180", folder))
    lines[end + 1:end + 1] = "\n".join(added).split("\n")
    source = "\n".join(lines)
mirror.write_text(source)

root = art / "🦀️.rs"
for direction in ("import::deserializers", "export::serializers"):
    line = f"pub use semio_s_artifact_sequence_sequence_tests::standards::v1::subsets::any::io::{direction}::artifacts::csv;"
    edit(root, line, line + "\n                                " + line.replace("::csv;", "::tsv;") + "\n                                " + line.replace("::csv;", "::xlsx;"))

schema = subset / "🧬️schema/🦀️.rs"
edit(schema, "//#region 🔖️Artifact\n", '''//#region 🔖️StdioKinds
/// 📥️ The stdio kinds a file of which the sequence editor opens.
pub const SEQUENCE_IMPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.json", "stdio.md", "stdio.tsv", "stdio.txt", "stdio.xlsx"];
/// 📤️ The stdio kinds the sequence editor saves.
pub const SEQUENCE_EXPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.json", "stdio.md", "stdio.tsv", "stdio.txt", "stdio.xlsx"];
//#endregion 🔖️StdioKinds

//#region 🔖️Artifact
''')

v1 = art / "🏅️standards/🔖️1/🦀️.rs"
for direction, upper in (("export", "EXPORT"), ("import", "IMPORT")):
    edit(v1, f'{direction}_stdio_kinds: vec!["stdio.csv".into(), "stdio.json".into(), "stdio.md".into()],', f'{direction}_stdio_kinds: semio_s_artifact_sequence_sequence_schema::SEQUENCE_{upper}_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),')

deps = ["tsv", "xlsx-base", "xlsx-base-model"]
paths = {"tsv": "📑️tsv/📦️packages/🦀️rust", "xlsx-base": "📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust", "xlsx-base-model": "📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📦️packages/🦀️rust"}
workspace = art / "Cargo.toml"
for dep in deps:
    edit(workspace, "[workspace.dependencies.serde]", f'[workspace.dependencies.semio-s-artifact-stdio-{dep}]\npath = "../../../🗄️stdio/🗿️artifacts/{paths[dep]}"\n\n[workspace.dependencies.serde]')
tests = subset / "🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml"
edit(tests, "semio-s-artifact-stdio-md = { workspace = true }\n", "semio-s-artifact-stdio-md = { workspace = true }\n" + "".join(f"semio-s-artifact-stdio-{dep} = {{ workspace = true }}\n" for dep in deps))
edit(tests, '[dev-dependencies]\n', '[dev-dependencies]\ncalamine = "0.36.1"\ncsv = "1.4.0"\npulldown-cmark = { version = "0.13", default-features = false }\n')

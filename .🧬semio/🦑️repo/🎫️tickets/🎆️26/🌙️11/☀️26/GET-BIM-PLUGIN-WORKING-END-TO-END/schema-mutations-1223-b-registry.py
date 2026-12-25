"""🗂️ Adds the registry rows of mut-any-217..239 to the shared registry files of ~/.frz/features1223, one small insertion per list. Idempotent."""
import importlib.util
import pathlib
import re

spec = importlib.util.spec_from_file_location("leaves", pathlib.Path(__file__).resolve().parent / "schema-mutations-1223-b.py")
g = importlib.util.module_from_spec(spec)
spec.loader.exec_module(g)

KINDS = list(g.NUMBERS)


def insert(path, before, rows, marker):
    text = path.read_text(encoding="utf-8")
    if marker in text:
        return
    matches = [m.start() for m in re.finditer(before, text)]
    assert len(matches) == 1, (path.name, before, len(matches))
    at = matches[0]
    path.write_text(text[:at] + rows + text[at:], encoding="utf-8")


def module(kind):
    return f"semio_s_artifact_bim_model_mut_any_{g.NUMBERS[kind]}::{g.ROOT}::mutations::{g.snake(kind)}"


registry = g.MUTATIONS / "🦀️.rs"
insert(registry, r"\n\}\n\n#\[cfg\(test\)\]\n#\[path = \"🧪️tests/🧰️kit", "".join(f"\n    pub use {module(k)};" for k in KINDS), module(KINDS[0]) + ";")
insert(registry, r"\n\)\)\]\npub enum ModelMutation", "".join(f"\n    {g.pascal(k)}," for k in KINDS), f"    {g.pascal(KINDS[0])},")
insert(registry, r"\n\}\n\n/// 🏷️ The kebab spelling", "".join(f"\n    {g.pascal(k)}({module(k)}::{g.pascal(k)})," for k in KINDS), f"    {g.pascal(KINDS[0])}(")
insert(registry, r"\n\];\n//#endregion 🔖️Operations", "".join(f'\n    "{k}",' for k in KINDS), f'"{KINDS[0]}",')

adapter = g.SUBSET / "🧪️tests/🏙️mutate-model-1-any/🦀️.rs"
insert(adapter, r"\n\];\n\n/// 📄️ The plugin's own committed real DSL artifact", "".join(f'\n    "{k}",' for k in KINDS), f'"{KINDS[0]}",')

binary = g.SUBSET / "🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio"
if f"record {KINDS[0]} " not in binary.read_text(encoding="utf-8"):
    text = binary.read_text(encoding="utf-8").rstrip("\n")
    binary.write_text(text + "".join(f"\nrecord {k} tag={g.TAGS[k]}\nfield payload bytes" for k in KINDS) + "\n", encoding="utf-8")

grammar = g.SUBSET / "🚪️io/📝️text/🧬️mutations/🗣️mutations.grammar.semio"
insert(grammar, r" field\+\n", "".join(f' | "{k}"' for k in KINDS), f'"{KINDS[0]}"')

workspace = g.PLUGIN / "Cargo.toml"


def relative(manifest, kind):
    target = g.MUTATIONS / g.FOLDERS[kind] / "📦️packages/🦀️rust"
    import os
    return os.path.relpath(target, manifest.parent)


text = workspace.read_text(encoding="utf-8")
if relative(workspace, KINDS[0]) not in text:
    anchor = next(line for line in text.splitlines(True) if "👪️create-group/📦️packages" in line)
    workspace.write_text(text.replace(anchor, anchor + "".join(f'    "{relative(workspace, k)}",\n' for k in KINDS)), encoding="utf-8")

for manifest in [g.SCHEMA / "🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml", g.PLUGIN / "📦️packages/🦀️rust/Cargo.toml", g.SUBSET / "👁️viewer/📦️packages/🦀️rust/Cargo.toml"]:
    text = manifest.read_text(encoding="utf-8")
    first = f"semio-s-artifact-bim-model-mut-any-{g.NUMBERS[KINDS[0]]} "
    if first in text:
        continue
    out = []
    for line in text.splitlines(True):
        testkit = re.findall(r'"semio-s-artifact-bim-model-mut-any-192/testkit"', line)
        if testkit:
            line = line.replace(testkit[0], testkit[0] + "".join(f', "semio-s-artifact-bim-model-mut-any-{g.NUMBERS[k]}/testkit"' for k in KINDS))
        out.append(line)
        if line.startswith("semio-s-artifact-bim-model-mut-any-192 "):
            featured = ', features = ["testkit"]' if "features" in line else ""
            out.extend(f'semio-s-artifact-bim-model-mut-any-{g.NUMBERS[k]} = {{ path = "{relative(manifest, k)}"{featured} }}\n' for k in KINDS)
    manifest.write_text("".join(out), encoding="utf-8")
    print(manifest.parts[-4], sum("mut-any-" in line and "path" in line for line in out))

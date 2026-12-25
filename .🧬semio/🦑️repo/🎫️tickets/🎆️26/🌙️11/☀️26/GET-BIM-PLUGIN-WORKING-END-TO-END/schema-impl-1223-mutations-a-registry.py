#!/usr/bin/env python3
"""🧾️ Adds the registry rows of `mut-any-194`…`216` to the shared files of the private copy, idempotently. Run with `python3 -I`."""
import importlib.util
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("leaves", HERE / "schema-impl-1223-mutations-a.py")
sys.dont_write_bytecode = True
W = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(W)

BIM = W.ROOT / "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model"
ANY = W.ROOT / W.ANY
SCHEMA = ANY / "🧬️schema"


def package(number):
    return f"semio-s-artifact-bim-model-mut-any-{number}"


def folder(number):
    return f"🧬️mutations/{W.DIRS[W.CRATES[number][0]]}/📦️packages/🦀️rust"


def edit(path, change):
    text = path.read_text()
    new = change(text)
    if new != text:
        path.write_text(new)


def after(text, anchor, rows, marker):
    if marker in text:
        return text
    at = text.index(anchor)
    end = text.index("\n", at) + 1
    return text[:end] + rows + text[end:]


def workspace(text):
    rows = "".join(f'    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/{folder(n)}",\n' for n in W.CRATES)
    return after(text, "🧬️mutations/👪️create-group/📦️packages/🦀️rust\",", rows, folder(194))


def manifest(prefix):
    def change(text):
        if package(194) + " = " in text:
            return text
        normal = "".join(f'{package(n)} = {{ path = "{prefix}{folder(n)}" }}\n' for n in W.CRATES)
        tested = "".join(f'{package(n)} = {{ path = "{prefix}{folder(n)}", features = ["testkit"] }}\n' for n in W.CRATES)
        lines = text.split("\n")
        first = next(i for i, l in enumerate(lines) if l.startswith(package(192) + " = "))
        for last in [i for i, l in enumerate(lines) if i > first and l.startswith(package(192) + " = ")]:
            lines.insert(last + 1, tested.rstrip("\n"))
        lines.insert(first + 1, normal.rstrip("\n"))
        flags = "".join(f', "{package(n)}/testkit"' for n in W.CRATES)
        anchor = f'"{package(192)}/testkit"'
        return "\n".join(lines).replace(anchor, anchor + flags, 1)

    return change


def script(text):
    if f'"{package(194)}"' in text:
        return text
    anchor = f'"{package(192)}"'
    return text.replace(anchor, anchor + "".join(f', "{package(n)}"' for n in W.CRATES), 1)


KINDS = [kind for number in sorted(W.CRATES) for kind in W.CRATES[number]]
ORDER = sorted(KINDS, key=lambda kind: W.LEAVES[kind]["tag"])


def aggregate(text):
    variants = "".join(f"    {W.pascal(k)}({W.payload_type(W.HOST[k], k)}),\n" for k in ORDER)
    text = after(text, "    DeleteGroup(semio_s_artifact_bim_model_mut_any_192::", variants, "    PinElements(")
    if not re.search(r"\bPinElements, UnpinElements\b", text):
        anchor = "CreateGroup, SetGroup, DeleteGroup,"
        assert anchor in text
        text = text.replace(anchor, anchor + "\n    " + ", ".join(W.pascal(k) for k in ORDER) + ",", 1)
    exports = "".join(f"    pub use {W.module(W.HOST[k], k)};\n" for k in ORDER)
    return after(text, "    pub use semio_s_artifact_bim_model_mut_any_192::standards::v1::subsets::any::schema::mutations::create_group;", exports, "mutations::pin_elements;")


def binary(text):
    if "record pin-elements " in text:
        return text
    rows = "".join(f"record {k} tag={W.LEAVES[k]['tag']}\nfield payload bytes\n" for k in ORDER)
    anchor = "record delete-group tag=25011\nfield payload bytes\n"
    assert anchor in text
    return text.replace(anchor, anchor + rows, 1)


def grammar(text):
    if '"pin-elements"' in text:
        return text
    anchor = '"delete-group"'
    assert anchor in text
    return text.replace(anchor, anchor + "".join(f' | "{k}"' for k in ORDER), 1)


def kinds(text):
    if '    "pin-elements",' in text:
        return text
    return after(text, '    "delete-group",', "".join(f'    "{k}",\n' for k in ORDER), '    "pin-elements",')


edit(ANY / "🧪️tests/🏙️mutate-model-1-any/🦀️.rs", kinds)
edit(BIM / "Cargo.toml", workspace)
edit(BIM / "📦️packages/🦀️rust/Cargo.toml", manifest("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/"))
edit(BIM / "📦️packages/🦀️rust/📜️script.ts", script)
edit(SCHEMA / "🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml", manifest("../../../../"))
edit(SCHEMA / "🧬️mutations/🦀️.rs", aggregate)
edit(SCHEMA / "🧬️mutations/🦀️.rs", kinds)
edit(ANY / "🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio", binary)
edit(ANY / "🚪️io/📝️text/🧬️mutations/🗣️mutations.grammar.semio", grammar)

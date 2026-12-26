"""✏️ Puts the call of `declare_item_edits` back around the builder chain of every norm editor of a tree: apply.py <tree> [--check]."""
import pathlib, re, sys

tree = pathlib.Path(sys.argv[1])
check = "--check" in sys.argv
changed, held = [], []
for path in sorted((tree / "✏️s/🔌️plugins/📕️norm/🗿️artifacts").glob("*/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs")):
    text = path.read_text()
    name = str(path).split("🗿️artifacts/")[1].split("/")[0]
    start = text.index("pub fn create_")
    end = text.index("\n}\n", start)
    body = text[start:end]
    if "declare_item_edits(" in body:
        held.append(name)
        continue
    assert all(f'"{verb}"' in body for verb in ("setField", "insertItem", "removeItem", "applyRemedy")), name
    closing = body.rindex("\n        .build_definition()") if "\n        .build_definition()" in body else body.rindex(".build_definition()")
    opening = [found for found in re.finditer(r"\n    (?!let |//|[}\).\s])", body) if found.start() < closing]
    assert opening and body.count(".build_definition()") == 1, name
    at = opening[-1].end()
    assert body[at:].startswith(("builder", "handcrafted", "workspace", "standard", "semio_", "blocks")), (name, body[at:at + 60])
    body = body[:at] + "semio_s_plugin_norm_app_surface::declare_item_edits(" + body[at:closing] + ")" + body[closing:]
    changed.append(name)
    if not check:
        path.write_text(text[:start] + body + text[end:])
print(("would change " if check else "changed ") + str(len(changed)), " ".join(changed))
print("already there", len(held))

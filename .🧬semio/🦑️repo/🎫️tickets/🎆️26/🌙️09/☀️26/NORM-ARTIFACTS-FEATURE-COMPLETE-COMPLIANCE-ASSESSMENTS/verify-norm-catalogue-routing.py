"""Verify the hosted catalogue routers against the end-to-end route roster."""

import json
import sys
from pathlib import Path

from tree_sitter import Language, Parser
import tree_sitter_rust

root = Path("✏️s/🔌️plugins/📕️norm")
roster = json.loads((root / "🧪️tests/🛣️browser-routes/🧫️fixtures/🔣️.json").read_text())
parser = Parser(Language(tree_sitter_rust.language()))
errors = []


def descend(node, kind):
    if node.type == kind:
        yield node
    for child in node.named_children:
        yield from descend(child, kind)


def value(node):
    return node.text.decode("utf8")


def parsed(path):
    tree = parser.parse(path.read_bytes())
    if tree.root_node.has_error:
        errors.append(f"{path}: Rust syntax error")
    return tree.root_node


def signatures(tree):
    return {
        value(fn.child_by_field_name("name")): len(fn.child_by_field_name("parameters").named_children)
        for fn in descend(tree, "function_item")
    }


def calls(tree):
    for call in descend(tree, "call_expression"):
        name = value(call.child_by_field_name("function")).split("::<", 1)[0]
        args = [value(arg) for arg in call.child_by_field_name("arguments").named_children
                if arg.type not in ("line_comment", "block_comment")]
        yield call.start_point.row + 1, name, args


def arity(label, expected, args):
    if len(args) != expected:
        errors.append(f"{label}: expected {expected} arguments, received {len(args)}")


shared = root / "📇️registry/🧬️contract/🖥️app-surface/📚️catalogue-and-inspection/🦀️.rs"
shared_signatures = signatures(parsed(shared))
ids = {r["id"] for r in roster["routes"]}
seen = set()
for editor in (root / "🗿️artifacts").glob("*/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"):
    family = next(code for code in ids if editor.parts[4].endswith(code))
    if family in sys.argv[1:]:
        continue
    seen.add(family)
    panel = editor / "📌️panels/📚️catalogue"
    panel_tree = parsed(panel / "🦀️.rs")
    panel_signatures = signatures(panel_tree)
    case_render = False
    for line, name, args in calls(panel_tree):
        function = name.rsplit("::", 1)[-1]
        if function in ("render_catalogue", "render_catalogue_with_case_browser"):
            arity(f"{family} panel:{line} {function}", shared_signatures[function], args)
        if function == "render_catalogue_with_case_browser":
            case_render = True
    trace = json.loads((editor.parent / "🧭️spec-trace/🔣️.json").read_text())
    if not case_render and any(row["realisation"]["kind"] == "design-case" for row in trace["items"]):
        errors.append(f"{family}: the source trace names design cases without a case-aware catalogue")
    count = 0
    for line, name, args in calls(parsed(editor / "🦀️.rs")):
        if name.startswith("catalogue_panel::") and name.rsplit("::", 1)[-1].startswith("render"):
            count += 1
            label = f"{family} hosted:{line} {name}"
            arity(label, panel_signatures[name.rsplit("::", 1)[-1]], args)
            if not any("CatalogueAssessment" in arg and "host.report()" in arg and "live.settled" in arg for arg in args):
                errors.append(f"{label}: hosted catalogue omits the current assessment")
    if count != 1:
        errors.append(f"{family}: expected one hosted catalogue dispatch, found {count}")
    for source in (panel / "🧪️tests").rglob("*.rs"):
        for line, name, args in calls(parsed(source)):
            if name in panel_signatures and name.startswith("render"):
                arity(f"{family} unit:{line} {name}", panel_signatures[name], args)

if seen != ids - set(sys.argv[1:]):
    errors.append(f"Hosted catalogue roster mismatch: {sorted(seen ^ ids)}")
if errors:
    raise SystemExit("\n".join(errors))
print(f"{len(seen)} hosted catalogue routes match their native signatures and forward the current assessment")

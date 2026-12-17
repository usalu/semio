#!/usr/bin/env python3
"""🔎 Check recorded Play release source seams without running the build."""
import json
import pathlib
import re
import sys
import tomllib

root = pathlib.Path(sys.argv[1]).resolve()
checks = {}

def read(path):
    try:
        return (root / path).read_text(encoding="utf-8")
    except (OSError, UnicodeError):
        return ""

def check(name, value):
    checks[name] = bool(value)

osroot = "🧰️framework/🛍️products/💻️os/🔨️modules/"
owner = read(osroot + "🏪️store/🧵️canonical-edit/🧳️source/🦀️.rs")
check("canonical_widened_demand", len(re.findall(r"\bfn\s+widened_demand\s*\(", owner)) >= 2)
puzzle = read("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs")
factory = re.search(r"\bJSON_FACTORY\s*:\s*OwnedSerializerFactory\s*=\s*OwnedSerializerFactory\s*\{([^}]*)\}", puzzle, re.S)
check("puzzle_serializer", factory and re.fullmatch(r"\s*demand\s*,\s*admit\s*,?\s*", factory.group(1)))
profile = read("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json")
try:
    profile_ok = json.loads(profile).get("owners", {}).get("🌎️hub/🧩️compositions/🪵️sourcing/Cargo.toml") == "runtime"
except (ValueError, AttributeError):
    profile_ok = False
check("sourcing_profile", profile_ok)
paged = read(osroot + "🔌️plugin/🗃️document/🗄️document-archive-load/📥️paged-parent.rs")
guard = read(osroot + "🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs")
check("flow_paged_parent", bool(re.search(r"fn\s+new\s*\([^)]*require_current_document\s*:\s*bool", paged, re.S)) and "parent.require_current_document && history.doc_id != current.id" in guard)
draw = read("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs")
draw_rows = re.findall(r"pub\s+const\s+(\w+)_FACTORY\s*:\s*OwnedSerializerFactory\s*=\s*OwnedSerializerFactory\s*\{([^}]*)\}", draw)
check("draw_serializers", len(draw_rows) == 7 and all(re.fullmatch(r"\s*demand\s*:\s*\w+\s*,\s*admit\s*:\s*\w+\s*,?\s*", body) for _, body in draw_rows))
matcher_root = "🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema/"
matcher, walk, drive = (read(matcher_root + name) for name in ("🦀️.rs", "🧭walk.rs", "🎛️drive.rs"))
check("matcher_metadata", "metadata:Option<(NativeSchemaKeyMetadata,drive::Settlement)>" in matcher and "metadata:None" in matcher and "self.metadata.is_none()" in matcher and "&self.metadata" in walk and "Settlement::Post" in drive and "Settlement::Release" in drive)
bus = read("🧰️framework/🔨️modules/🎯️action-bus/🦀️.rs")
check("action_bus", "BoundedOneShot" in bus and bool(re.search(r"fn\s+execution_contract_of\s*\(", bus)))
semio = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/"
backend, store = read(semio + "🔌️backend/🟦️.ts"), read(semio + "🗄️store/🟦️.ts")
receipt_used = bool(re.search(r"\b(?:requireSemioActionReceiptRequestV1|actionReceipt)\s*\(", backend))
check("receipt_store", bool(backend) and (not receipt_used or bool(re.search(r"export\s+(?:async\s+)?function\s+requireSemioActionReceiptRequestV1\b", store) and re.search(r"\b(?:async\s+)?actionReceipt\s*\(", store))))
try:
    hub = tomllib.loads(read("🌎️hub/Cargo.toml"))
    fem = tomllib.loads(read("🌎️hub/🧩️compositions/🏗️fem/📦️packages/🦀️rust/Cargo.toml"))
    editor_path = (root / "🌎️hub" / hub["workspace"]["dependencies"]["semio-s-artifact-fem-2d-editor"]["path"] / "Cargo.toml").resolve()
    editor = tomllib.loads(editor_path.read_text(encoding="utf-8"))
    check("fem_editor_excludes_teaching", "semio-s-artifact-fem-2d-editor" in fem["dependencies"] and editor["package"]["name"] == "semio-s-artifact-fem-2d-editor" and all("teaching-proctor-domain" not in editor.get(section, {}) for section in ("dependencies", "dev-dependencies", "build-dependencies")))
except (OSError, KeyError, TypeError, ValueError):
    check("fem_editor_excludes_teaching", False)
print(json.dumps({"root":str(root), "checks":checks}, ensure_ascii=False, indent=2))
sys.exit(0 if all(checks.values()) else 1)

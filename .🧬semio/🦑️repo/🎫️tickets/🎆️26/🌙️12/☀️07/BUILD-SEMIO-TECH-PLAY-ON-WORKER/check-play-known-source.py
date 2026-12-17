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
job = osroot + "🔌️plugin/📜️declaration/👷️job/"
ownership = read(job + "🧱️ownership/🦀️.rs")
op_binary = read(job + "🎮️command/🧬️op-binary/🦀️.rs")
projection = read(job + "📸️projection/🦀️.rs")
try:
    ownership_manifest = tomllib.loads(read(job + "🧱️ownership/📦️packages/🦀️rust/Cargo.toml"))
    projection_manifest = tomllib.loads(read(job + "📸️projection/📦️packages/🦀️rust/Cargo.toml"))
except ValueError:
    ownership_manifest, projection_manifest = {}, {}
check("flow_decl_job_ownership", "pub mod original_op_binary_command;" in ownership
      and "super::original_action_command::" in op_binary
      and "semio_framework_replication::OpBinary" in op_binary
      and "semio-framework-replication" in ownership_manifest.get("dependencies", {})
      and "semio_plugin_decl_projection as projection" in read(job + "🦀️.rs")
      and "semio_plugin_original_job_ownership::ArtifactReservedJob" in projection
      and "semio-plugin-original-job-ownership" in projection_manifest.get("dependencies", {}))
draw = read("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs")
draw_rows = re.findall(r"pub\s+const\s+(\w+)_FACTORY\s*:\s*OwnedSerializerFactory\s*=\s*OwnedSerializerFactory\s*\{([^}]*)\}", draw)
check("draw_serializers", len(draw_rows) == 7 and all(re.fullmatch(r"\s*demand\s*:\s*\w+\s*,\s*admit\s*:\s*\w+\s*,?\s*", body) for _, body in draw_rows))
matcher_root = "🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema/"
matcher, walk, drive = (read(matcher_root + name) for name in ("🦀️.rs", "🧭walk.rs", "🎛️drive.rs"))
explicit_settlement = "Settlement::Post" in drive and "Settlement::Release" in drive
funded_settlement = all(marker in drive for marker in ("physical.publish_completion(", "OriginalConstructionAcceptedProof::authenticate(", "self.key_accept_post(", "physical.retire_completion("))
check("matcher_metadata", "metadata:Option<(NativeSchemaKeyMetadata,drive::Settlement)>" in matcher and "metadata:None" in matcher and "self.metadata.is_none()" in matcher and "&self.metadata" in walk and (explicit_settlement or funded_settlement))
bus = read("🧰️framework/🔨️modules/🎯️action-bus/🦀️.rs")
check("action_bus", "BoundedOneShot" in bus and bool(re.search(r"fn\s+execution_contract_of\s*\(", bus)))
semio = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/"
backend, store = read(semio + "🔌️backend/🟦️.ts"), read(semio + "🗄️store/🟦️.ts")
receipt_method = re.search(r"\basync\s+actionReceipt\s*\(", store)
receipt_validator_export = re.search(r"export\s+(?:async\s+)?function\s+requireSemioActionReceiptRequestV1\b", store)
receipt_validator_inside = "validateJsonSchemaSubset(schema.definitions.ActionReceiptRequest," in store
backend_names_validator = "requireSemioActionReceiptRequestV1" in backend
check("receipt_store", bool(backend) and bool(receipt_method) and bool(receipt_validator_export or receipt_validator_inside) and (not backend_names_validator or bool(receipt_validator_export)))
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

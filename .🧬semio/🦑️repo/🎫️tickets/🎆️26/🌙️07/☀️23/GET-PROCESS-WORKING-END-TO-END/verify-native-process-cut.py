import argparse
import hashlib
import json
import re
from pathlib import Path


parser = argparse.ArgumentParser(description="Check previously repaired Process build inputs.")
parser.add_argument("root", type=Path)
parser.add_argument("--sealed", action="store_true")
args = parser.parse_args()
root = args.root
framework = Path("🧰️framework/🔨️modules")
repo = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library")
os_modules = Path("🧰️framework/🛍️products/💻️os/🔨️modules")
hub = Path("🌎️hub/🚀️local-bootstrap/👷️dev-owner")
dev = repo / "🎛️commands/🛠️dev"
snapshot = framework / "🏃️process/🏗️build/📸️checkout-snapshot"
archive = os_modules / "🔌️plugin/🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs"
decoding = framework / "🌱️value/🛬️decode"
retirement = decoding / "♻️retirement/📦️packages/🦀️rust/Cargo.toml"
retirement_name = "semio-framework-value-native-decoding-retirement"
step = framework / "🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/Cargo.toml"
process3d = Path("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.toml")
replication = framework / "📡️replication"

required = {
    archive: ["runtime_diagnostics_enabled() && self.shared().ladder_ref().has_document_archive_trace_owner()"],
    process3d: ["[workspace.dependencies.process3d_sqlite_recipes]"] + [
        f"[workspace.dependencies.semio-s-artifact-process-process3d-{name}]"
        for name in ("sqlite-cells", "snapshot-converters", "snapshot-sources", "placement-commands", "workpiece-placement")
    ],
    dev / "🌱️birth/🟦️.ts": ["export async function runProcessMatrixSourceArgumentsV1"],
    dev / "📸️matrix-source/🟦️.ts": ["export async function withFreshProcessMatrixArgumentsV1", "export async function readProcessMatrixSourceDigestV1"],
    snapshot / "🟦️.ts": ["export async function observeCheckoutSourceDigestV1", "portableDependencyBindings"],
    snapshot / "🚫️generated-output/🟦️.ts": ["export function generatedOutputDirectoryV1"],
    snapshot / "🧬️schema/🔣️.json": ['"GeneratedDependencyCache"', '"portableDependencyBindings"'],
    hub / "🟦️.ts": ["async withRetainedSession"],
    hub / "📸️child/🟦️.ts": ["withOwnedResidentCommandChannelV1(process.execPath,[entry]"],
    hub / "📸️child/🪪️custody/🔍️runtime/🟦️.ts": ["export async function verifyRetainedProcessRuntimeOverlayV1"],
    replication / "🔗️causal/🦀️.rs": ["pub fn canonical_envelope_actor"],
}
forbidden = {
    archive: "SEMIO_ARCHIVE_GUEST_TRACE",
    replication / "📦️packages/🦀️rust/🦀️.rs": "OriginalErrorCode",
}

locks = [Path(name) for name in ("Cargo.lock", "🌎️hub/Cargo.lock", "✏️s/Cargo.lock", "🧰️framework/Cargo.lock")]
split_retirement = (root / retirement).is_file()
if split_retirement:
    required[retirement] = ['path = "🦀️.rs"']
    required[retirement.with_name("🦀️.rs")] = ["pub trait NativePreparedDecodeControl"]
    required[decoding / "📦️packages/🦀️rust/Cargo.toml"] = [f"{retirement_name} = {{ path ="]
    required[decoding / "♻️retirement/🦀️.rs"] = ["use semio_framework_value_native_decoding_retirement::NativePreparedDecodeControl"]
else:
    for path in locks:
        forbidden[path] = retirement_name

errors = []
for path in required.keys() | forbidden.keys():
    if not (root / path).is_file():
        errors.append(f"missing file: {path}")
        continue
    content = (root / path).read_text(encoding="utf-8")
    errors.extend(f"missing {marker!r} in {path}" for marker in required.get(path, ()) if marker not in content)
    if path in forbidden and forbidden[path] in content:
        errors.append(f"reverted {forbidden[path]!r} in {path}")
if split_retirement:
    for path in locks:
        packages = [
            (re.search(r'^name = "([^"]+)"$', block, re.M), re.findall(r'^ "([^"]+)",$', block, re.M))
            for block in (root / path).read_text(encoding="utf-8").split("[[package]]")[1:]
        ]
        owners = [name.group(1) for name, dependencies in packages if name and retirement_name in dependencies]
        dependencies = [deps for name, deps in packages if name and name.group(1) == retirement_name]
        candidates = {
            "semio-framework-value-native-decoding": decoding / "📦️packages/🦀️rust/Cargo.toml",
            "semio-framework-value-native-decoding-loan": decoding / "♻️retirement/🔁️loan/📦️packages/🦀️rust/Cargo.toml",
            "semio-framework-job-context": framework / "🧵️job/⏱️context/📦️packages/🦀️rust/Cargo.toml",
            "semio-framework-job-receiving": framework / "🧵️job/🛬️receiving/📦️packages/🦀️rust/Cargo.toml",
        }
        expected = {"semio-framework-value-native-decoding", "semio-framework-value-native-decoding-loan"}
        workspace = path.parent
        workspace_manifest = (root / workspace / "Cargo.toml").read_text(encoding="utf-8")
        for name in ("semio-framework-job-context", "semio-framework-job-receiving"):
            manifest = candidates[name]
            try:
                member = manifest.parent.relative_to(workspace).as_posix()
            except ValueError:
                continue
            if f'"{member}"' in workspace_manifest and retirement_name in (root / manifest).read_text(encoding="utf-8"):
                expected.add(name)
        if set(owners) != expected or dependencies != [["semio-framework-value-control-physical"]]:
            errors.append(f"retirement trait ownership is inconsistent in {path}")

if args.sealed:
    receipt = json.loads((root / ".snapshot.json").read_text(encoding="utf-8"))
    selection = receipt["selection"]
    if selection.get("portableDependencyBindings") is not True or selection.get("omitGeneratedOutputs") is not True:
        errors.append("sealed receipt lacks expected portable and generated-output selections")
    digest = hashlib.sha256()
    with (root / ".snapshot.rows").open("rb") as rows:
        for row in rows:
            digest.update(row)
    if receipt["digest"] != digest.hexdigest():
        errors.append("sealed row digest differs from receipt")

if errors:
    parser.exit(1, "\n".join(sorted(errors)) + "\n")
print("Previously repaired Process inputs verified" + (f" for {receipt['digest']}" if args.sealed else " in the live workspace"))

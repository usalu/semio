"""🧭 Run sequential managed XLSX browser and ECMA schema replays against a pinned fresh Office core."""
import argparse
from contextlib import contextmanager
import hashlib
import http.client
import json
import os
from pathlib import Path
from runpy import run_path
import shutil
import stat
import signal
import socket
import subprocess
import tempfile
import time

ROOT = Path.cwd()
TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
CORE = ROOT / ".cache/b/p/m/browser/prototype/modules/💼️stdio-office/semio_hub_stdio_office_component.core.wasm"
CONFIG = ROOT / "✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🏗️builder/🌐️vite/🟦️.ts"
BROWSER_PIN = None
OLD = "b891893a99984568db5357bca62ab586c62c7b6f94c8c511a806b1a43bd0b635"
PROFILES = ("strict", "transitional")
PORT = 6274
MARKETPLACE = ROOT / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/🧪️tests/🧫️fixtures/🔒️reuse-marketplaces-strict.xlsx"


XLSX_STANDARD = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets'
XLSX_BASE = f"{XLSX_STANDARD}/🧱️base"
ZIP_ROOT = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip"
ZIP_IO = f"{ZIP_ROOT}/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🚪️io"
STDIO = "🌎️hub/🧩️compositions/🗄️stdio"
OFFICE = f"{STDIO}/🧩️extensions/💼️office"
OFFICE_SOURCES = {
    f"{OFFICE}/🦀️.rs",
    f"{OFFICE}/🧩️component/🦀️.rs",
    *(f"{STDIO}/🗃️apps/{family}/{source}" for family in ("📝️docx", "📽️pptx", "📊️xlsx", "📰️idml") for source in ("🦀️.rs", "🪪️registration/🦀️.rs")),
}
REQUIRED_RETAINED_SOURCES = {
    f"{XLSX_BASE}/✏️editor/🏭️store-preparation/📦️packages/🦀️rust/🦀️.rs",
    f"{XLSX_BASE}/✏️editor/🏭️store-preparation/shared-route.rs",
    f"{XLSX_BASE}/✏️editor/🏭️store-preparation/selection-native.rs",
    f"{XLSX_BASE}/✏️editor/🏭️store-preparation/request-custody.rs",
}
REQUIRED_MANIFESTS = {
    f"{OFFICE}/🧩️component/📦️packages/🦀️rust/Cargo.toml",
    f"{XLSX_BASE}/✏️editor/🏭️store-preparation/📦️packages/🦀️rust/Cargo.toml",
    f"{XLSX_BASE}/🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml",
    f"{XLSX_BASE}/🧬️schema/🧬️mutations/🧳️retained-insert/📦️packages/🦀️rust/Cargo.toml",
    f"{XLSX_BASE}/🧬️schema/🧬️mutations/🧳️retained-store/📦️packages/🦀️rust/Cargo.toml",
    f"{XLSX_BASE}/🧬️schema/🧮️calculation/📦️packages/🦀️rust/Cargo.toml",
}
REQUIRED_SOURCES = {
    *OFFICE_SOURCES,
    f"{ZIP_IO}/🔍️inspect-decode-and-sniff/🦀️.rs",
    f"{ZIP_IO}/🧮️byte-primitives-and-text/🦀️.rs",
    f"{ZIP_IO}/📮️encode/🦀️.rs",
    f"{XLSX_BASE}/🚪️io/📥️import/🔁️controlled/🦀️.rs",
    '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🦀️.rs',
    '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🌿️patch-view/🦀️.rs',
    '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪞️identity/🦀️.rs',
    '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🦀️.rs',
    '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🦀️.rs',
    f"{XLSX_BASE}/🧬️schema/🔺️diff/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/💡️inferences/🧭️cell-address/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/💡️inferences/🧭️cell-address/🔤️shared-string-index/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/💡️inferences/🧭️cell-address/🔤️shared-string-table/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/💡️inferences/🧭️cell-address/🧭️worksheet-identity/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/💡️inferences/🌿️xml-edits/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🏗️construction/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🧬️mutations/🧭️canonical-edit/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🧬️mutations/🧳️retained-insert/📦️packages/🦀️rust/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🧬️mutations/🧳️retained-insert/🧵️path-source/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🧬️mutations/🧳️retained-insert/🧵️node-source/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🧬️mutations/🧳️retained-store/shared-cell-route.rs",
    f"{XLSX_BASE}/🧬️schema/🧬️mutations/🔁️restore-shared-formula/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🧬️mutations/🔁️restore-shared-formula/🧬️schema/🔣️.json",
    f"{XLSX_BASE}/🧬️schema/🧬️mutations/🧮️create-array-formula/🧬️schema/🔣️.json",

    f"{XLSX_BASE}/🧬️schema/🧬️mutations/🧮️recalculation/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🧬️mutations/↕️move-sheet/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🧮️calculation/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🧮️calculation/📋️array-calculation/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🧮️calculation/📋️shared-formula/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🗣️vocabulary/🧮️formula/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🗣️vocabulary/🧮️formula/🔎️content/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/💡️inferences/📘️workbook/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🗣️vocabulary/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🗣️vocabulary/🔤️shared-string-reference/🦀️.rs",
    f"{XLSX_BASE}/🧬️schema/🗣️vocabulary/📏️overlap/🦀️.rs",
    f"{XLSX_BASE}/✏️editor/🦀️.rs",
    f"{XLSX_BASE}/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs",
    f"{XLSX_BASE}/✏️editor/📋️clipboard/🦀️.rs",
    f"{XLSX_STANDARD}/🔒️strict/✏️editor/🦀️.rs",
    f"{XLSX_STANDARD}/🌉️transitional/✏️editor/🦀️.rs",
    '✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🪡️list-delta/🦀️.rs',
    '🧰️framework/🛍️products/💻️os/🔨️modules/🪡️list-delta/🦀️.rs',
}


class BrowserExecutionError(RuntimeError):
    """🔌 A browser command failed before the saved workbook checks."""


class CoreDigestMismatch(RuntimeError):
    """🧷 Signal that the shared core can no longer certify either profile."""


def digest(path):
    """🔐 Hash a component without loading its full bytes into memory."""
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def check_core(expected):
    """🔒 Refuse an absent, stale or unexpectedly replaced Office publication."""
    actual = digest(CORE)
    if actual != expected:
        raise CoreDigestMismatch(f"Office core digest mismatch: expected {expected}, found {actual}")
    if BROWSER_PIN is not None:
        try:
            current = digest(BROWSER_PIN[0])
        except OSError as error:
            raise CoreDigestMismatch("Office browser receipt disappeared") from error
        if current != BROWSER_PIN[1]:
            raise CoreDigestMismatch("Office browser receipt changed during replay")


def registered_surfaces(descriptor):
    """🔌 Capture stable app and plugin registration fields across publication."""
    manifest = descriptor["manifest"]
    apps = [(app["id"], app["dialect"], app["role"]) for app in manifest["apps"]]
    return (
        descriptor["packageId"],
        manifest["pluginId"],
        apps,
        manifest["hostedArtifactKinds"],
        manifest["capabilities"],
        descriptor["activationEvents"],
        descriptor["capabilityRequests"],
    )


def require_transpile_binding(core, component_receipt, component, core_sha256):
    """🔗 Verify the prototype browser cores against the published producer receipt."""
    path = core.with_name("🧾️transpile.json")
    if not path.exists():
        return None
    producer = json.loads(path.read_text(encoding="utf-8"))
    observed = producer["transpile"]
    key = observed["key"]
    base = "semio_hub_stdio_office_component"
    canonical = json.dumps(key, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
    sha256 = hashlib.sha256(canonical).hexdigest()
    if (producer["version"] != 1 or producer["profile"] != "prototype" or producer["optimized"] != []
            or producer["componentReceiptSha256"] != digest(component_receipt) or producer["rawComponentSha256"] != component
            or key["stage"] != "transpile" or key["schemaVersion"] != 3 or key["tools"]["base"] != base
            or key["inputs"]["component"] != producer["strippedComponentSha256"] or observed["digest"] != sha256):
        raise RuntimeError("Published Office transpile receipt does not bind the component")
    names = [row["path"] for row in observed["files"]]
    if len(set(names)) != len(names) or any(set(name.split("/")) & {"", ".", ".."} or "\\" in name for name in names):
        raise RuntimeError("Published Office transpile receipt contains invalid file paths")
    rows = {row["path"]: row for row in observed["files"] if row["path"].startswith(f"{base}.core") and row["path"].endswith(".wasm")}
    published = {p.name: p for p in core.parent.glob(f"{base}.core*.wasm")}
    if core.name not in rows or rows.keys() != published.keys():
        raise RuntimeError("Published Office transpile receipt does not cover the browser cores")
    for name, file in published.items():
        artifact_sha256 = core_sha256 if file == core else digest(file)
        if rows[name]["sha256"] != artifact_sha256 or rows[name]["bytes"] != file.stat().st_size:
            raise RuntimeError(f"Published Office transpile receipt disagrees with {name}")
    return sha256


def require_browser_binding(module, receipt_path, component):
    """🧾 Verify the exact final browser files against their producer byte receipt."""
    def regular(path):
        info = path.lstat()
        if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
            raise RuntimeError(f"Browser receipt requires a physical regular file: {path}")
        return info

    def fingerprint(info):
        return (info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns)

    def sha(value):
        return isinstance(value, str) and len(value) == 64 and not set(value) - set("0123456789abcdef")

    try:
        before = regular(receipt_path)
        if before.st_size > 16 * 1024 * 1024:
            raise RuntimeError("Browser receipt exceeds its bounded extent")
        raw = receipt_path.read_bytes()
        if fingerprint(before) != fingerprint(regular(receipt_path)):
            raise RuntimeError("Browser receipt changed while reading")
        receipt = json.loads(raw)
        identity = receipt["identity"]
        expected = {"owner": f"{OFFICE}/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser", "plugin": "stdio-office", "package": "semio-hub-stdio-office-component", "profile": "prototype", "sourceTreeDigest": component["sourceTreeDigest"], "provenanceSha256": component["provenanceSha256"]}
        if (set(receipt) != {"version", "identity", "files"} or type(receipt["version"]) is not int or receipt["version"] != 1
                or not isinstance(identity, dict) or set(identity) != {*expected, "sourceCutDigest"}
                or any(identity[key] != value for key, value in expected.items())
                or not sha(identity["sourceTreeDigest"]) or not sha(identity["provenanceSha256"])
                or (identity["sourceCutDigest"] is not None and not sha(identity["sourceCutDigest"]))):
            raise RuntimeError("Browser receipt identity differs from Office component")
        rows = receipt["files"]
        if not isinstance(rows, list) or not 1 <= len(rows) <= 16384:
            raise RuntimeError("Browser receipt has no bounded file roster")
        files = {}
        for row in rows:
            if not isinstance(row, dict) or set(row) != {"path", "bytes", "sha256"}:
                raise RuntimeError("Browser receipt has an invalid file row")
            name = row["path"]
            if (not isinstance(name, str) or not 1 <= len(name) <= 256 or name.startswith("/")
                    or set(name.split("/")) & {"", ".", ".."} or any(c in name for c in ":\\")
                    or type(row["bytes"]) is not int or row["bytes"] < 0 or not sha(row["sha256"]) or name in files):
                raise RuntimeError("Browser receipt has an invalid file row")
            files[name] = row
        if list(files) != sorted(files, key=lambda name: name.encode()):
            raise RuntimeError("Browser receipt file roster is not canonical")
        if not stat.S_ISDIR(module.lstat().st_mode):
            raise RuntimeError("Browser module is not a physical directory")
        observed = set()
        for directory, directories, names in os.walk(module, followlinks=False):
            for name in directories:
                if not stat.S_ISDIR((Path(directory) / name).lstat().st_mode):
                    raise RuntimeError("Browser module contains a non-directory")
            for name in names:
                path = Path(directory) / name
                relative = path.relative_to(module).as_posix()
                if relative == ".semio-artifact.json":
                    continue
                if relative not in files:
                    raise RuntimeError(f"Browser module has an unreceipted file: {relative}")
                info = regular(path)
                if info.st_size != files[relative]["bytes"] or digest(path) != files[relative]["sha256"] or fingerprint(info) != fingerprint(regular(path)):
                    raise RuntimeError(f"Browser module differs from byte receipt: {relative}")
                observed.add(relative)
        if observed != set(files) or fingerprint(before) != fingerprint(regular(receipt_path)):
            raise RuntimeError("Browser module roster or receipt changed")
        return {"sha256": hashlib.sha256(raw).hexdigest(), "identity": identity, "files": {name: row["sha256"] for name, row in files.items()}}
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise RuntimeError("Office browser byte receipt is absent or invalid") from error


def require_captured_publication(evidence, captured):
    """🔏 Bind a previously verified publication record to the current immutable artifact."""
    key = captured.get("transpile_key_sha256")
    if not isinstance(key, str) or len(key) != 64 or any(c not in "0123456789abcdef" for c in key):
        raise RuntimeError("Captured Office publication has no valid transpile receipt digest")
    if evidence["transpile_key_sha256"] not in (None, key) or captured != {**evidence, "transpile_key_sha256": key}:
        raise RuntimeError("Captured Office publication differs from the current bound artifact and sources")
    return key


def canonical_source_rows(rows):
    """🔢 Validate repository-relative source rows before hashing their canonical order."""
    if not isinstance(rows, list) or not rows:
        raise RuntimeError("Published Office inventory requires canonical source rows")
    seen = set()
    for row in rows:
        if not isinstance(row, list) or len(row) != 2:
            raise RuntimeError("Published Office inventory requires canonical source rows")
        path, digest = row
        if (
            not isinstance(path, str) or set(path.split("/")) & {"", ".", ".."}
            or any(character in ":\\" or ord(character) < 32 or ord(character) == 127 for character in path)
            or path in seen
            or (digest is not None and (not isinstance(digest, str) or len(digest) != 64 or set(digest) - set("0123456789abcdef")))
        ):
            raise RuntimeError("Published Office inventory requires canonical source rows")
        seen.add(path)
    if rows != sorted(rows, key=lambda row: f"{row[0]}\0{row[1] or ''}".encode("utf-8")):
        raise RuntimeError("Published Office inventory requires canonical source rows")
    return rows


def publication_evidence(captured=None, *, source_root=None):
    """🧾 Compare the published Office source receipt with XLSX source files at the requested root."""
    source_root = ROOT if source_root is None else source_root
    component_receipt = CORE.with_name("🧾️receipt.json")
    receipt = json.loads(component_receipt.read_text(encoding="utf-8"))
    sources = json.loads(CORE.with_name("🧾️sources.json").read_text(encoding="utf-8"))
    expected = {"pluginId": "stdio-office", "packageId": "semio:stdio-office", "profile": "prototype", "target": "wasm32-wasip2"}
    if any(receipt.get(key) != value for key, value in expected.items()):
        raise RuntimeError("Published Office receipt does not identify the prototype browser component")
    if receipt["sourceTreeDigest"] != sources["sourceTreeDigest"]:
        raise RuntimeError("Published Office receipt and source inventory disagree")
    source_rows = sources["rows"]
    ordered_rows = canonical_source_rows(source_rows)
    encoded_rows = json.dumps(ordered_rows, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    if hashlib.sha256(encoded_rows).hexdigest() != sources["sourceTreeDigest"]:
        raise RuntimeError("Published Office source inventory rows disagree with its digest")
    descriptor_sha256 = digest(CORE.with_name("🛂️.descriptor.semio"))
    if receipt.get("semanticDescriptorSha256") != descriptor_sha256:
        raise RuntimeError("Published Office descriptor digest disagrees with its receipt")
    published = json.loads(CORE.with_name("🔣️.json").read_text(encoding="utf-8"))
    committed = json.loads((source_root / OFFICE / "🧩️component/🔣️.json").read_text(encoding="utf-8"))
    if registered_surfaces(published) != registered_surfaces(committed):
        raise RuntimeError("Published Office registered surfaces disagree with the committed descriptor")
    cargo_inputs = {"Cargo.toml", "Cargo.lock", "rust-toolchain", "rust-toolchain.toml", "config", "config.toml"}
    rows = {
        path: value for path, value in source_rows
        if value is None or path.rsplit("/", 1)[-1] in cargo_inputs or path in REQUIRED_SOURCES or path in REQUIRED_RETAINED_SOURCES
        or path.endswith((".rs", ".toml", ".lock", ".json", ".wit")) and ("/📕️xlsx/" in path or path.startswith(f"{ZIP_ROOT}/"))
    }
    if not rows:
        raise RuntimeError("Published Office source inventory omits XLSX")
    changed = []
    omitted = sorted(path for path in REQUIRED_SOURCES if rows.get(path) is None)
    missing = []
    for path, recorded in rows.items():
        source = source_root / path
        if recorded is None:
            try:
                source.lstat()
            except FileNotFoundError:
                continue
            except OSError:
                pass
            changed.append(path)
        elif not source.is_file():
            missing.append(path)
        elif digest(source) != recorded:
            changed.append(path)
    browser = require_browser_binding(CORE.parent, CORE.parent.parent / ".r" / CORE.parent.name / "receipt.json", receipt)
    core_sha256 = browser["files"].get(CORE.name)
    if core_sha256 is None:
        raise RuntimeError("Browser receipt omits the Office core")
    transpile_key = require_transpile_binding(CORE, component_receipt, receipt["wasmSha256"], core_sha256)
    evidence = {
        "core_sha256": core_sha256,
        "browser_receipt_sha256": browser["sha256"],
        "browser_receipt_identity": browser["identity"],
        "browser_bridge_sha256": browser["files"].get("🌉️bridge.js"),
        "browser_component_js_sha256": browser["files"].get("semio_hub_stdio_office_component.js"),
        "component_sha256": receipt["wasmSha256"],
        "transpile_key_sha256": transpile_key,
        "descriptor_sha256": descriptor_sha256,
        "registered_apps": len(published["manifest"]["apps"]),
        "source_tree_sha256": sources["sourceTreeDigest"],
        "xlsx_rust_sources": sum("/📕️xlsx/" in path and path.endswith(".rs") for path in rows),
        "zip_rust_sources": sum(path.startswith(f"{ZIP_ROOT}/") and path.endswith(".rs") for path in rows),
        "xlsx_and_zip_build_inputs": sum(not path.endswith(".rs") and ("/📕️xlsx/" in path or path.startswith(f"{ZIP_ROOT}/")) for path in rows),
        "office_assembly_sources": len(OFFICE_SOURCES & rows.keys()),
        "required_omissions": omitted,
        "required_manifest_omissions": sorted(path for path in REQUIRED_MANIFESTS if rows.get(path) is None),
        "required_retained_omissions": sorted(path for path in REQUIRED_RETAINED_SOURCES if rows.get(path) is None),
        "changed": changed,
        "missing": missing,
    }
    if not evidence["browser_bridge_sha256"] or not evidence["browser_component_js_sha256"]:
        raise RuntimeError("Office browser receipt omits its JavaScript bridge or component")
    if transpile_key is None:
        if captured is None:
            raise RuntimeError("Published Office core has no matching repository transpile receipt")
        evidence["transpile_key_sha256"] = require_captured_publication(evidence, captured)
    elif captured is not None:
        require_captured_publication(evidence, captured)
    return evidence


def require_publication(evidence, sealed_source_tree=None, *, match_checkout=False):
    """🔏 Verify live freshness or an explicitly named sealed source tree."""
    if evidence["core_sha256"] == OLD or evidence["missing"] or evidence["required_omissions"]:
        raise SystemExit("Published Office core does not cover the current XLSX source")
    if sealed_source_tree is not None:
        if evidence["source_tree_sha256"] != sealed_source_tree:
            raise SystemExit("Published Office receipt does not identify the requested sealed source tree")
    if evidence["required_manifest_omissions"] and not match_checkout:
        raise SystemExit("Published Office receipt omits required Cargo manifests")
    if evidence["required_retained_omissions"] and not match_checkout:
        raise SystemExit("Published Office receipt omits required retained Store sources")
    if evidence["changed"]:
        if match_checkout:
            raise SystemExit("Published Office core differs from the requested sealed checkout")
        if sealed_source_tree is None:
            raise SystemExit("Published Office core does not cover the current XLSX source")


def managed(memory, *command, shared_grant=False):
    """🛂 Use the already admitted replay budget or request capacity for this command."""
    arguments = list(map(str, command))
    if shared_grant:
        return arguments
    return ["repo", "capacity", "run", f"--memory={memory}", "--lang=en", "--", *arguments]


def bun(*arguments):
    """🧰 Resolve Bun through the repository tool registry within an existing grant."""
    return ["repo", "tools", "exec", "--light", "bun", "--", *map(str, arguments)]


def python(*arguments):
    """🐍 Resolve the independent XML checks through the repository tool registry."""
    return ["repo", "tools", "exec", "--light", "python3", "--", *map(str, arguments)]


def schema(*arguments):
    """🧬 Run the verified ticket-local schema validator through the repository tool registry."""
    return python(*arguments)


def owned_process_group():
    """🎛️ Keep the managed command and its browser children independently cancellable."""
    if os.name == "nt":
        return {"creationflags": subprocess.CREATE_NEW_PROCESS_GROUP}
    return {"start_new_session": True}


def run(command, log, env=None):
    """📋 Run one bounded command and retain its output in the ticket."""
    with log.open("w", encoding="utf-8") as output:
        with subprocess.Popen(command, cwd=ROOT, env=env, stdout=output, stderr=subprocess.STDOUT, **owned_process_group()) as process:
            try:
                status = process.wait(timeout=1800)
            except (subprocess.TimeoutExpired, KeyboardInterrupt):
                terminate(process)
                raise
    if status:
        raise RuntimeError(f"Command failed ({status}): {log}")


def terminate(process):
    """🛑 Stop only the owned process group launched by this run."""
    if os.name == "nt":
        if process.poll() is not None:
            return
        try:
            process.send_signal(signal.CTRL_BREAK_EVENT)
            process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
        except ProcessLookupError:
            pass
        return
    try:
        os.killpg(process.pid, signal.SIGINT)
        try:
            process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            pass
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    process.wait()


def ready(process):
    """🚦 Wait for the admitted host to serve its application page successfully."""
    deadline = time.monotonic() + 1800
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"Host exited before readiness: {process.returncode}")
        connection = http.client.HTTPConnection("127.0.0.1", PORT, timeout=1)
        try:
            connection.request("GET", "/")
            with connection.getresponse() as response:
                if response.status == 200:
                    return
        except (OSError, http.client.HTTPException):
            pass
        finally:
            connection.close()
        time.sleep(1)
    raise TimeoutError("Host did not serve its application page within 30 minutes")


SPAN_CASES = {"sheet-span": "local-sheet-span", "sheet-span-unicode": "unicode-sheet-qualifiers"}
WHOLE_CASES = ("whole-column", "whole-row")


def selected_cases(profile, marketplace, escaped_text, phonetic, clear_shared_formula_master, array_formula, array_clipboard, sheet_removal, sheet_span, cut_cells, named_ranges=False):
    """🗂️ Select the workbook fixtures shared by input validation and browser replay."""
    cases = [("pool", GENERATED / f"schema-{profile}-pool.xlsx")]
    if escaped_text:
        cases.append(("escaped-text", GENERATED / f"schema-{profile}-cdata-text.xlsx"))
        cases.append(("escaped-shared-text", GENERATED / f"schema-{profile}-pool.xlsx"))
    if phonetic:
        cases.append(("phonetic", GENERATED / f"schema-{profile}-rich-phonetic.xlsx"))
    if clear_shared_formula_master:
        cases.append(("clear-shared-formula-master", GENERATED / f"schema-{profile}-shared-formula.xlsx"))
        cases.append(("clear-implicit-shared-formula-master", GENERATED / f"schema-{profile}-shared-formula-implicit.xlsx"))
    if array_formula:
        cases.extend((name, GENERATED / f"array-formula-{profile}.xlsx") for name in ("array-formula", "array-fallback"))
        cases.append(("array-create", GENERATED / f"array-create-{profile}.xlsx"))
    if array_clipboard:
        cases.append(("array-clipboard", GENERATED / f"array-formula-{profile}.xlsx"))
    if cut_cells:
        cases.extend((f"cut-{case}", GENERATED / f"cut-{case}-{profile}.xlsx") for case in ("positive", "signed"))
    if sheet_removal:
        cases.append(("sheet-removal", GENERATED / f"sheet-removal-{profile}-before.xlsx"))
    if sheet_span:
        cases.extend((name, GENERATED / f"{name}-{profile}-before.xlsx") for name in (*SPAN_CASES, "sheet-span-move", *WHOLE_CASES))
    if named_ranges:
        cases.append(("named-ranges", GENERATED / f"named-ranges-{profile}-before.xlsx"))
    if profile == "strict" and marketplace:
        cases.append(("marketplace", MARKETPLACE))
    return cases


def snapshot_inputs(profile, cases, attempt):
    """📥 Keep each distinct fixture beside the run that validates and opens it."""
    directory = attempt / f"{profile}-inputs"
    directory.mkdir()
    copies = {}
    for name, source in cases:
        if source in copies:
            continue
        target = directory / source.name
        if name.startswith("cut-"):
            run(python(TICKET / "xlsx-cut-witness.py", "prepare", profile, name[4:], "before", target),
                attempt / f"{profile}-{name}-input.log")
        elif name == "named-ranges":
            run(python(TICKET / "xlsx-named-range-browser-witness.py", "prepare", profile, "before", target),
                attempt / f"{profile}-named-ranges-input.log")
            run(python(TICKET / "xlsx-named-range-browser-witness.py", "check", profile, "before", target),
                attempt / f"{profile}-named-ranges-input-cells.log")
        elif name == "sheet-removal":
            run(python(TICKET / "xlsx-sheet-removal-browser-witness.py", "prepare", profile, "before", target),
                attempt / f"{profile}-sheet-removal-input.log")
        elif name in SPAN_CASES:
            run(python(TICKET / "xlsx-sheet-removal-browser-witness.py", "prepare-span", profile, "before", target, "--span-case", SPAN_CASES[name]),
                attempt / f"{profile}-{name}-input.log")
        elif name == "sheet-span-move":
            run(python(TICKET / "xlsx-sheet-removal-browser-witness.py", "prepare-move", profile, "before", target),
                attempt / f"{profile}-sheet-span-move-input.log")
        elif name in WHOLE_CASES:
            run(python(TICKET / "xlsx-sheet-removal-browser-witness.py", "prepare-whole", profile, "before", target, "--whole-case", name),
                attempt / f"{profile}-{name}-input.log")
        else:
            with source.open("rb") as incoming, target.open("xb") as retained:
                shutil.copyfileobj(incoming, retained)
        copies[source] = target
    return [(name, copies[source]) for name, source in cases]


def validate_inputs(profile, cases, attempt):
    """📐 Verify the exact selected fixtures against their ECMA profile."""
    audit = TICKET / "audit-xlsx-ecma-schema.py"
    sources = list(dict.fromkeys(source for _, source in cases))
    for source in sources:
        if not source.is_file():
            raise FileNotFoundError(source)
    run(schema(audit, "--profile", profile, *sources), attempt / f"{profile}-input-schema.log")
    return audit


def replay_case(profile, expected, name, source, saved, env, attempt, audit, *, shared_grant=False):
    """📄 Verify one workbook journey, saved package and cell oracle."""
    context_keys = {"XLSX_REPLAY_PROFILE", "XLSX_REPLAY_CORE_SHA256", "XLSX_REPLAY_URL"}
    case_env = {
        key: value for key, value in env.items()
        if key in context_keys or not key.upper().startswith("XLSX_REPLAY_")
    }
    case_env.update(XLSX_REPLAY_INPUT=str(source), XLSX_REPLAY_OUTPUT=str(saved))
    if name == "escaped-text":
        case_env.update(XLSX_REPLAY_INITIAL="_x0041_", XLSX_REPLAY_VALUE="  _x000D_  ")
    if name == "escaped-shared-text":
        case_env.update(XLSX_REPLAY_CELL_LABEL="E1", XLSX_REPLAY_INITIAL="  Pool  ", XLSX_REPLAY_VALUE="  _x000D_  ")
    if name == "phonetic":
        case_env.update(XLSX_REPLAY_INITIAL="東京", XLSX_REPLAY_VALUE="Tokyo")
    if name == "named-ranges":
        case_env.update(XLSX_REPLAY_INITIAL="2", XLSX_REPLAY_SHEET="Inputs", XLSX_REPLAY_CELL_LABEL="A1", XLSX_REPLAY_VALUE="4")
    if name in SPAN_CASES:
        witness = run_path(str(TICKET / "xlsx-sheet-removal-browser-witness.py"))
        sheets, formula, _ = witness["span_fixture"](SPAN_CASES[name])
        case_env.update(XLSX_REPLAY_INITIAL="0", XLSX_REPLAY_SHEET=sheets[0]["name"], XLSX_REPLAY_VALUE=formula)
    elif name in WHOLE_CASES:
        witness = run_path(str(TICKET / "xlsx-sheet-removal-browser-witness.py"))
        sheets, cell, formula, _ = witness["whole_fixture"](name)
        case_env.update(XLSX_REPLAY_INITIAL="0", XLSX_REPLAY_SHEET=sheets[0][0], XLSX_REPLAY_CELL_LABEL=cell, XLSX_REPLAY_VALUE=formula)
    formula_history = name in {"clear-shared-formula-master", "clear-implicit-shared-formula-master"}
    history_check = "--restored-shared-formula-master" if formula_history else "--restored-shared-text" if name == "escaped-shared-text" else None
    sheet_removal = name == "sheet-removal"
    sheet_move = name == "sheet-span-move"
    if sheet_removal:
        case_env["XLSX_REPLAY_REMOVE_SHEET"] = "1"
    if sheet_move:
        case_env["XLSX_REPLAY_MOVE_SHEET"] = "1"
    undo_saved = None
    before_undo = None
    if history_check or sheet_removal or sheet_move:
        undo_saved = saved.with_name(f"{saved.stem}-undo.xlsx")
        before_undo = saved.with_name(f"{saved.stem}-before-undo.xlsx")
        case_env.update(XLSX_REPLAY_UNDO_PATH=str(undo_saved), XLSX_REPLAY_BEFORE_UNDO_PATH=str(before_undo))
    if formula_history:
        case_env.update(XLSX_REPLAY_INITIAL="=C1+1", XLSX_REPLAY_VALUE="", XLSX_REPLAY_DEPENDENT="=D1+1")
    if name in {"array-formula", "array-fallback", "array-create"}:
        expression = "TRANSPOSE(A2:A4)" if name == "array-fallback" else "A2:A4*3"
        case_env.update(XLSX_REPLAY_CELL_LABEL="B2 array formula B2:B4", XLSX_REPLAY_VALUE=f"={expression}", XLSX_REPLAY_SENTINEL="=A2:A4*4")
        if name == "array-create":
            case_env.update(XLSX_REPLAY_INITIAL="", XLSX_REPLAY_CREATE_ARRAY="1")
        else:
            case_env.update(XLSX_REPLAY_INITIAL="=A2:A4*2", XLSX_REPLAY_GUARDED_CELL="B3")
    if name == "array-clipboard":
        case_env.update(XLSX_REPLAY_PASTE_ARRAY="1", XLSX_REPLAY_CELL_LABEL="B6 array formula B6:B8", XLSX_REPLAY_INITIAL="=A2:A4*2", XLSX_REPLAY_VALUE="=A6:A8*2", XLSX_REPLAY_SENTINEL="=A6:A8*3")
    if name.startswith("cut-"):
        case_env.update(XLSX_REPLAY_CUT_CASE=name[4:], XLSX_REPLAY_CUT_PATH=str(saved.with_name(f"{saved.stem}-cut.xlsx")))
    browser = managed(1536, *bun(TICKET / "xlsx-strict-journey.ts"), shared_grant=shared_grant)
    try:
        run(browser, attempt / f"{profile}-{name}-browser.log", case_env)
    except (RuntimeError, subprocess.TimeoutExpired) as error:
        raise BrowserExecutionError(str(error)) from error
    check_core(expected)
    run(schema(audit, "--profile", profile, saved), attempt / f"{profile}-{name}-saved-schema.log")
    if undo_saved is not None:
        run(schema(audit, "--profile", profile, undo_saved), attempt / f"{profile}-{name}-undo-schema.log")
        run(schema(audit, "--profile", profile, before_undo), attempt / f"{profile}-{name}-before-undo-schema.log")
    if history_check:
        run(python(TICKET / "xlsx-strict-oracle.py", "--profile", profile, history_check, source, undo_saved), attempt / f"{profile}-{name}-undo-cells.log")
    if name.startswith("cut-"):
        cut_saved = saved.with_name(f"{saved.stem}-cut.xlsx")
        run(schema(audit, "--profile", profile, cut_saved), attempt / f"{profile}-{name}-cut-schema.log")
        run(python(TICKET / "xlsx-cut-witness.py", "check", profile, name[4:], "before", source), attempt / f"{profile}-{name}-input-cells.log")
        run(python(TICKET / "xlsx-cut-witness.py", "check", profile, name[4:], "cut", cut_saved), attempt / f"{profile}-{name}-cut-cells.log")
        run(python(TICKET / "xlsx-cut-witness.py", "check", profile, name[4:], "after", saved), attempt / f"{profile}-{name}-cells.log")
        check_core(expected)
        return
    if sheet_removal or sheet_move:
        witness = TICKET / "xlsx-sheet-removal-browser-witness.py"
        check = "check-move" if sheet_move else "check"
        run(python(witness, check, profile, "before", undo_saved), attempt / f"{profile}-{name}-undo-package.log")
        run(python(witness, check, profile, "after", before_undo), attempt / f"{profile}-{name}-before-undo-package.log")
        run(python(witness, check, profile, "after", saved, "--redo-baseline", before_undo), attempt / f"{profile}-{name}-redo-package.log")
        check_core(expected)
        return
    if name == "named-ranges":
        run(python(TICKET / "xlsx-named-range-browser-witness.py", "check", profile, "after", saved), attempt / f"{profile}-named-ranges-package.log")
        check_core(expected)
        return
    if name in SPAN_CASES:
        witness = TICKET / "xlsx-sheet-removal-browser-witness.py"
        run(python(witness, "check-span", profile, "after", saved, "--span-case", SPAN_CASES[name]), attempt / f"{profile}-{name}-package.log")
        check_core(expected)
        return
    if name in WHOLE_CASES:
        witness = TICKET / "xlsx-sheet-removal-browser-witness.py"
        run(python(witness, "check-whole", profile, "after", saved, "--whole-case", name), attempt / f"{profile}-{name}-package.log")
        check_core(expected)
        return
    oracle_args = [f"--{name}"] if name in {"escaped-text", "escaped-shared-text", "phonetic"} else []
    if formula_history:
        oracle_args.append("--clear-shared-formula-master")
    if before_undo is not None:
        oracle_args.extend(("--before-undo", str(before_undo)))
    oracle = "xlsx-strict-oracle.py"
    if name in {"array-formula", "array-fallback", "array-create"}:
        oracle = "audit-xlsx-array-browser-output.py"
        policy = "invalidated" if name == "array-fallback" else "recalculated"
        oracle_args = ["--formula", expression, "--cache-policy", policy]
        if name == "array-create":
            oracle_args.append("--creation")
    if name == "array-clipboard":
        oracle = "audit-xlsx-array-browser-output.py"
        oracle_args = ["--clipboard"]
    run(python(TICKET / oracle, "--profile", profile, *oracle_args, source, saved), attempt / f"{profile}-{name}-cells.log")
    check_core(expected)


def replay_cases(profile, expected, cases, outputs, start_host, replay):
    """🧪 Run the cases with one recovery from a confirmed host exit."""
    host = start_host()
    recovered = False
    failed = []

    def recover_host(name):
        nonlocal host, recovered
        status = host.poll()
        if status is None:
            return False
        if recovered:
            raise RuntimeError(f"Replay host exited again with status {status} during {profile}/{name}")
        check_core(expected)
        print(f"RECOVER {profile}/{name}: replay host exited with status {status}", flush=True)
        recovered = True
        host = start_host()
        return True

    for (name, source), saved in zip(cases, outputs, strict=True):
        check_core(expected)
        recover_host(name)
        for retry in (False, True):
            try:
                replay(name, source, saved, retry)
            except CoreDigestMismatch:
                raise
            except Exception as error:
                if isinstance(error, BrowserExecutionError) and recover_host(name):
                    print(f"INTERRUPTED {profile}/{name}: {error}", flush=True)
                    continue
                failed.append(name)
                print(f"FAIL {profile}/{name}: {error}", flush=True)
            else:
                print(f"PASS {profile}/{name}", flush=True)
            break
    if failed:
        raise RuntimeError(f"Failed {profile} cases: {', '.join(failed)}")


@contextmanager
def replay_storage_link(data, alias):
    """🔗 Retain ticket-owned data behind a short, platform-native directory link."""
    alias.parent.mkdir(parents=True, exist_ok=True)
    windows = os.name == "nt"
    if windows:
        junction = 'import { symlinkSync } from "node:fs"; const [target, link] = process.argv.slice(-2); symlinkSync(target, link, "junction");'
        subprocess.run(bun("-e", junction, "--", data, alias), check=True)
    else:
        alias.symlink_to(data, target_is_directory=True)
    try:
        yield alias
    finally:
        if windows:
            alias.rmdir()
        else:
            alias.unlink()


def execute(profile, expected, cases, *, attempt, shared_grant=False):
    """📗 Activate, serve, exercise, validate and release one workbook profile."""
    variant = f"stdio-xlsx-{profile}"
    cases = snapshot_inputs(profile, cases, attempt)
    outputs = [attempt / f"{profile}-{name}-saved.xlsx" for name, _ in cases]
    data = attempt / f"{profile}-data"
    env = dict(os.environ, XLSX_REPLAY_PROFILE=profile, XLSX_REPLAY_CORE_SHA256=expected, XLSX_REPLAY_BRIDGE_SHA256=BROWSER_PIN[2], XLSX_REPLAY_COMPONENT_JS_SHA256=BROWSER_PIN[3], XLSX_REPLAY_URL=f"http://127.0.0.1:{PORT}/")
    check_core(expected)
    audit = validate_inputs(profile, cases, attempt)
    run(managed(256, *bun(TICKET / "xlsx-strict-activate.ts"), shared_grant=shared_grant), attempt / f"{profile}-activation.log", env)
    check_core(expected)
    command = managed(512, *bun(ROOT / "node_modules/vite/bin/vite.js", "--mode", "prototype", "--config", CONFIG, "--configLoader", "native", "--host", "127.0.0.1", "--port", PORT, "--strictPort"), shared_grant=shared_grant)
    alias = ROOT / ".cache" / f"xlsx-replay-{os.getpid()}"
    data.mkdir()
    try:
        with replay_storage_link(data, alias) as storage_path:
            host_env = dict(env, SEMIO_PLUGIN=variant, SEMIO_RENDERER="react", SEMIO_BUILD_MODE="prototype", SEMIO_BRAND="", VITE_SEMIO_PLUGIN=variant, VITE_SEMIO_RENDERER="react", VITE_SEMIO_APP_ID="", S_OS_PORT=str(PORT), S_LOCAL_ONLY="1", S_HUB_URL="", SEMIO_VITE_HMR="0", S_DATA_DIR=str(storage_path), SEMIO_VITE_CACHE_DIRECTORY=str(ROOT / ".cache/b/p/m/vite/state" / f"{variant}-react-prototype-{PORT}"))
            with (attempt / f"{profile}-host.log").open("w", encoding="utf-8") as host_log:
                host = None

                def start_host():
                    nonlocal host
                    deadline = time.monotonic()
                    if host is not None:
                        terminate(host)
                        host = None
                        deadline = time.monotonic() + 5
                    while True:
                        try:
                            with socket.create_connection(("127.0.0.1", PORT), timeout=1):
                                if time.monotonic() >= deadline:
                                    raise RuntimeError(f"Port {PORT} already in use before starting the {profile} host")
                        except ConnectionRefusedError:
                            break
                        time.sleep(0.1)
                    host = subprocess.Popen(command, cwd=ROOT, env=host_env, stdout=host_log, stderr=subprocess.STDOUT, **owned_process_group())

                    ready(host)
                    check_core(expected)
                    return host

                def replay(name, source, saved, retry):
                    destination = attempt / "retry" if retry else attempt
                    destination.mkdir(exist_ok=True)
                    replay_case(profile, expected, name, source, destination / saved.name, env, destination, audit, shared_grant=shared_grant)

                try:
                    replay_cases(profile, expected, cases, outputs, start_host, replay)
                finally:
                    if host is not None:
                        terminate(host)

    finally:
        shutil.rmtree(data)
    print(f"PASS {profile}: browser, ECMA XML schemas and independent cell comparison", flush=True)


def main():
    """🚀 Require an explicitly pinned replacement before running either fixed gate."""
    global BROWSER_PIN
    BROWSER_PIN = None
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--core-sha256", help="Fresh published Office core SHA-256")
    parser.add_argument("--profile", choices=PROFILES, action="append", help="Replay only the selected profiles")
    parser.add_argument("--case", action="append", help="Replay only the named cases for the selected profiles")
    parser.add_argument("--dry-run", action="store_true", help="Show the ordered plan without starting jobs")
    parser.add_argument("--inputs-only", action="store_true", help="Validate the selected input packages without starting the browser")
    parser.add_argument("--publication-check", action="store_true", help="Report whether the published Office core covers the current XLSX Rust sources")
    parser.add_argument("--sealed-source-tree", help="Replay only this exact published source tree and record any live source drift")
    parser.add_argument("--sealed-source-root", type=Path, help="Verify publication against this captured checkout before checking or replaying it")
    parser.add_argument("--captured-publication", type=Path, help="Reuse a previously verified publication record for diagnostic replay after stage cache retirement")
    parser.add_argument("--shared-capacity", action="store_true", help=argparse.SUPPRESS)
    parser.add_argument("--all-cases", action="store_true", help="Replay every case in the selected profiles")
    parser.add_argument("--strict-marketplace", action="store_true", help="Also replay the tracked Strict marketplace fixture using the same host")
    parser.add_argument("--escaped-text", action="store_true", help="Also replay each profile's escaped-text witness using the same host")
    parser.add_argument("--phonetic", action="store_true", help="Also replay each profile's rich phonetic witness using the same host")
    parser.add_argument("--clear-shared-formula-master", action="store_true", help="Also clear, undo and redo a shared formula master while preserving its dependent in each profile")
    parser.add_argument("--array-formula", action="store_true", help="Also replay array creation, partial refusal, and whole formula replacement in each profile")
    parser.add_argument("--array-clipboard", action="store_true", help="Also copy and paste a complete native array in each profile")
    parser.add_argument("--cut-cells", action="store_true", help="Also cut and paste occupied cells in each profile")
    parser.add_argument("--sheet-removal", action="store_true", help="Also remove a worksheet with a scoped name and replay undo and redo")
    parser.add_argument("--sheet-span", action="store_true", help="Also replay sheet spans, whole columns and whole rows and verify their saved caches")
    parser.add_argument("--named-ranges", action="store_true", help="Also replay named range recalculation after an input edit")
    args = parser.parse_args()
    if args.sealed_source_root is not None:
        if not args.sealed_source_tree or args.dry_run or args.inputs_only:
            parser.error("--sealed-source-root requires a sealed source tree for publication checking or browser replay")
        if not (args.sealed_source_root / OFFICE / "🧩️component/🔣️.json").is_file():
            parser.error("--sealed-source-root must identify a checkout containing the Office descriptor")
    if args.shared_capacity and not os.environ.get("SEMIO_HOST_CAPACITY_GRANT"):
        parser.error("Shared replay capacity requires the outer repository capacity grant")
    profiles = tuple(dict.fromkeys(args.profile or PROFILES))
    include = (args.strict_marketplace, args.escaped_text, args.phonetic, args.clear_shared_formula_master, args.array_formula, args.array_clipboard, args.sheet_removal, args.sheet_span, args.cut_cells, args.named_ranges)
    cases_by_profile = {profile: selected_cases(profile, *((True,) * len(include) if args.case or args.all_cases else include)) for profile in profiles}
    if args.case:
        requested = set(args.case)
        available = {name for cases in cases_by_profile.values() for name, _ in cases}
        if missing := requested - available:
            parser.error(f"Unavailable cases for selected profiles: {', '.join(sorted(missing))}")
        cases_by_profile = {profile: [(name, source) for name, source in cases if name in requested] for profile, cases in cases_by_profile.items()}
        for profile, cases in cases_by_profile.items():
            if not cases:
                parser.error(f"No requested cases belong to {profile}; select a matching profile")
    if args.dry_run:
        selections = {profile: [name for name, _ in cases] for profile, cases in cases_by_profile.items()}
        plan = {"profiles": profiles, "selections": selections, "steps": ["input schema"]}
        if not args.inputs_only:
            plan.update(steps=["verify fresh core", *plan["steps"], "activate", "start managed host", "managed browser edit/save/reopen", "saved schema", "cell comparison", "stop host and clean workspace data"], browser_memory_mb=1536, host_memory_mb=512)
        print(json.dumps(plan, indent=2))
        return
    if args.publication_check:
        evidence = publication_evidence(source_root=args.sealed_source_root or ROOT)
        print(json.dumps(evidence, ensure_ascii=False, indent=2))
        require_publication(evidence, args.sealed_source_tree, match_checkout=args.sealed_source_root is not None)
        return
    if args.inputs_only:
        GENERATED.mkdir(parents=True, exist_ok=True)
        attempt = Path(tempfile.mkdtemp(prefix="input-", dir=GENERATED))
        print(f"XLSX input schema evidence: {attempt}", flush=True)
        run(python(TICKET / "xlsx_schema_runtime.py", "--setup"), attempt / "schema-dependency.log")
        for profile, cases in cases_by_profile.items():
            validate_inputs(profile, snapshot_inputs(profile, cases, attempt), attempt)
            print(f"PASS {profile}: {len(cases)} fixture selections", flush=True)
        return
    expected = args.core_sha256 or ""
    if len(expected) != 64 or any(c not in "0123456789abcdef" for c in expected) or expected == OLD:
        parser.error("--core-sha256 must name a fresh lowercase SHA-256 distinct from the known pre-fix core")
    GENERATED.mkdir(parents=True, exist_ok=True)
    check_core(expected)
    attempt = Path(tempfile.mkdtemp(prefix="x-", dir=GENERATED))
    print(f"XLSX replay evidence: {attempt}", flush=True)
    run(python(TICKET / "xlsx_schema_runtime.py", "--setup"), attempt / "schema-dependency.log")
    captured = json.loads(args.captured_publication.read_text(encoding="utf-8")) if args.captured_publication else None
    evidence = publication_evidence(captured, source_root=args.sealed_source_root)
    if captured is not None:
        print(f"Diagnostic replay uses captured publication receipt {evidence['transpile_key_sha256']}.", flush=True)
    (attempt / "office-publication.json").write_text(json.dumps(evidence, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    BROWSER_PIN = (CORE.parent.parent / ".r" / CORE.parent.name / "receipt.json", evidence["browser_receipt_sha256"], evidence["browser_bridge_sha256"], evidence["browser_component_js_sha256"])
    if evidence["core_sha256"] != expected:
        raise CoreDigestMismatch(f"Office publication evidence names {evidence['core_sha256']}, expected {expected}")
    require_publication(evidence, args.sealed_source_tree, match_checkout=args.sealed_source_root is not None)
    if args.sealed_source_root is not None:
        print(f"Verified published Office sources in captured checkout {args.sealed_source_root}.", flush=True)
        if evidence["required_manifest_omissions"]:
            print("Captured Office receipt lacks mandatory Cargo manifest coverage for live acceptance.", flush=True)
        if evidence["required_retained_omissions"]:
            print("Captured Office receipt lacks mandatory retained Store source coverage for live acceptance.", flush=True)
    elif args.sealed_source_tree is not None:
        print(f"Sealed Office source {args.sealed_source_tree}. Recorded live drift: {len(evidence['changed'])} XLSX file(s).", flush=True)
    check_core(expected)
    failures = []
    for profile, cases in cases_by_profile.items():
        try:
            execute(profile, expected, cases, attempt=attempt, shared_grant=args.shared_capacity)
        except CoreDigestMismatch:
            raise
        except Exception as error:
            failures.append(profile)
            print(f"FAIL {profile}: {error}", flush=True)
    final_browser = require_browser_binding(CORE.parent, BROWSER_PIN[0], json.loads(CORE.with_name("🧾️receipt.json").read_text(encoding="utf-8")))
    if final_browser["sha256"] != BROWSER_PIN[1] or final_browser["identity"] != evidence["browser_receipt_identity"]:
        raise CoreDigestMismatch("Office browser publication changed during replay")
    if failures:
        raise SystemExit(f"XLSX replay failed for {', '.join(failures)}")


class ReplayInterrupted(KeyboardInterrupt):
    """🛑 Carry the interrupt past per-case failure handling."""

    def __init__(self, number):
        self.number = number
        super().__init__(number)


@contextmanager
def replay_interrupts():
    """🧹 Unwind replay owners on the first interrupt and let their cleanup finish."""
    stopping = False

    def stop(number, _frame):
        nonlocal stopping
        if not stopping:
            stopping = True
            raise ReplayInterrupted(number)

    handled = (signal.SIGINT, signal.SIGTERM)
    previous = {number: signal.getsignal(number) for number in handled}
    for number in handled:
        signal.signal(number, stop)
    try:
        yield
    finally:
        for number, handler in previous.items():
            signal.signal(number, handler)


if __name__ == "__main__":
    try:
        with replay_interrupts():
            main()
    except ReplayInterrupted as error:
        raise SystemExit(128 + error.number) from None

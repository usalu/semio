"""Verify the live MCP receipt decoder with authenticated Rust artifacts."""

from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


ticket = Path(__file__).parent.resolve()
compiler, sdk, capsule = [Path(argument).resolve(strict=True) for argument in sys.argv[1:]]
files = capsule / "files"
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
links = []
for name in ("serde", "serde_json", "semio_framework_schema_validator"):
    archive, = files.glob(f"lib{name}-*.rlib")
    for path in (archive, archive.with_suffix(".rmeta")):
        with path.open("rb") as stream:
            assert not path.is_symlink() and file_digest(stream, "sha256").hexdigest() == roster[path.name]
        links.append(f"--extern={name}={path}")

modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules").resolve(strict=True)
runner = modules / "🔌️mcp/🔨️build-runner"
engine = modules / "📚️library/🏗️build/🔧️tools/🐙️semio/🧬️schema/🔣️.json"
fixture = json.loads((runner / "action-receipt.json").read_bytes())


def no_duplicate_members(pairs):
    value = {}
    for name, child in pairs:
        if name in value:
            raise ValueError(f"duplicate object member {name}")
        value[name] = child
    return value


cases = []
for case in fixture["reports"]:
    value = case.get("replace", fixture["report"].copy())
    if "set" in case:
        value.update(case["set"])
    if "remove" in case:
        del value[case["remove"]]
    raw = case.get("raw", json.dumps(value, ensure_ascii=False, separators=(",", ":")))
    try:
        decoded = json.loads(raw, object_pairs_hook=no_duplicate_members)
    except ValueError:
        decoded = None
    cases.append(dict(name=case["name"], bytes=len(raw.encode("utf-8")), limit=case.get("limit", 4096),
                      decoded=decoded, accepted=case["accepted"]))

with tempfile.TemporaryDirectory(prefix="receipt-wire-", dir=ticket / "🗑️generated") as temporary:
    scratch = Path(temporary)
    wrapper = scratch / "law.rs"
    wrapper.write_text("".join(
        "#[path = " + json.dumps(str(runner / f"{module}.rs"), ensure_ascii=False) + f"] mod {module};\n"
        for module in ("action_receipt", "structured_result", "result_preview")), encoding="utf-8")
    output = scratch / "law"
    oracle = scratch / "oracle.json"
    oracle.write_text(json.dumps(dict(request=fixture["request"], cases=cases)), encoding="utf-8")
    environment = dict(os.environ, SDKROOT=str(sdk), TMPDIR=temporary, TMP=temporary, TEMP=temporary)
    target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    linker = target_lib.parent / "bin/rust-lld"
    subprocess.run([compiler, "--edition=2021", "--test", wrapper, "-o", output,
                    f"-Ldependency={files}", *links, "-Zunstable-options", "-Clinker-flavor=darwin-lld",
                    f"-Clinker={linker}"], check=True, env=environment)
    subprocess.run([output], check=True, env=environment)
    subprocess.run(["node", ticket / "mcp-action-receipt-wire-oracle.cjs", engine, oracle],
                   check=True, env=environment)

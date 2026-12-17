"""🔎 Compare source-cut contracts with the raw bytes in the selected native repo."""

import hashlib
import json
import sys
import tomllib
from pathlib import Path


FRAMEWORK = Path("🧰️framework")
REPO_BUILD = FRAMEWORK / "🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
PROCESS = FRAMEWORK / "🔨️modules/🏃️process"
ADMISSION = PROCESS / "📦️artifacts/🏗️native-build/🎟️admission"
CONTRACTS = {
    "Cargo request": REPO_BUILD / "⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json",
    "Dependencies": REPO_BUILD / "🧬️schema/📥️dependencies.json",
    "Capacity ledger": PROCESS / "🏗️build/🌡️host-capacity/🧬️schema/🔣️.json",
    "Build policy": REPO_BUILD / "🔣️policy.json",
    "Tool registry": PROCESS / "🧰️tools/🔣️.json",
}


def without_annotations(value):
    if isinstance(value, list):
        return [without_annotations(item) for item in value]
    if isinstance(value, dict):
        return {
            key: without_annotations(item)
            for key, item in value.items()
            if key not in {"description", "title", "$comment"} or not isinstance(item, str)
        }
    return value


def scheduler_contract(cut):
    definitions = json.loads((cut / ADMISSION / "🧬️schema/🔣️.json").read_bytes())["definitions"]
    names = definitions["WireProtocolV1"]["const"]
    canonical = json.dumps(
        without_annotations({name: definitions[name] for name in names}),
        ensure_ascii=False,
        separators=(",", ":"),
        sort_keys=True,
        allow_nan=False,
    )
    digest = hashlib.sha256(canonical.encode()).hexdigest()
    with (cut / ADMISSION / "📦️packages/🦀️rust/Cargo.toml").open("rb") as stream:
        declared = tomllib.load(stream)["package"]["metadata"]["semio"]["admission"]["protocol"]
    return digest, declared


def audit(cut, executable, installer_cut):
    binary = executable.read_bytes()
    compatible = True
    for label, relative_path in CONTRACTS.items():
        schema = (cut / relative_path).read_bytes()
        embedded = schema in binary
        result = f"{label} {hashlib.sha256(schema).hexdigest()} embedded={embedded}"
        compatible = compatible and embedded
        if installer_cut is not None:
            installer_matches = schema == (installer_cut / relative_path).read_bytes()
            compatible = compatible and installer_matches
            result += f" installer_matches={installer_matches}"
        print(result)
    digest, declared = scheduler_contract(cut)
    print(f"Scheduler wire {digest} declared={declared} matches={digest == declared}")
    return compatible and digest == declared


if __name__ == "__main__":
    source, repo_binary, *installer = map(Path, sys.argv[1:])
    raise SystemExit(0 if audit(source, repo_binary, installer[0] if installer else None) else 1)

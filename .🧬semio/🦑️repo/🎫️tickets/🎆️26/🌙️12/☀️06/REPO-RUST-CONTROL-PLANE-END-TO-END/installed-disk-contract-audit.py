"""Compare the active native release's embedded disk contract with the live checkout."""

import json
import mmap
import os
from pathlib import Path
import time

installed = Path.home() / ".local/share/semio/repo"
selection = json.loads((installed / "current.json").read_bytes())
executable = installed / "g" / selection["generation"] / "repo"
build = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build")
paths = {
    "watermark_policy": build / "🌡️host-capacity/🧹️disk-watermark/🔣️.json",
    "watermark_schema": build / "🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json",
    "cas_schema": build / "🗄️cas/🧬️schema/🔣️.json",
    "cas_volume": build / "🗄️cas/🧊️volume/🧬️schema/🔣️.json",
}


def different(left, right, prefix=""):
    if type(left) is not type(right):
        return [prefix]
    if isinstance(left, dict):
        return [
            item
            for key in sorted(left.keys() | right.keys())
            for item in (different(left[key], right[key], prefix + "/" + key)
                         if key in left and key in right else [prefix + "/" + key])
        ]
    return [] if left == right else [prefix]


print("installed", selection["generation"], selection["mode"])
ledger = os.environ.get("SEMIO_HOST_CAPACITY_DIRECTORY")
state_path = (Path(ledger) if ledger else Path.home() / "Library/Caches/semio/host-capacity") / "warden/disk-watermark.json"
try:
    state = json.loads(state_path.read_bytes())
    print("publication", "configured" if ledger else "default", "age_ms", int(time.time() * 1000) - state["atMs"])
except (OSError, ValueError, KeyError):
    state = None


def report_shape(label, value, schema):
    required = set(schema.get("required", []))
    missing = sorted(required - value.keys())
    unknown = sorted(value.keys() - schema.get("properties", {}).keys()) if schema.get("additionalProperties") is False else []
    print(label, json.dumps({"missing": missing, "unknown": unknown}, ensure_ascii=False))


with executable.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as image:
    for role, path in paths.items():
        authored = path.read_bytes()
        if image.find(authored) >= 0:
            print(role, "exact")
            continue
        wanted = json.loads(authored)
        if "title" in wanted:
            anchor = json.dumps(wanted["title"], ensure_ascii=False).encode()
            hit = image.find(anchor)
            start = image.rfind(b"{", max(0, hit - 1024), hit) if hit >= 0 else -1
        else:
            start = image.find(b'{\n  "version": 1,\n  "alignBytes": ')
        candidates = []
        end = image.find(b"\n}", start, start + 524288) if start >= 0 else -1
        if end >= 0:
            try:
                candidates.append(json.loads(image[start:end + 2]))
            except ValueError:
                pass
        if len(candidates) == 1:
            compiled = candidates[0]
            print(role, "changed", json.dumps(different(compiled, wanted)[:20], ensure_ascii=False))
            if role == "watermark_schema" and state is not None:
                report_shape("installed_state_shape", state, compiled["$defs"]["State"])
                report_shape("authored_state_shape", state, wanted["$defs"]["State"])
        else:
            print(role, "embedded document unavailable")

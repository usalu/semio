"""📊️ Aggregate worker CPU profiles by phase and exact runtime Wasm script."""
import argparse
from collections import Counter
import gzip
from hashlib import sha256
import json
from pathlib import Path
import re

INDEX = re.compile(r'^\$?wasm-function\[(\d+)\]$')


def costs(record, limit):
    """🧮️ Count sampled self time and unique inclusive time within each matching call stack."""
    results = []
    for window in record["windows"]:
        for captured in window["profiles"]:
            profile = captured["profile"]
            nodes = {node["id"]: node for node in profile["nodes"]}
            parent = {}
            for node in nodes.values():
                for child in node.get("children", []):
                    if child in parent:
                        raise ValueError(f"multiple parents at node {child}")
                    parent[child] = node["id"]
            frames = {}
            for node in nodes.values():
                frame = node["callFrame"]
                name = INDEX.fullmatch(frame["functionName"])
                if name and frame["url"].startswith("wasm://"):
                    frames[node["id"]] = (frame["url"], frame["scriptId"], int(name[1]))
            exclusive, inclusive = Counter(), Counter()
            elapsed = 0
            for sample, micros in zip(profile["samples"], profile["timeDeltas"], strict=True):
                if micros < 0:
                    raise ValueError("negative sample duration")
                elapsed += micros
                if sample in frames:
                    exclusive[frames[sample]] += micros
                stack = set()
                visited = set()
                while sample is not None:
                    if sample not in nodes or sample in visited:
                        raise ValueError("invalid profile sample tree")
                    if sample in frames:
                        stack.add(frames[sample])
                    visited.add(sample)
                    sample = parent.get(sample)
                for key in stack:
                    inclusive[key] += micros
            scripts = {}
            for url, script, index in inclusive:
                scripts.setdefault((url, script), []).append({
                    "index": index,
                    "exclusiveMicros": exclusive[url, script, index],
                    "inclusiveMicros": inclusive[url, script, index],
                })
            identities = {(entry["url"], entry["scriptId"]): entry for entry in captured.get("scripts", [])}
            for (url, script), rows in scripts.items():
                identity = identities.get((url, script), {})
                results.append({
                    "phase": window["phase"], "target": captured["target"], "worker": captured["url"],
                    "script": script, "url": url, "sampledMicros": elapsed,
                    "scriptSha256": identity.get("hash"), "scriptLength": identity.get("length"),
                    "functions": sorted(rows, key=lambda row: (-row["exclusiveMicros"], -row["inclusiveMicros"], row["index"]))[:limit],
                })
    return results


def select_core(scripts, served):
    """🔗️ Keeps only runtime scripts attested against the served, decompressed Wasm core."""
    digest = sha256()
    size = 0
    with gzip.open(served, "rb") as source:
        for chunk in iter(lambda: source.read(256 * 1024), b""):
            digest.update(chunk)
            size += len(chunk)
    identity = digest.hexdigest()
    matches = [script for script in scripts if str(script["scriptSha256"]).lower() == identity and script["scriptLength"] == size]
    if not matches:
        raise ValueError("no sampled Wasm script matches the exact served core")
    return matches


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", type=Path)
    parser.add_argument("--limit", type=int, default=20)
    parser.add_argument("--served-core", type=Path)
    args = parser.parse_args()
    if args.limit < 1:
        parser.error("--limit must be positive")
    data = json.loads(args.profile.read_text(encoding="utf-8"))
    scripts = costs(data, args.limit)
    if args.served_core is not None:
        scripts = select_core(scripts, args.served_core)
    print(json.dumps({"scripts": scripts, "captureFailures": data["failures"]}, indent=2))


if __name__ == "__main__":
    main()

"""🔎 Observe physical unit-cache retention separately from exact broker outcomes."""
import argparse
from collections import Counter, defaultdict
from hashlib import sha256
import json
from pathlib import Path
import re
import time

KEY = re.compile(r"[a-f0-9]{64}\Z")
LANE = re.compile(r"[pq][a-f0-9]{6}\Z")
RESULTS = {"hit", "remote-hit", "miss"}
DIAGNOSTICS = {"incomplete", "remote-skip", "remote-miss", "publish-skip", "broker-unreachable"}


def events(root, lane):
    if not LANE.fullmatch(lane):
        raise ValueError("Bounded lane identity required")
    image = (root / "x" / (lane + ".jsonl")).read_bytes()
    rows = []
    for line in image.splitlines():
        try:
            row = json.loads(line)
        except json.JSONDecodeError:
            continue
        if row.get("lane") == lane and isinstance(row.get("key"), str) and KEY.fullmatch(row["key"]):
            rows.append(row)
    return rows, sha256(image).hexdigest()


def inspect(root, cas_objects, key):
    directory = root / "e" / key[:2] / key
    try:
        candidates = sorted((item for item in directory.iterdir() if item.suffix == ".json"), reverse=True)[:8]
    except FileNotFoundError:
        return "entry-absent"
    except OSError:
        return "entry-unreadable"
    if not candidates:
        return "entry-absent"
    parsed = 0
    for candidate in candidates:
        try:
            row = json.loads(candidate.read_bytes())
            assert row["key"] == key and row["version"] == 1
            shas = [item["sha256"] for item in row["outputs"]]
            shas.extend(row[field] for field in ("stdout", "stderr") if row.get(field) is not None)
            assert all(KEY.fullmatch(value) for value in shas)
        except (OSError, ValueError, KeyError, TypeError, AssertionError):
            continue
        parsed += 1
        if all((cas_objects / digest[:2] / digest[2:]).is_file() for digest in shas):
            return "objects-present"
    return "retained-entry-object-absent" if parsed else "entry-unreadable"


def index(rows):
    by_key = defaultdict(list)
    for row in rows:
        by_key[row["crate"], row["key"]].append(row)
    return by_key


parser = argparse.ArgumentParser()
parser.add_argument("store", type=Path)
parser.add_argument("cas_objects", type=Path)
parser.add_argument("previous")
parser.add_argument("baseline", type=Path)
parser.add_argument("--current")
options = parser.parse_args()
previous, digest = events(options.store, options.previous)
known = index(row for row in previous if row["kind"] in {"hit", "remote-hit", "publish"})
if options.current is None:
    observations = [{"crate": crate, "key": key, "physical": inspect(options.store, options.cas_objects, key)}
                    for crate, key in sorted(known)]
    options.baseline.write_text(json.dumps({"lane": options.previous, "events": digest, "atMs": int(time.time()*1000),
                                            "observations": observations}, indent=2) + "\n")
    print(json.dumps({"units": len(known), "physical": Counter(row["physical"] for row in observations)}))
else:
    baseline = json.loads(options.baseline.read_bytes())
    if (baseline["lane"], baseline["events"]) != (options.previous, digest):
        raise ValueError("The previous lane no longer matches the physical observation")
    current, current_digest = events(options.store, options.current)
    observed = {(row["crate"], row["key"]): row["physical"] for row in baseline["observations"]}
    result = []
    for (crate, key), rows in index(current).items():
        if (crate, key) not in observed:
            continue
        outcomes = sorted({row["kind"] for row in rows if row["kind"] in RESULTS})
        if not outcomes:
            continue
        diagnostics = [{"kind": row["kind"], "reason": row.get("reason")}
                       for row in rows if row["kind"] in DIAGNOSTICS or
                       (row["kind"] == "miss" and row.get("reason"))]
        result.append({"crate": crate, "key": key, "outcomes": outcomes,
                       "before": observed[crate, key], "diagnostics": diagnostics})
    print(json.dumps({"lane": options.current, "events": current_digest,
                      "counts": Counter((outcome + ":" + row["before"]) for row in result for outcome in row["outcomes"]),
                      "observations": result}, indent=2))

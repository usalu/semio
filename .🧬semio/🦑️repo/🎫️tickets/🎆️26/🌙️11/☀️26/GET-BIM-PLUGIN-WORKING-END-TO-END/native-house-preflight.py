"""🔎 Check current native House prerequisites without starting a build."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

ROOT = Path.cwd()
TICKET = Path(__file__).resolve().parent

def readiness_blocks(marker, now_ms):
    try:
        if marker.is_symlink():
            return True
        encoded = marker.read_bytes()
    except FileNotFoundError:
        return False
    except OSError:
        return True

    try:
        receipt = json.loads(encoded)
        stage, started, pid = receipt["stage"], receipt["startedMs"], receipt["pid"]
        if not re.fullmatch(r"[a-z0-9-]+", stage) or type(started) is not int or started <= 0 or type(pid) is not int or pid <= 0:
            return True
        exit_file = Path(receipt["exitFile"])
        if (not exit_file.is_absolute()
                or exit_file.parent.resolve() != marker.parent.resolve()
                or not re.fullmatch(rf"{stage}-{started}-[1-9][0-9]*\.exit", exit_file.name)
                or exit_file.is_symlink()):
            return True
        result = json.loads(exit_file.read_bytes())
        ended, code, signalled, spawn_failed = (result[key] for key in ("endedMs", "exit", "signal", "spawnFailed"))
        if (type(ended) is not int or not started <= ended <= now_ms
                or code is not None and type(code) is not int
                or signalled is not None and not isinstance(signalled, str)
                or type(spawn_failed) is not bool
                or code is None and not signalled and not spawn_failed):
            return True
        return marker.read_bytes() != encoded
    except (OSError, ValueError, KeyError, TypeError):
        return True

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("generation")
    parser.add_argument("source")
    parser.add_argument("executable_sha256")
    parser.add_argument("projection_run")
    parser.add_argument("projection_nonce")
    args = parser.parse_args()
    expected_digests = (args.generation, args.source, args.executable_sha256, args.projection_nonce)
    if any(not re.fullmatch(r"[a-f0-9]{64}", digest) for digest in expected_digests):
        parser.error("Expected lowercase SHA-256 digests for generation, source and executable.")
    if not re.fullmatch(r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+", args.projection_run):
        parser.error("Expected a repository run ID for the workspace projection.")
    proof = ROOT / ".cache/f/runs" / args.projection_run
    install = Path.home() / ".local/share/semio/repo"
    pointer_file = install / "current.json"
    pointer = pointer_file.read_bytes()
    generation = json.loads(pointer)["generation"]
    exe = install / "g" / args.generation / "repo"
    release = json.loads((exe.parent / "release-source.json").read_bytes())
    pair = json.loads((exe.parent / "pair.json").read_bytes())
    with exe.open("rb") as binary:
        hashed = hashlib.file_digest(binary, "sha256").hexdigest()
    frontend = generation == args.generation and hashed == args.executable_sha256 and release["source"] == args.source and release["binary"] == {"name": "repo", "sha256": hashed, "bytes": exe.stat().st_size} and pair["frontend"] == hashed
    run = json.loads((proof / "run.json").read_bytes())
    lines = (proof / "output.log").read_text().splitlines()
    candidates = []
    for line in lines:
        try: value = json.loads(line)
        except ValueError: continue
        if isinstance(value, dict) and value.get("kind") == "workspace-materializer-child": candidates.append(value)
    child = len(candidates) == 1 and run["state"] == "finished" and run["exitCode"] == 0 and candidates[0].get("version") == 1 and candidates[0].get("nonce") == args.projection_nonce and candidates[0].get("pid", 0) > 0 and candidates[0].get("toolRepo") == str(exe) and candidates[0].get("sourceMaterializer") == str(exe)
    pins = json.loads((TICKET / "bim-native-source-pins-0640.json").read_bytes())
    mismatches = [name for name, digest in pins if not (ROOT / name).is_file() or hashlib.sha256((ROOT / name).read_bytes()).hexdigest() != digest]
    status = json.loads(subprocess.run(["repo", "capacity", "status", "--json"], check=True, capture_output=True, timeout=30).stdout)
    disk, host, evaluation = status["disk"], status["host"], status["evaluation"]
    rust, = [image for image in disk["images"] if image["id"] == "rust"]
    host_free = min(shutil.disk_usage(ROOT).free, disk["volume"]["freeBytes"])
    rust_free = min(shutil.disk_usage(ROOT / ".cache/b/r/m").free, rust["freeBytes"])
    floor_policy_path = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔣️.json"
    floor_policy = json.loads(floor_policy_path.read_bytes())["floor"]
    engage_rule = floor_policy["engageBelow"]
    engaged_below = min(engage_rule["maximumBytes"], max(engage_rule["minimumBytes"], disk["volume"]["totalBytes"] * engage_rule["basisPoints"] // 10000))
    lookahead = disk.get("floor", {}).get("lookaheadBytes")
    lookahead_known = lookahead is not None or host_free >= engaged_below
    floor = disk["thresholds"]["hardBytes"] + (lookahead or 0)
    cold_lane = 17 * 1024**3
    snapshot = 1830783393
    active = [row for key in ("grants", "idleGrants", "waiters") for row in status[key] if row.get("operation") != "interactive-service"]
    ready = ROOT / ".cache/f/ready/running.json"
    checks = {
        "installedFrontend": frontend and pointer_file.read_bytes() == pointer,
        "workspaceChildProjection": child,
        "liveSourcePins": len(pins) == 32 and not mismatches,
        "memory": evaluation["headroomMegabytes"] >= 2048 and evaluation["reachableMegabytes"] >= 2048,
        "pressure": host["pressure"] == "normal" and host["swapOutMegabytesPerSecond"] == 0 and not status.get("warden", {}).get("hold", False),
        "reportedDiskFloors": lookahead_known and disk["level"] != "hard" and rust["level"] != "hard" and host_free >= floor and rust_free >= rust["hardBytes"],
        "noCompetingManagedWork": not active and not readiness_blocks(ready, time.time_ns() // 1_000_000),
    }
    print(json.dumps({"eligible": all(checks.values()), "checks": checks, "generation": generation, "pinMismatches": mismatches, "hostFreeBytes": host_free, "hostHardPlusLookaheadBytes": floor if lookahead_known else None, "lookaheadEngagedBelowBytes": engaged_below, "historicalSnapshotBytes": snapshot, "historicalColdLaneBytes": cold_lane, "advisoryColdEnvelopeFits": host_free >= floor + snapshot + cold_lane and rust_free >= rust["hardBytes"] + cold_lane, "rustFreeBytes": rust_free, "rustHardBytes": rust["hardBytes"], "headroomMiB": evaluation["headroomMegabytes"], "managedWork": [{key: row.get(key) for key in ("pid", "label", "operation")} for row in active]}, ensure_ascii=False))
    return 0 if all(checks.values()) else 3

if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
        print(json.dumps({"eligible": False, "error": str(error)}))
        sys.exit(2)

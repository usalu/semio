"""📏 Measure a source-bound optimized resident executable against the qualified graph document."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

from release_subject import identify

ticket = Path(__file__).resolve().parent
routes = ticket / "🗑️generated/routes"
parser = argparse.ArgumentParser(description=__doc__)
for name in ("binary", "build_log", "capture"):
    parser.add_argument(name, type=Path)
parser.add_argument("--baseline-release", type=Path)
parser.add_argument("--baseline-measurement", type=Path)
args = parser.parse_args()
if bool(args.baseline_release) != bool(args.baseline_measurement):
    parser.error("A published baseline requires its frozen executable and prior measurement")
binary, build_log, capture = args.binary, args.build_log, args.capture
subject = identify(binary)
source = json.loads(capture.read_bytes())
if subject["sourceDigest"] != source["rowsSha256"]:
    raise ValueError("Published release differs from the registered source")
checkout = Path(source.get("physicalSource",str(Path.cwd()/".cache/s"/source["cut"]))).resolve(strict=True)
if json.loads((checkout/".snapshot.json").read_bytes())["digest"] != source["rowsSha256"]:
    raise ValueError("Physical release checkout differs from the source receipt")
manifest_path=checkout/"🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml"
with build_log.open() as stream:
    if "run" in source and not stream.readline().startswith("Run " + source["run"] + ":"):
        raise ValueError("Build log has a different registered run")
    optimized = []
    for line in stream:
        if not line.startswith('{"reason":"compiler-artifact"'):
            continue
        row = json.loads(line)
        manifest = Path(row["manifest_path"])
        if (row["target"]["name"] == "repo" and row["target"]["kind"] == ["bin"]
                and row["executable"] and row["profile"]["opt_level"] != "0"
                and manifest.resolve() == manifest_path.resolve()):
            optimized.append(row)
if len(optimized) != 1:
    raise ValueError("Expected one optimized repo compiler artifact from the captured checkout")
if "producer" in source:
    with Path(optimized[0]["executable"]).open("rb") as stream:
        if hashlib.file_digest(stream,"sha256").hexdigest() != subject["binaryDigest"]:
            raise ValueError("Compiled executable differs from the frozen publication")
baseline_profile = "development"
if args.baseline_release:
    previous = json.loads(args.baseline_measurement.read_bytes())
    verified = identify(args.baseline_release)
    if previous["subject"] != verified or not verified["receiptDigest"] or previous["source"]["rowsSha256"] != verified["sourceDigest"]:
        raise ValueError("Baseline executable and source receipt differ from the prior measurement")
    if previous["profile"] != optimized[0]["profile"] or previous["profile"]["opt_level"] == "0":
        raise ValueError("Published comparisons require identical optimized compiler profiles")
    baseline = {"binary": str(args.baseline_release), "sha256": verified["binaryDigest"]}
    baseline_profile = previous["profile"]
else:
    baseline = json.loads((routes / "resident-endpoint-index.json").read_bytes())
with Path(baseline["binary"]).open("rb") as stream:
    if hashlib.file_digest(stream, "sha256").hexdigest() != baseline["sha256"]:
        raise ValueError("Reference worker changed")
raw = routes / "resident-inputs-physical-slice.json"
with raw.open("rb") as stream:
    if hashlib.file_digest(stream, "sha256").hexdigest() != "ffdc6cee4031d418cbbb50f1c24052e689d75fe4b23e8941bab1798254ed937e":
        raise ValueError("Captured graph slice changed")
result = subprocess.run([sys.executable, ticket / "compare-resident-input-worker.py",
                         raw, baseline["binary"], binary, "--rounds", "4",
                         "--expected-document-sha256", "c733d52b2d8ebaf473b8a8ea9222023151f3837aea5aa74e20a7eb0987ed3398"],
                        capture_output=True, text=True, check=True)
if identify(binary) != subject:
    raise ValueError("Release changed during measurement")
measurement = json.loads(result.stdout.splitlines()[-1])
if args.baseline_release:
    if identify(args.baseline_release) != verified or any(
        previous["measurement"][field] != measurement[field]
        for field in ("inputBytes", "sliceSha256", "documentSha256")
    ):
        raise ValueError("Published baseline or measured documents differ")
print(json.dumps({"source": source, "subject": subject, "profile": optimized[0]["profile"],
                  "baselineProfile": baseline_profile, "baselineSha256": baseline["sha256"], "measurement": measurement}))

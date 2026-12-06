"""Verify Windows release Cargo artifacts and the frozen PE against its sealed subject."""

import hashlib
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
from verify_platform_source import verify_platform_source

ticket = Path(__file__).parent
routes = ticket / "🗑️generated/routes"
cut, seal = [Path(argument).resolve(strict=True) for argument in sys.argv[1:3]]
unit_graph = Path(sys.argv[3]).resolve(strict=True) if len(sys.argv) == 4 else None
subject = verify_platform_source(cut, seal)
prefix = routes / cut.name
record = json.loads(prefix.with_name(prefix.name + "-windows-subject.json").read_bytes())
pe = json.loads(prefix.with_name(prefix.name + "-windows-optimized-pe.json").read_bytes())
assert record["source"] == subject and record["cut"] == subject["sourceDigest"] and record["lock"] == subject["lock"]
assert record["profile"] == "release" and record["target"] == "x86_64-pc-windows-gnullvm"
binary = Path(record["binary"]).resolve(strict=True)

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

assert pe["sha256"] == digest(binary) == record["sha256"]
assert pe["bytes"] == binary.stat().st_size == record["bytes"]
counts = {"firstPartyCompiled": 0, "firstPartyFresh": 0, "registryCompiled": 0, "registryFresh": 0}
seen_executables = []
seen_packages = set()
finished = []
log = prefix.with_name(prefix.name + "-windows-build.log")
with log.open() as stream:
    for line in stream:
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("reason") == "build-finished":
            finished.append(row["success"])
        if row.get("reason") != "compiler-artifact":
            continue
        package = row["package_id"]
        seen_packages.add(package)
        if package.startswith("path+"):
            manifest = Path(row["manifest_path"]).resolve(strict=True)
            assert manifest.is_relative_to(cut), manifest
            counts["firstPartyFresh" if row["fresh"] else "firstPartyCompiled"] += 1
            if row["target"]["name"] == "repo" and row.get("executable"):
                executable = Path(row["executable"]).resolve(strict=True)
                assert digest(executable) == record["sha256"]
                seen_executables.append(str(executable))
        elif package.startswith("registry+"):
            counts["registryFresh" if row["fresh"] else "registryCompiled"] += 1
        else:
            raise ValueError(f"Unclassified compiler package {package}")
assert finished == [True] and len(seen_executables) == 1
assert counts["firstPartyCompiled"] and not counts["firstPartyFresh"]
if unit_graph is not None:
    planned_packages = {unit["pkg_id"] for unit in json.loads(unit_graph.read_bytes())["units"]}
    assert planned_packages == seen_packages, (planned_packages - seen_packages, seen_packages - planned_packages)
    counts["firstPartyPackages"] = sum(package.startswith("path+") for package in seen_packages)
    counts["registryPackages"] = sum(package.startswith("registry+") for package in seen_packages)
result = dict(source=subject, sha256=record["sha256"], bytes=record["bytes"], cargo=counts,
              executable=seen_executables[0], logSha256=digest(log), independentPe=pe)
output = prefix.with_name(prefix.name + "-windows-rebuild-verified.json")
output.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
print(json.dumps(result, ensure_ascii=False))

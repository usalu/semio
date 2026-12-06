"""📋 Measure public Rust command ownership against the binary's advertised build routes."""
import argparse
import hashlib
import json
import os
from pathlib import Path
from statistics import median
import subprocess
import time

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("report", type=Path)
    parser.add_argument("--install-store", type=Path)
    parser.add_argument("--samples", type=int, default=7)
    args = parser.parse_args()
    if args.samples < 1:
        parser.error("at least one sample required")
    binary = args.binary.resolve(strict=True)
    env = {**os.environ, "SEMIO_REPO_PROFILE": "1", "SEMIO_LANGUAGE": "en"}
    command = [binary, "doctor", "--build-routes", "--json", "--lang=en"]
    catalog = json.loads(subprocess.check_output(command, env=env, stderr=subprocess.PIPE, timeout=30))
    probes = {"doctor": ["--build-routes"], **{op: ["list"] for op in
              ("tools", "incremental", "concurrency", "conformance", "bench")}}
    probes["service"] = ["host", "status"]
    test_owner = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file")
    cases = json.loads((test_owner / "🎯️affected/🧪️tests/direct-member.json").read_bytes())
    probe_file = next(file for file in cases["changed"] if file.endswith("_test.go"))
    probes["test-file"] = ["--dry-run", probe_file]
    operations = catalog["operations"]
    refusals = {}
    if any(row["operation"] == "cargo" and "cargo_request::try_run" in row["nativeHandlers"] for row in operations):
        probes["cargo"] = ["--store=shared", "--configuration=prototype"]
        refusals["cargo"] = b"requires `--` before the Cargo subcommand"
    if any(row["operation"] == "dependencies" and "dependency_request::try_run" in row["nativeHandlers"] for row in operations):
        probes["dependencies"] = ["sync", "--scope"]
        law = test_owner.parent / "🧬️schema" / "📥️dependencies.json"
        contract = json.loads(law.read_bytes())
        refusals["dependencies"] = contract["definitions"]["Usage"]["const"]["en"].encode()
    if any(row["operation"] == "watch" and "watch_request::try_run" in row["nativeHandlers"] for row in operations):
        probes["watch"] = ["--projects=example"]
        law = test_owner.parent / "🧭️selection" / "👁️watch" / "🧬️schema" / "🔣️.json"
        contract = json.loads(law.read_bytes())
        refusals["watch"] = contract["definitions"]["Usage"]["const"]["en"].encode()
    assert probes.keys() <= {row["operation"] for row in operations}
    def identity():
        launched = hashlib.sha256(binary.read_bytes()).hexdigest()
        if args.install_store is None:
            return [f"Executable SHA-256 `{launched}`."]
        generation = json.loads((args.install_store / "current.json").read_bytes())["generation"]
        selected = args.install_store / "g" / generation / binary.name
        digest = hashlib.sha256(selected.read_bytes()).hexdigest()
        return [f"Dispatcher SHA-256 `{launched}`.", f"Selected generation `{generation}`.", f"Selected executable SHA-256 `{digest}`."]
    initial = identity()
    lines = ["# Build route ownership", "", *initial, "",
             "The catalogue lists conditional native entry points. Timings cover process launch through exit for the named read-only probe. An empty observation means that mode was not exercised.", "",
             "| Operation | Early Rust handlers | Native graph requests | Observed command | Observed handler | Median ms |",
             "|---|---|---|---|---|---:|"]
    for row in operations:
        name, handlers = row["operation"], row["nativeHandlers"]
        observed, accepted, elapsed = "", "", []
        if name in probes:
            probe = probes[name]
            assert probe[0].startswith("--") or probe[0] in [sub["name"] for sub in row["subcommands"]]
            words = [name, *probe, *(["--json"] if name not in refusals else []), "--lang=en"]
            observed = " ".join(words)
            for sample in range(args.samples):
                start = time.perf_counter_ns()
                result = subprocess.run([binary, *words], env=env, capture_output=True, timeout=30)
                elapsed.append((time.perf_counter_ns() - start) / 1e6)
                payload = json.loads(result.stdout) if name not in refusals else None
                if name in refusals:
                    assert result.returncode == 2 and not result.stdout
                    assert refusals[name] in result.stderr
                elif name == "service" and result.returncode == 1:
                    assert payload["t"] == "host-unavailable" and not payload["otherServices"]
                else:
                    result.check_returncode()
                if name == "test-file":
                    assert [row["file"] for row in payload["files"]] == [probe_file]
                phases = [line.split("\t") for line in result.stderr.decode().splitlines()]
                reported = [phase[-1] for phase in phases if len(phase) == 7 and phase[2] == "cli.native.handler"]
                served = [phase[-1] for phase in phases if len(phase) == 7 and phase[2] == "cli.native.served"]
                if served or reported:
                    assert served == [name] and len(reported) == 1 and reported[0] in handlers, (name, served, reported)
                    owner = reported[0]
                else:
                    doors = [phase[-1] for phase in phases if len(phase) == 7 and phase[2] == "door.runtime"]
                    assert doors == ["build"], (name, served, reported, doors)
                    owner = "build runtime handoff"
                if sample and accepted != owner:
                    raise ValueError(f"{name} changed owner during sampling: {accepted} then {owner}")
                accepted = owner
        values = [name, ", ".join(handlers), ", ".join(row.get("nativeGraphRequests", [])), observed, accepted, f"{median(elapsed):.2f}" if elapsed else ""]
        lines.append("| " + " | ".join(values) + " |")
    assert initial == identity(), "the measured install changed during sampling"
    args.report.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(operations)} operations, {sum(not row['nativeHandlers'] for row in operations)} without early Rust handlers, {sum(bool(row.get('nativeGraphRequests')) for row in operations)} with native graph requests, {len(probes) * args.samples} measured invocations")

if __name__ == "__main__":
    main()

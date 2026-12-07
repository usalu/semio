"""🌳 Run the paired native search actors over the admitted shared checkout."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import time

TICKET = Path(__file__).resolve().parent
ROUTES = TICKET / "🗑️generated/routes"



def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--roles", nargs=2, default=["prune", "parallel"])
    parser.add_argument("--output", default="search-inventory-public-checkout.json")
    config = parser.parse_args()
    actors = {label: json.loads((ROUTES / f"search-{label}-subject.json").read_text()) for label in config.roles}
    timings = {name: [] for name in actors}
    output_digest = None
    for actor in actors.values():
        with Path(actor["binary"]).open("rb") as binary:
            assert hashlib.file_digest(binary, "sha256").hexdigest() == actor["sha256"]
    for names in (config.roles, config.roles[::-1]):
        for name in names:
            actor = actors[name]
            start = time.monotonic_ns()
            response = subprocess.run([actor["binary"], "--lang=en", "--json", "search", "codex-needle-6931"],
                                      capture_output=True, timeout=160, check=True,
                                      env={**os.environ, "SEMIO_REPO_PROFILE": "json"})
            elapsed = (time.monotonic_ns() - start) / 1e6
            value = json.loads(response.stdout)
            assert not value["Children"], value.get("Children", [])[:1]
            digest = hashlib.sha256(response.stdout).hexdigest()
            output_digest = output_digest or digest
            assert digest == output_digest
            profile = json.loads(next(line for line in response.stderr.splitlines() if line.startswith(b"{") and b'"timeOrigin"' in line))
            observed = {row["phase"]: row["duration"] for row in profile["rows"] if row["phase"].startswith("tree.")}
            timings[name].append({"elapsedMs": elapsed, "phases": observed})
            print(name, timings[name][-1], flush=True)
            result = {"actors": {name: {"path": row["binary"], "sha256": row["sha256"]} for name, row in actors.items()},
                      "outputSha256": output_digest, "timings": timings,
                      "medianMs": {name: statistics.median(row["elapsedMs"] for row in values) for name, values in timings.items() if values}}
            (ROUTES / config.output).write_text(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()

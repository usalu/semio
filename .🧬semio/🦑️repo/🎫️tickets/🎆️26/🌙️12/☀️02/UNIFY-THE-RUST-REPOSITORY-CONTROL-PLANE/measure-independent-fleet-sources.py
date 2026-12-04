import json
import os
import subprocess
import sys
import time

binary, rounds = sys.argv[1:3]
environment = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_RUN_")}
environment.update(SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="json")
for attempt in range(int(rounds)):
    for section in ("workers", "rates", "fleet", "memory", "storage", "all"):
        args = [binary, "fleet", "status", "--detail", "--json"]
        if section != "all":
            args.append(f"--section={section}")
        start = time.monotonic()
        report = subprocess.run(args, env=environment, capture_output=True, timeout=30)
        duration = round((time.monotonic()-start)*1000, 1)
        facts = json.loads(report.stdout) if report.stdout else {}
        sources = facts.get("sources")
        failures = sources.get("failed", []) if isinstance(sources, dict) else [row for row in sources or [] if not row["ok"]]
        warnings = []
        phases = {}
        for line in report.stderr.splitlines():
            try:
                rows = json.loads(line).get("rows", [])
                phases.update({row["phase"]: round(row["duration"], 1) for row in rows if row["phase"].startswith("tool.fleet.")})
            except (TypeError, ValueError):
                warning = line.decode(errors="replace")
                if warning.startswith("Section ") or "timed out" in warning:
                    warnings.append(warning)
        facts = facts.get("sections", facts)
        workers = facts.get("workers", {})
        origins = {row["origin"] for row in workers.get("rows", [])} | set(workers.get("healthy", []))
        print(json.dumps({"attempt": attempt, "section": section, "ms": duration, "exit": report.returncode, "failures": [row["id"] for row in failures], "workers": len(origins), "ratesOrigins": len(facts.get("rates", {}).get("origins", {})), "cache": "cache" in facts.get("fleet", {}), "warnings": warnings, "phases": phases}), flush=True)

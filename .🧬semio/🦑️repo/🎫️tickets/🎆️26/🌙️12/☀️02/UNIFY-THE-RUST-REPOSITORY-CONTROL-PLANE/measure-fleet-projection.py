import json
import os
import statistics
import subprocess
import sys
import time

old, new, rounds = sys.argv[1:]
environment = {k: v for k, v in os.environ.items() if k not in
               {"SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_TICKET_FOLDER"}}
environment.update(SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="json")
forms = {"default": [], "detail": ["--detail"], "rates": ["--section=rates"]}
if os.environ.get("SEMIO_FLEET_MEASURE_FORMS"):
    forms = {name: forms[name] for name in os.environ["SEMIO_FLEET_MEASURE_FORMS"].split(",")}
samples = {}
for iteration in range(int(rounds)):
    pair = (("before", old), ("after", new))
    for mode, flags in forms.items():
        for label, runner in (pair if iteration % 2 == 0 else pair[::-1]):
            start = time.monotonic()
            with subprocess.Popen([runner, "fleet", "status", "--json", *flags],
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                  env=environment) as child:
                first = os.read(child.stdout.fileno(), 1)
                first_ms = (time.monotonic() - start) * 1000
                body, error = child.communicate(timeout=25)
            elapsed = (time.monotonic() - start) * 1000
            if child.returncode:
                raise RuntimeError(error.decode())
            report = json.loads(first + body)
            phases = {}
            for line in error.splitlines():
                try:
                    value = json.loads(line)
                except ValueError:
                    continue
                phases.update((row["phase"], round(row["duration"], 2)) for row in value.get("rows", [])
                              if row["phase"].startswith("tool.fleet"))
            rates = report.get("sections", report).get("rates", {})
            workers = report.get("workers", {})
            sources = report.get("sources", [])
            failed = sources.get("failed", []) if isinstance(sources, dict) else [x for x in sources if not x["ok"]]
            result = dict(phase="first" if iteration == 0 else "warm", label=label, mode=mode,
                          firstMs=round(first_ms, 2), fullMs=round(elapsed, 2), phases=phases,
                          sourceFailures=[x["id"] for x in failed], workers=len(workers.get("rows", [])),
                          rateOrigins=len(rates.get("origins", {})))
            print(json.dumps(result), flush=True)
            samples.setdefault((label, mode), []).append(result)
print(json.dumps({f"{label}:{mode}": {
    "firstFullMs": entries[0]["fullMs"],
    "warmFullMedianMs": statistics.median(row["fullMs"] for row in entries[1:]),
    "warmFirstOutputMedianMs": statistics.median(row["firstMs"] for row in entries[1:])
} for (label, mode), entries in samples.items()}))

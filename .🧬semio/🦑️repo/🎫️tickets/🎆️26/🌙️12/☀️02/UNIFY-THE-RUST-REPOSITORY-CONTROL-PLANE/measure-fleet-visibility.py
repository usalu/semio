import json
import os
import statistics
import subprocess
import sys
import time

binary, rounds = sys.argv[1:3]
environment = {key: value for key, value in os.environ.items() if key not in {"SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_TICKET_FOLDER"}}
environment["SEMIO_LANGUAGE"] = "en"
modes = {"detail": ["--detail"], "origin": ["--origin=g1-m05", "--section=workers"], "summary": []}
samples = {mode: [] for mode in modes}
for _ in range(int(rounds)):
    for mode, flags in modes.items():
        started = time.monotonic()
        command = [binary, "fleet", "status", "--json", "--lang=en", *flags]
        with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=environment) as child:
            first = os.read(child.stdout.fileno(), 1)
            painted = time.monotonic()
            output, error = child.communicate()
        if child.returncode:
            raise RuntimeError(error.decode())
        report = json.loads(first + output)
        sources = report.get("sources", [])
        workers = report.get("sections", report).get("workers", {})
        rows = workers.get("rows", workers.get("attention", []))
        sample = dict(mode=mode, firstMs=round((painted-started)*1000), rows=len(rows), sources=sources)
        samples[mode].append(sample["firstMs"])
        print(json.dumps(sample, ensure_ascii=False), flush=True)
print(json.dumps({mode: statistics.median(values) for mode, values in samples.items()}))

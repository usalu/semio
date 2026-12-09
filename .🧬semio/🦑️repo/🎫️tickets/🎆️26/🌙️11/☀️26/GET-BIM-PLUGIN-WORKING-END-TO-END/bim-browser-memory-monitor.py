"""📊️ Correlate one BIM browser smoke with measurements published by the memory Warden."""

import json
import sys
import time
from pathlib import Path


def tail(path):
    with path.open("rb") as file:
        file.seek(max(0, path.stat().st_size - 16384))
        return file.read().decode(errors="replace")


def monitor(run, state, output):
    last_sample = None
    active = False
    with output.open("x", encoding="utf-8") as file:
        while True:
            metadata = json.loads((run / "run.json").read_bytes())
            text = tail(run / "output.log")
            finished = metadata["state"] != "running"
            active = active or "[capacity] admitted command" in text
            if finished or active:
                try:
                    warden = json.loads(state.read_bytes())
                except (OSError, ValueError):
                    if finished:
                        raise
                    time.sleep(2)
                    continue
                browser = [
                    {key: subject[key] for key in ("pid", "megabytes", "cpuSeconds")}
                    for subject in warden["subjects"]["top"]
                    if subject["kind"] == "browser" and "bim-browser-smok" in subject["owner"]
                ]
                host = {key: warden["host"][key] for key in (
                    "availableMegabytes", "compressedMegabytes", "swapUsedMegabytes",
                    "swapOutMegabytesPerSecond", "pressure",
                )}
                if finished or warden["atMs"] != last_sample:
                    stage = [line for line in text.splitlines()
                             if line.startswith(("BIM ", "Family House ", "Starting BIM "))]
                    sample = {"sampledAtMs": warden["atMs"], "host": host, "bimBrowser": browser,
                              "stage": stage[-1] if stage else None, "runState": metadata["state"]}
                    if finished:
                        sample["terminator"] = metadata.get("terminator")
                    print(json.dumps(sample), file=file, flush=True)
                    last_sample = warden["atMs"]
            if finished:
                return
            time.sleep(2 if last_sample is not None else 8)


monitor(*map(Path, sys.argv[1:]))

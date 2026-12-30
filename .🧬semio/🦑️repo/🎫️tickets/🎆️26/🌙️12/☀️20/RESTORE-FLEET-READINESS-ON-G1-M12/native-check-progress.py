"""📊 Read bounded test progress from the known managed stage run receipts."""

import json
from pathlib import Path
import re
import sys

RUNS = Path.home() / "Library/Caches/semio/state/3f08bbea/f/runs"
LINE = re.compile(r"^(?:\s*Compiling (?P<compile>\S+)|\s*Finished .+|running \d+ tests?|test .+|error(?:\[E\d+\])?: .+|thread .+|.*rebaseline deadline.*)")
STAGES = ("20261227T053331482Z-15145-7dp4ix", "20261227T055950882Z-75164-x1holi")


def read_run(name):
    """🔬 Retain only the managed run status and relevant tail events."""
    if not re.fullmatch(r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+", name):
        raise ValueError("invalid run id")
    directory = RUNS / name
    receipt = json.loads((directory / "run.json").read_text())
    output = directory / "output.log"
    size = output.stat().st_size
    with output.open("rb") as stream:
        stream.seek(max(0, size - 768 * 1024))
        events = []
        for line in stream.read().decode("utf-8", errors="replace").splitlines():
            match = LINE.match(line)
            if match:
                events.append("Compiling " + match["compile"] if match["compile"] else line.strip()[:360])
    return {"run": name, "state": receipt["state"], "exitCode": receipt.get("exitCode"),
            "logBytes": size, "events": events[-12:]}


if __name__ == "__main__":
    for name in sys.argv[1:] or STAGES:
        print(json.dumps(read_run(name), ensure_ascii=False))

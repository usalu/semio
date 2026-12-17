#!/usr/bin/env python3
"""🧾️ Judges written origin logs with the independent oracle: every JSONL line must be a valid `Record` of 🧬️schema/🔣️.json (draft 2020-12, `jsonschema`), carry the sha256 checksum the events store defines over the exact data text, run in sequence and name its stream's origin. Usage: `<python> 🧾️lines.py <log.jsonl>...`; exits non-zero and names every problem."""
import hashlib
import importlib.util
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
loaded = importlib.util.spec_from_file_location("blockers_oracle", HERE / "🐍️.py")
oracle = importlib.util.module_from_spec(loaded)
loaded.loader.exec_module(oracle)


def judge(path):
    problems = []
    origin = path.name.removesuffix(".jsonl")
    for index, line in enumerate(path.read_text(encoding="utf8").splitlines(), start=1):
        record = json.loads(line)
        raw = line.split(',"data":', 1)[1].rsplit(',"checksum":"', 1)[0]
        digest = hashlib.sha256(f"{record['schema']}\0{record['sequence']}\0{record['id']}\0{record['kind']}\0{raw}".encode("utf8")).hexdigest()
        if record["sequence"] != index:
            problems.append(f"{path.name}#{index}: sequence {record['sequence']}")
        if record["checksum"] != digest:
            problems.append(f"{path.name}#{index}: checksum")
        if record["data"].get("origin") != origin:
            problems.append(f"{path.name}#{index}: origin")
        problems.extend(f"{path.name}#{index}: {error.message}" for error in oracle.validator("Record").iter_errors(record))
    return problems


if __name__ == "__main__":
    found = [problem for name in sys.argv[1:] for problem in judge(Path(name))]
    if found:
        sys.exit("\n".join(found))

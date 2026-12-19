"""🤝️ Independent reader of the final operation table that a replaced scheduler leaves for its successor: the name of the file from the journal path and the writer's pid, and the rows it holds (only queued and executing operations), read without any code of the scheduler.
Der unabhängige Leser der letzten Operationstabelle eines abgelösten Planers."""
import json
import re
import sys


def handoff_name(journal, pid):
    return re.sub(r"\.json$", "", journal) + ".handoff.%d.json" % pid


def kept(path):
    with open(path, encoding="utf-8") as stream:
        table = json.load(stream)
    assert table["version"] == 1
    return {"writer": table["writer"], "ids": [row["id"] for row in table["operations"] if row["stage"] in ("QUEUED", "EXECUTING")]}


if __name__ == "__main__":
    request = json.load(sys.stdin)
    out = {"names": [handoff_name(row["journal"], row["pid"]) for row in request["names"]]}
    if "file" in request:
        out["file"] = kept(request["file"])
    json.dump(out, sys.stdout)

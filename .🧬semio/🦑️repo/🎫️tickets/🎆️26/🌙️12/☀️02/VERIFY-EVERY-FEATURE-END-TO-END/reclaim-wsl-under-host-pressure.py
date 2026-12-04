from pathlib import Path
import json

fields = {"MemAvailable", "Cached", "Dirty", "Writeback"}

def memory():
    values = {}
    for line in Path("/proc/meminfo").read_text().splitlines():
        key, value = line.split(":", 1)
        if key in fields:
            values[key] = int(value.split()[0])
    return values

before = memory()
reclaim = before["Cached"] >= 6 * 1024 * 1024 and before["Dirty"] + before["Writeback"] < 1024 * 1024
if reclaim:
    Path("/proc/sys/vm/drop_caches").write_text("1\n")

print(json.dumps({"clean_page_drop_requested": reclaim, "before_kib": before, "after_kib": memory()}))

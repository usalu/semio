from pathlib import Path
import json

fields = ("MemAvailable", "Cached", "Dirty", "Writeback")

def sample():
    values = {}
    for line in Path("/proc/meminfo").read_text().splitlines():
        field, value = line.split(":", 1)
        if field in fields:
            values[field] = int(value.split()[0])
    return values

before = sample()
reclaimed = before["Cached"] >= 8 * 1024 * 1024
if reclaimed:
    Path("/proc/sys/vm/drop_caches").write_text("1\n")

print(json.dumps({"clean_page_drop_requested": reclaimed, "before_kib": before, "after_kib": sample()}))

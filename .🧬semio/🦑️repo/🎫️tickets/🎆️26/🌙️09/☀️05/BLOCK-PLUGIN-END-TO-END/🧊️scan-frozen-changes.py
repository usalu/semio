"""🧊️ Records every block, hub composition or lock file of the frozen copy whose content differs from its last recorded digest."""
import importlib.util, sys
from pathlib import Path

spec = importlib.util.spec_from_file_location("record", Path(__file__).with_name("🧊️record-frozen-change.py"))
record = importlib.util.module_from_spec(spec)
spec.loader.exec_module(record)
ROOTS = ("✏️s/🔌️plugins/🧱️block/", "🌎️hub/🧩️compositions/🧱️block/", "🌎️hub/Cargo.")
known = {}
for row in record.LIST.read_text().splitlines():
    if row.startswith("# changed "):
        parts = row.split(maxsplit=4)
        known[row.split("  ", 2)[1]] = parts[3]
    elif not row.startswith("#"):
        known[row[66:]] = row[:64]
changed = [name for name, old in known.items() if name.startswith(ROOTS) and record.digest(record.COPY / name) != old]
if changed:
    record.main(sys.argv[1], changed)
print(len(changed), "changed")

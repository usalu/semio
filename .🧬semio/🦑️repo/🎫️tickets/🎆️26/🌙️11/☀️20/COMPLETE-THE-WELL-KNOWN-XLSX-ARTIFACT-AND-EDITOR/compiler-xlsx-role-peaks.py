"""📏️ Read Wasip2 XLSX dispatch peaks from the exact compiler attempt."""

import json
from pathlib import Path
import sys


ledger, attempt = sys.argv[1:]
prefix = "semio_hub_stdio_xlsx_"
roles = {
    f"{prefix}{dialect}_{role}_apps"
    for dialect in ("base", "strict", "transitional")
    for role in ("editor", "viewer")
}
events = {}
with Path(ledger).open(encoding="utf-8") as stream:
    for line in stream:
        if attempt not in line or prefix not in line or not line.endswith("\n"):
            continue
        entry = json.loads(line)
        name = entry.get("crate")
        if entry.get("attempt") == attempt and name in roles:
            events.setdefault(name, []).append(entry)
for name in sorted(roles):
    observed = events.get(name, [])
    units = [entry["peakRssBytes"] for entry in observed if entry.get("peakRssBytes")]
    peak = f"{max(units) / (1 << 20):.1f} MiB" if units else "pending measurement"
    print(name.removeprefix(prefix), peak, ", ".join(sorted({entry["kind"] for entry in observed})))

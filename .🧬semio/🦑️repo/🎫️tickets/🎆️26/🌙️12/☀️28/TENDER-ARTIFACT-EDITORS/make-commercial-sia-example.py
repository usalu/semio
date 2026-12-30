"""🧾 Assemble a restricted E1S and CRBX example from the shared tender fixture."""

import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

ticket = Path(__file__).parent
tender = ticket.parents[6] / "✏️s" / "🔌️plugins" / "📑️tender"
fixture = json.loads((tender / "🧪️tests" / "commercial-sia.json").read_text(encoding="utf-8"))
records = (tender / "🗿️artifacts" / "🧪️exchange" / "sia-basic.e1s").read_text(encoding="utf-8").splitlines()
conditions = []
for condition in fixture["conditionFields"]:
    text = ""
    for offset, value in condition["columns"]:
        text = text.ljust(offset) + value
    conditions.append(text)
records[3:3] = conditions
records[-1] = records[-1][:45] + f"{len(records):013}" + records[-1][58:]
wire = ("\r\n".join(records) + "\r\n").encode()
output = ticket / "🗑️generated" / "commercial-source-sia"
output.mkdir(parents=True, exist_ok=True)
(output / "source-conditions.e1s").write_bytes(wire)
with ZipFile(output / "source-conditions.crbx", "w", compression=ZIP_DEFLATED) as archive:
    archive.writestr("ORIGINAL.e1s", wire)

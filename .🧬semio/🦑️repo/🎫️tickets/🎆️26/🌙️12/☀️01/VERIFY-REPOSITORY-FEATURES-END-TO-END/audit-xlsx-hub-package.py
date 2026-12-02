"""📦 Check Hub XLSX ZIP equivalence against Python's independent ZIP codec."""

import base64
import io
import json
from pathlib import Path
import subprocess
import zipfile

matrix = Path("🌎️hub/🧪️tests/🚪️io-matrix")
fixture = json.loads((matrix / "🧫️xlsx-package.json").read_text())


def archive(parts, compression):
    """🗜️ Encode package parts with the independent ZIP implementation."""
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", compression=compression) as output:
        for name, value in parts.items():
            output.writestr(name, value)
    return buffer.getvalue()


def parts(blob):
    """📚 Decode each member, rejecting ambiguous part names."""
    with zipfile.ZipFile(io.BytesIO(blob)) as package:
        entries = package.infolist()
        names = {entry.filename for entry in entries}
        if not names or len(names) != len(entries):
            return None
        return {entry.filename: package.read(entry) for entry in entries}


cases = [
    (archive(row["left"], zipfile.ZIP_STORED), archive(row["right"], zipfile.ZIP_DEFLATED), row["equivalent"])
    for row in fixture["cases"]
]
row = fixture["duplicateEntry"]
original = archive({row["alias"]: row["hidden"], row["name"]: row["visible"]}, zipfile.ZIP_STORED)
assert original.count(row["alias"].encode()) == 2
duplicate = original.replace(row["alias"].encode(), row["name"].encode())
valid = archive({row["name"]: row["visible"]}, zipfile.ZIP_DEFLATED)
cases.extend([(duplicate, valid, False), (valid, duplicate, False)])
payload = []
expected = []
for left, right, verdict in cases:
    decoded_left, decoded_right = parts(left), parts(right)
    assert (decoded_left is not None and decoded_left == decoded_right) == verdict
    expected.append(verdict)
    payload.append([base64.b64encode(value).decode() for value in (left, right)])

command = """
import { equivalentXlsxPackageV1 } from "./🌎️hub/🧪️tests/🚪️io-matrix/📦️xlsx-package.ts";
const rows = JSON.parse(await Bun.stdin.text());
console.log(JSON.stringify(rows.map(([left, right]) =>
  equivalentXlsxPackageV1(Buffer.from(left, "base64"), Buffer.from(right, "base64")))));
"""
run = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "-e", command],
                     input=json.dumps(payload), capture_output=True, text=True, check=True)
assert json.loads(run.stdout) == expected
print(f"Verified {len(expected)} Hub package decisions against Python zipfile")

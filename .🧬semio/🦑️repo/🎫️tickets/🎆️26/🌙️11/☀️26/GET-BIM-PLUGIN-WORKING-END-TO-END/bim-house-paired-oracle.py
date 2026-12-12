"""🔗 Independently validate a paired House BCF and IFC export."""
import hashlib
import io
import json
import runpy
import sys
from pathlib import Path

import ifcopenshell

MAX_BYTES = 64 * 1024 * 1024

def capture(path):
    with path.open("rb") as stream:
        data = stream.read(MAX_BYTES + 1)
    if len(data) > MAX_BYTES:
        raise ValueError("Paired export exceeds the 64 MiB capture limit")
    return data

source = Path(__file__).with_name("bim-house-exports-oracle.py")
bcf, ifc = map(Path, sys.argv[1:])
inspect_bcf = runpy.run_path(str(source))["inspect_bcf"]
bcf_bytes, ifc_bytes = capture(bcf), capture(ifc)
model = ifcopenshell.file.from_string(ifc_bytes.decode("utf-8"))
topics = inspect_bcf(io.BytesIO(bcf_bytes), ifc_model=model)
print(json.dumps({"pairedHouseIssues": topics, "artifactSha256": {"bcf": hashlib.sha256(bcf_bytes).hexdigest(), "ifc": hashlib.sha256(ifc_bytes).hexdigest()}}))

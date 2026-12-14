from hashlib import sha256
import json
from pathlib import Path

import ifcopenshell

ticket = Path(__file__).parent
stage = ticket / "🗑️generated" / "house-ifc4-reusable-raw-token-page-delta"
vector_digest = "5b70c8a0cf132338d14fee852462f400cfdd6d75b9c5c6864af712a8279bfc94"
raw = (stage / "objects" / vector_digest).read_bytes()
assert sha256(raw).hexdigest() == vector_digest
vector = json.loads(raw)
text = "X" * vector["bodyBytes"]
literal = f"'{text}'"
assert len(literal.encode()) == vector["rawBytes"] > 1024
header = (
    "ISO-10303-21;HEADER;FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');"
    "FILE_NAME('fixture','2026-01-01T00:00:00',(),(),'semio','semio','');"
    "FILE_SCHEMA(('IFC4'));ENDSEC;DATA;"
)
row = "#1=IFCPROPERTYSINGLEVALUE("
start = vector["lexicalStart"]
prefix = header + " " * (start - len(header) - len(row)) + row
source = prefix + literal + ",$ ,IFCLABEL('O''Brien'),$);ENDSEC;END-ISO-10303-21;"
assert source.isascii() and len(prefix) == start
assert start < vector["boundary"] < start + vector["rawBytes"]
model = ifcopenshell.file.from_string(source)
assert model.schema == "IFC4"
assert model.by_id(1).Name == text
assert model.by_id(1).NominalValue.wrappedValue == "O'Brien"
print(json.dumps({"schema": model.schema, "rawTokenBytes": vector["rawBytes"], "lexicalStart": start, "boundary": vector["boundary"]}))

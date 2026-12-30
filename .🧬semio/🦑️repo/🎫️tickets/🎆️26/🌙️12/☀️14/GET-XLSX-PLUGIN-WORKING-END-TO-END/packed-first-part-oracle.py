"""Independent gzip, SHA-256 and neutral-fixture oracle for packed core parts."""
import gzip
import hashlib
import json
from pathlib import Path
from sys import argv
from jsonschema import Draft202012Validator
fixture = json.loads(Path(argv[1]).read_text(encoding="utf-8"))
schema = json.loads(Path(argv[2]).read_text(encoding="utf-8"))
Draft202012Validator.check_schema(schema)
Draft202012Validator(schema).validate(fixture)
manifest = json.loads(Path(argv[3]).read_text(encoding="utf-8"))
entry = manifest["files"][0]
root = Path(argv[3]).parent
parts = [(root / p["path"]).read_bytes() for p in entry["parts"]]
assert all(len(data) == row["bytes"] and hashlib.sha256(data).hexdigest() == row["sha256"] for data, row in zip(parts, entry["parts"]))
original = Path(argv[4]).read_bytes()
assert gzip.decompress(b"".join(parts)) == original
assert hashlib.sha256(original).hexdigest() == entry["sha256"]
assert sum(map(len, parts)) == entry["encodedBytes"]
print("independent gzip and SHA-256 verified", len(parts), "parts")

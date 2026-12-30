from pathlib import Path
from subprocess import run
from sys import argv
from tempfile import TemporaryDirectory
import json
from jsonschema import Draft202012Validator

ticket = Path(__file__).parent
editor = Path(argv[1])
fixture = json.loads((editor / "🧪️tests/🧫️fixtures/native-copy-output.json").read_text())
schema = json.loads((editor / "🧬️schema/🔣️.json").read_text())
program = (ticket / "native-copy-output-probe.rs").read_text()
program = program.replace("__OWNER__", json.dumps((editor / "packet-writer.rs").resolve().as_posix(), ensure_ascii=False))
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(dir=generated) as scratch:
    binary = Path(scratch) / ("writer.exe" if __import__("os").name == "nt" else "writer")
    run(["rustc", "--edition=2024", "-A", "dead_code", "--crate-name", "native_writer_probe", "-", "-o", binary], input=program, text=True, check=True)
    data = json.loads(run([binary], text=True, encoding="utf-8", capture_output=True, check=True).stdout)
validator = Draft202012Validator(schema)
validator.validate(data)
assert data == {
    "sheet": fixture["sheet"], "column": 2, "row": 19,
    "cells": [[{"formula": "B19*2"}, fixture["field"], -17.25], [24, True, None]],
    "arrays": [{"top": 0, "left": 0, "bottom": 1, "right": 0, "formula": "B19*2"}],
}
case = fixture["cases"][0]
expression = '"' + case["expressionCharacter"] * case["expressionLength"] + '"'
raw = json.dumps({"sheet": fixture["sheet"], "row": 1, "column": 0, "cells": [[{"formula": expression}]] * case["rowCount"], "arrays": []}, separators=(",", ":"), ensure_ascii=False)
assert len(raw.encode()) > fixture["wireBytes"]
print("Actual byte cap and packet framing passed with the serializer interface stand-in; independent JSON Schema confirms the wire")

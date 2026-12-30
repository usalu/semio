from io import BytesIO
from pathlib import Path
from subprocess import run
from sys import argv
from tempfile import TemporaryDirectory
import json
from jsonschema import Draft202012Validator
from openpyxl import Workbook, load_workbook

ticket = Path(__file__).parent
editor = Path(argv[1])
pack_json = Path(argv[2])
fixture = json.loads((editor / "🧪️tests/🧫️fixtures/native-paste-packet.json").read_text())
validator = Draft202012Validator(json.loads((editor / "🧬️schema/🔣️.json").read_text()))
template = (ticket / "native-packet-probe.rs").read_text()
borrowed = (pack_json / "📥️decode/🫳️borrowed/🦀️.rs").read_text()
borrowed = borrowed[borrowed.index("pub(super) fn character"):borrowed.index("mod parsed_value_authority")]
rust = template.replace("__BORROWED__", borrowed)
for key, path in {
    "__NUMBER__": pack_json / "🔢️number/🦀️.rs",
    "__LEXER__": pack_json / "🔤️lexer/🦀️.rs",
    "__PACKET__": editor / "native-packet.rs",
}.items():
    rust = rust.replace(key, json.dumps(path.resolve().as_posix(), ensure_ascii=False))
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)

def cell(encoded):
    kind, value = encoded[0], encoded[1:]
    if kind == "d":
        return float(value)
    if kind == "b":
        return value == "1"
    if kind == "n":
        return None
    text = bytes.fromhex(value).decode()
    if kind == "s":
        return text
    return {"formula" if kind == "f" else "error": text}

with TemporaryDirectory(dir=generated) as scratch:
    binary = Path(scratch) / ("native-packet.exe" if __import__("os").name == "nt" else "native-packet")
    run(["rustc", "--edition=2024", "-A", "dead_code", "--crate-name", "native_packet_probe", "-", "-o", binary], input=rust, text=True, check=True)

    def decode(wire):
        return run([binary], input=wire, text=True, encoding="utf-8", capture_output=True, check=True).stdout.splitlines()

    for case in fixture["shape"]:
        result = decode(case["wire"])
        try:
            packet = json.loads(case["wire"])
            schema_accepted = validator.is_valid(packet)
        except json.JSONDecodeError:
            schema_accepted = False
        assert schema_accepted == case["schemaAccepted"], case["id"]
        assert bool(result and not result[0].startswith("!")) == case["accepted"], (case["id"], result)
        if not case["accepted"]:
            continue
        rows = [[cell(value) for value in line.split("\t")] for line in result[1:]]
        assert rows == packet["cells"], (case["id"], rows)
        assert list(map(int, result[0].split())) == [len(rows), len(rows[0]), packet["row"], packet["column"], len(packet["arrays"])]
        book = Workbook()
        for row_idx, row in enumerate(rows, packet["row"]):
            for column_idx, value in enumerate(row, packet["column"] + 1):
                if isinstance(value, dict):
                    value = "=" + value["formula"] if "formula" in value else value["error"]
                book.active.cell(row_idx, column_idx, value)
        payload = BytesIO()
        book.save(payload)
        payload.seek(0)
        loaded = load_workbook(payload).active
        for array in packet["arrays"]:
            assert loaded.cell(packet["row"] + array["top"], packet["column"] + array["left"] + 1).value == "=" + array["formula"]

    limit = fixture["maximumCells"]
    for count in (limit, limit + 1):
        wire = json.dumps({"sheet": "Source", "row": 1, "column": 0, "cells": [[0] * count], "arrays": []})
        result = decode(wire)
        assert not result[0].startswith("!") if count == limit else result[0].startswith("!the clipboard holds more")
    two_rows = json.dumps({"sheet": "Source", "row": 1, "column": 0, "cells": [[0] * (limit // 2 + 1)] * 2, "arrays": []})
    assert decode(two_rows)[0].startswith("!the clipboard holds more")
    raw_over_budget = " " * 1_048_577
    assert decode(raw_over_budget)[0].startswith("!the clipboard packet exceeds")
print(f"{len(fixture['shape'])} native packet cases and 4 capacity boundaries passed")

import base64
import copy
import importlib.util
import sqlite3
from pathlib import Path

path = Path(__file__).with_name("stdio-text-verify.py")
spec = importlib.util.spec_from_file_location("text_verify", path)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
artifact = "e2e-txt-fixture"
rows = []
for index, name in enumerate(module.EXPECTED):
    arguments = {} if index == 0 else {"artifactId": artifact}
    reply = {}
    if index >= 5:
        port = ("artifact:native", "artifact:out")[index - 5]
        raw = (b"", b"archive")[index - 5]
        arguments["format"] = port
        reply = {"artifactId": artifact, "pluginId": "stdio-text", "format": port, "availablePorts": ["artifact:native", "artifact:out"], "declaredExportFormats": ["s.stdio.txt@utf-8"], "contentBytes": len(raw), "untrusted": {"content": {"contentBase64": base64.b64encode(raw).decode()}}}
    rows.append({"call": {"name": name, "arguments": arguments}, "outcome": "ok", "isError": False, "reply": reply})
rows.append({"summary": {"verdict": "PASS"}})
assert module.verify(rows)["archiveBytes"] == 7
con = sqlite3.connect(":memory:")
assert con.execute("select length(?), length(?)", (b"", b"archive")).fetchone() == (0, 7)
for path, value in [("pluginId", "other"), ("contentBytes", 1), ("format", "artifact:out")]:
    invalid = copy.deepcopy(rows)
    invalid[5]["reply"][path] = value
    try: module.verify(invalid)
    except AssertionError: pass
    else: raise AssertionError(path)
print("synthetic verifier law: 1 accepted, 3 rejected; SQLite byte lengths agree")

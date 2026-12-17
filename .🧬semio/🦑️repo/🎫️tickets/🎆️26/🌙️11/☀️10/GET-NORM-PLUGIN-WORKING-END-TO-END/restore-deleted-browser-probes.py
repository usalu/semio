from pathlib import Path
import ast
import hashlib
import json
import re
import sys

history = Path.home() / ".codex/sessions/2026/12/12"
target = Path(sys.argv[1]) / "🗑️generated"
assert target.is_dir()

def captured(name, index):
    with (history / name).open("rb") as stream:
        for i, raw in enumerate(stream, 1):
            if i == index:
                row = json.loads(raw)["payload"]
                return row.get("input") or row["arguments"]
    raise ValueError(f"Missing original tool input at {index}")

iso = captured("rollout-2026-12-12T04-26-07-01a26849-5b3c-7d83-9fe4-f790ad37294b.jsonl", 20720)
name = "iso-null-dom-probe.ts"
assert name in iso.split("const content", 1)[0]
iso = iso.split("const content=\x60",1)[1].split("\x60;\nconst code=",1)[0]
assert re.search(r"(?<!\\)\$\{", iso) is None
assert set(re.findall(r"\\(.)", iso)) <= {"$", "\\", "\x60"}
iso = re.sub(r"\\(.)", lambda m: m[1], iso)

en = captured("rollout-2026-12-12T07-11-17-01a268e0-915b-7963-bbd7-b888d3c34243.jsonl", 12947)
cmd,_ = json.JSONDecoder().raw_decode(en.split("cmd:",1)[1])
assert "en1990-overview-basis-probe.ts" in cmd
program = ast.parse(cmd.split("\n", 1)[1].rsplit("\nPY",1)[0])
[en] = [node.args[0].value for node in ast.walk(program)
        if isinstance(node,ast.Call) and isinstance(node.func,ast.Attribute)
        and node.func.attr == "write_text" and isinstance(node.args[0],ast.Constant)]

for name, text in (("iso-null-dom-probe.ts", iso), ("en1990-overview-basis-probe.ts", en)):
    data = text.encode("utf-8")
    p = target / name
    assert len(str(p.resolve()).encode("utf-16-le")) // 2 <= 256
    try:
        with p.open("xb") as f: f.write(data)
    except FileExistsError:
        pass
    assert p.read_bytes() == data
    print(name, len(data), hashlib.sha256(data).hexdigest())

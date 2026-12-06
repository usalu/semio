import json,sys
from pathlib import PurePosixPath
"""Independent recomputation of the materialized path length with pathlib: an absolute materialization prefix of the declared length and the file, measured in UTF-16 units, against the bound; near once the path below the live root is within the margin of the bound. Reads the fixture from argv[1], prints one JSON array of value and status per case."""
EXCLUDED={".git",".cache",".nx",".venv",".claude",".codex",".agents",".🧬semio","🎓️teaching","🗑️generated",".DS_Store","target","node_modules","dist","🤖️generated"}
CLOSURE={"🧰️framework","🌎️hub","✏️s",".cargo","Cargo.toml","Cargo.lock","rust-toolchain.toml","rustfmt.toml","package.json","bun.lock","bunfig.toml","tsconfig.json","📋️project.json","🔒️dependencies.json","📋️build-owners.json","📜️script.ts"}
def units(text):
    return len(text.encode("utf-16-le"))//2
def measure(data,case):
    first=case["first"]
    name=first+"/"+"f"*(case["fileLength"]-units(first)-1)
    if name.split("/")[0] not in CLOSURE or any(part in EXCLUDED for part in name.split("/")):
        return {"value":None,"status":"excluded"}
    prefix=PurePosixPath("/"+"p"*(case["prefixLength"]-2))
    value=units((prefix/name).as_posix())
    live=case["rootLength"]+1+units(name)
    return {"value":value,"status":"over" if value>data["bound"] else ("near" if live+data["margin"]>data["bound"] else "ok")}
data=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps([measure(data,case) for case in data["cases"]],ensure_ascii=False))

"""🧾 Prove a lock repair changed only the declared edges and preserved its original bytes otherwise."""
import hashlib
import json
import sqlite3
import sys
import tomllib
from pathlib import Path


originals = Path(sys.argv[1])
provider = "semio-framework-replication-mutation"
for path in map(Path, sys.argv[2:]):
    before = (originals / (path.parent.name + ".lock")).read_bytes()
    after = path.read_bytes()
    owners = ["semio-os-channel-archive"]
    if path.parent.name == "🌎️hub":
        owners.append("semio-os-store-sync")
    edge = f' "{provider}",\n'.encode()
    chunks = after.split(b"[[package]]")
    for owner in owners:
        identity = f'\nname = "{owner}"\n'.encode()
        matches = [index for index, chunk in enumerate(chunks) if identity in chunk]
        assert len(matches) == 1
        index = matches[0]
        assert chunks[index].count(edge) == 1
        chunks[index] = chunks[index].replace(edge, b"", 1)
    assert b"[[package]]".join(chunks) == before
    with sqlite3.connect(":memory:") as db:
        db.execute("create table packages(side text, name text, version text, source text, checksum text)")
        db.execute("create table edges(side text, name text, dependency text)")
        for side, raw in (("before", before), ("after", after)):
            packages = tomllib.loads(raw.decode())["package"]
            db.executemany("insert into packages values (?, ?, ?, ?, ?)", [
                (side, p["name"], p["version"], p.get("source"), p.get("checksum")) for p in packages
            ])
            db.executemany("insert into edges values (?, ?, ?)", [
                (side, p["name"], dep) for p in packages for dep in p.get("dependencies", [])
            ])
        for old, new in (("before", "after"), ("after", "before")):
            assert db.execute(
                "select name,version,source,checksum from packages where side=? except "
                "select name,version,source,checksum from packages where side=?", (old, new)
            ).fetchall() == []
            edges = db.execute(
                "select name,dependency from edges where side=? except "
                "select name,dependency from edges where side=?", (new, old)
            ).fetchall()
            expected = [(owner, provider) for owner in owners] if new == "after" else []
            assert edges == expected
        print(json.dumps({
            "path": str(path),
            "packages": len(packages),
            "added": [(owner, provider) for owner in owners],
            "sha256": hashlib.sha256(after).hexdigest(),
            "sqlite": sqlite3.sqlite_version,
        }, ensure_ascii=False))

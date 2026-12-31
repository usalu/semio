from pathlib import Path
import json
import sqlite3
import sys
import tempfile

sys.dont_write_bytecode = True
from verify import verify_browser_builds

here = Path(__file__).parent
fixture = json.loads((here / "browser-assets.json").read_text())
output = here.parent / "🗑️generated"
output.mkdir(exist_ok=True)
shared = {"assets/host.js": "current host", "assets/style.css": "current css", "plugin/loader.js": "post-transpile loader"}
entries = ("assets/2d.js", "assets/3d.js")
def write(directory, files):
    for name, payload in files.items():
        path = directory / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(payload, encoding="utf-8")

def html(entry):
    return f'<script type="module" src="/{entry}"></script>'

for case in fixture:
    with tempfile.TemporaryDirectory(dir=output) as temp:
        base = Path(temp)
        stage, two, three = (base / name for name in ("stage", "2d", "3d"))
        two_assets = {**shared, entries[0]: "2d editor"}
        three_assets = {**shared, entries[1]: "3d editor"}
        staged_assets = {**two_assets, **three_assets}
        stage_entry = entries[0]
        change = case["case"]
        if change == "rewritten-loader":
            staged_assets["plugin/loader.js"] = "raw transpile loader"
        elif change == "stale-shared-asset":
            staged_assets["assets/host.js"] = "stale"
        elif change == "missing":
            del staged_assets["assets/style.css"]
        elif change == "extra":
            staged_assets["assets/stale.js"] = "unused stale entry"
        elif change == "shared-build-disagreement":
            three_assets["assets/host.js"] = "other build"
        elif change == "entry-replaced":
            stage_entry = entries[1]

        write(two, {**two_assets, "index.html": html(entries[0])})
        write(three, {**three_assets, "index.html": html(entries[1])})
        write(stage, {**staged_assets, "2d/index.html": html(stage_entry), "3d/index.html": html(entries[1])})
        with sqlite3.connect(":memory:") as oracle:
            oracle.executescript("create table a(path, content); create table b(path, content);")
            oracle.executemany("insert into a values (?,?)", list(two_assets.items()) + list(three_assets.items()))
            oracle.executemany("insert into b values (?,?)", staged_assets.items())
            same_bytes = not oracle.execute("""
                select * from (select * from a except select * from b)
                union all select * from (select * from b except select * from a)
            """).fetchall()
            assert (same_bytes and stage_entry == entries[0] and change not in ("stage-as-reference", "shared-output-root")) == case["allowed"]
        try:
            verify_browser_builds(stage, (("2d", stage if change == "stage-as-reference" else two), ("3d", two if change == "shared-output-root" else three)))
            accepted = True
        except ValueError:
            accepted = False
        assert accepted == case["allowed"], case
print(f"{len(fixture)} staged browser asset cases agree with the SQLite reference")


import gzip
import hashlib
import os
import subprocess
from verify import verify

with tempfile.TemporaryDirectory(dir=output) as temp:
    base = Path(temp)
    stage, two, three, site = (base / name for name in ("stage", "2d", "3d", "site"))
    part = "plugin.core.wasm"
    core = bytes.fromhex("0061736d01000000")
    core_digest = hashlib.sha256(core).hexdigest()
    raw_core = core + bytes.fromhex("000100")
    raw_core_digest = hashlib.sha256(raw_core).hexdigest()
    component_digest = hashlib.sha256(b"fixture component").hexdigest()
    source_digest = hashlib.sha256(b"fixture source").hexdigest()
    component = json.dumps({
        "schema": "semio.plugin.component-receipt/v1", "pluginId": "nest", "target": "wasm32-wasip2",
        "profile": "release", "sourceTreeDigest": source_digest, "wasmSha256": component_digest,
    })
    transpile = json.dumps({
        "profile": "release", "optimization": "applied", "componentReceiptSha256": hashlib.sha256(component.encode()).hexdigest(),
        "rawComponentSha256": component_digest,
        "transpile": {"key": {"tools": {"base": "plugin"}}, "files": [{"path": part, "bytes": len(raw_core), "sha256": raw_core_digest}]},
        "optimized": [{"core": part, "observation": {
            "key": {"inputs": {"core": raw_core_digest}}, "files": [{"path": "core.wasm", "bytes": len(core), "sha256": core_digest}],
        }}],
    })
    for name, directory in (("2d", two), ("3d", three)):
        entry = f"assets/{name}-12345678.js"
        write(directory, {
            "index.html": '<meta charset="UTF-8" /><title>Fixture</title>' + html(entry),
            entry: "export const test = true;",
            "🔌️plugin-modules/🪺️nest/🧾️receipt.json": component,
            "🔌️plugin-modules/🪺️nest/🧾️transpile.json": transpile,
            "🔌️plugin-modules/🪺️nest/loader.js": "export const loader = true;",
        })
        (directory / "🔌️plugin-modules/🪺️nest" / f"{part}.gz.bin").write_bytes(gzip.compress(core, mtime=0))
    write(site, {
        "definition.json": json.dumps({"icon": "icon.svg", "editors": [{"picture": "2d.svg"}, {"picture": "3d.svg"}]}),
        **{asset: '<svg xmlns="http://www.w3.org/2000/svg"/>' for asset in ("icon.svg", "2d.svg", "3d.svg")},
    })
    subprocess.run(
        [sys.executable, str(here / "assemble.py"), str(two), str(three), str(stage), str(site / "definition.json")],
        env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1"}, check=True, stdout=subprocess.PIPE,
    )
    witness = lambda variant: {"version": 1, "variant": variant,
        "owner": f"os-dev:local-site-candidate:{variant}:react",
        "nativeCores": [{"pluginId": "nest", "file": part, "bytes": len(core), "sha256": core_digest}]}
    for native in ((), (witness("nest2d"),)):
        try:
            verify(stage, source_digest, component_digest, two, three, native)
        except ValueError:
            pass
        else:
            raise AssertionError("release accepted missing native witnesses")
    for scenario in json.loads((here / "native-core-witness.json").read_text()):
        witness = lambda variant: {"version": 1, "variant": variant,
            "owner": f"os-dev:local-site-candidate:{variant}:react",
            "nativeCores": [{"pluginId": "nest", "file": part, "bytes": len(core), "sha256": core_digest}]}
        native = [witness("nest2d"), witness("nest3d")]
        rows = native[1]["nativeCores"]
        case = scenario["case"]
        if case == "raw-hash":
            rows[0].update(bytes=len(raw_core), sha256=raw_core_digest)
        elif case == "missing-core":
            rows.clear()
        elif case == "duplicate-core":
            rows.append(rows[0].copy())
        elif case == "other-component":
            rows.append({**rows[0], "pluginId": "unrelated"})
        elif case == "wrong-variant":
            native[1]["variant"] = "nest2d"
        with sqlite3.connect(":memory:") as oracle:
            oracle.executescript("create table expected(name, length, sha); create table observed(name, length, sha);")
            oracle.execute("insert into expected values (?, ?, ?)", (part, len(core), core_digest))
            oracle.executemany("insert into observed values (?, ?, ?)", [
                (row["file"], row["bytes"], row["sha256"]) for row in rows if row["pluginId"] == "nest"
            ])
            same = oracle.execute("""
                select (select count(*) from expected) = (select count(*) from observed)
                   and not exists(select * from expected except select * from observed)
            """).fetchone()[0]
            assert bool(same and native[1]["variant"] == "nest3d") == scenario["allowed"], scenario
        try:
            count = verify(stage, source_digest, component_digest, two, three, native)
            accepted = count == 1
        except ValueError:
            accepted = False
        assert accepted == scenario["allowed"], scenario
    print("Six external native-core witness cases match SQLite and the complete verifier")

print("Complete synthetic Pages assembly verified against both independently supplied output roots")

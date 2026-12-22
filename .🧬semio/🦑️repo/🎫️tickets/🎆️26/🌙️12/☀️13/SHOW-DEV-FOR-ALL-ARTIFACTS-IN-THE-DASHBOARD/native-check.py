from pathlib import Path
import json
import os
import sqlite3
import subprocess

workspace = Path.cwd()
temporary = Path(__file__).parent / "🗑️generated"
inventory = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📚️inventory/📦️packages/🦀️rust"
temporary.mkdir(exist_ok=True)
(temporary / "Cargo.toml").write_text(
    '[workspace]\n[package]\nname = "dashboard-catalog-probe"\nversion = "0.1.0"\nedition = "2021"\n'
    "[dependencies]\nsemio-framework-repo-dashboard-inventory = { path = "
    + json.dumps(inventory.as_posix(), ensure_ascii=False)
    + ' }\nserde_json = "1"\n[[bin]]\nname = "dashboard-catalog-probe"\npath = "../native-projection.rs"\n',
    encoding="utf-8",
)
environment = dict(os.environ)
environment.pop("SEMIO_PLUGIN_CATALOG", None)
rust = subprocess.run(
    ["repo", "cargo", "--store=isolated", "--configuration=prototype", "--parallelism=1",
     "--", "run", "--manifest-path", str(temporary / "Cargo.toml")],
    stdout=subprocess.PIPE, text=True, env=environment,
)
if rust.returncode:
    raise SystemExit(rust.stdout or rust.returncode)
native = json.loads(rust.stdout)
owner = json.loads((workspace / "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json").read_text())
catalog = workspace / owner["outputRoot"]
playgrounds = json.loads((catalog / "🚀️playgrounds.json").read_text())
plugins = json.loads((catalog / "🔌️plugins.json").read_text())
with sqlite3.connect(":memory:") as db:
    db.executescript("""
        CREATE TABLE catalog(variant TEXT PRIMARY KEY, plugin TEXT NOT NULL, react INTEGER CHECK(react BETWEEN 1 AND 65535), wgpu INTEGER CHECK(wgpu BETWEEN 1 AND 65535));
        CREATE TABLE dashboard(variant TEXT PRIMARY KEY);
        CREATE TABLE plugin(id TEXT PRIMARY KEY, role TEXT NOT NULL);
    """)
    db.executemany("INSERT INTO catalog VALUES(?,?,?,?)", [
        (r["variant"], r["pluginId"], r["ports"]["react"], r["ports"]["wgpu"]) for r in playgrounds
    ])
    db.executemany("INSERT INTO dashboard VALUES(?)", ((variant,) for variant in native))
    db.executemany("INSERT INTO plugin VALUES(?,?)", ((r["pluginId"], r["role"]) for r in plugins))
    assert db.execute("SELECT variant FROM catalog EXCEPT SELECT variant FROM dashboard").fetchall() == []
    assert db.execute("SELECT variant FROM dashboard EXCEPT SELECT variant FROM catalog").fetchall() == []
    assert db.execute("SELECT id FROM plugin WHERE role='plugin' EXCEPT SELECT plugin FROM catalog").fetchall() == []
    print(db.execute("SELECT count(*), count(DISTINCT plugin) FROM catalog").fetchone())
    print(db.execute("SELECT * FROM catalog WHERE variant IN ('raster', 'stdio-xlsx') ORDER BY variant").fetchall())

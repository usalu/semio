"""🧪 Compare archived residency lifecycles against the SQLite oracle and instrument allocations."""
import csv
from hashlib import sha256
import json
from pathlib import Path
import shutil
import sqlite3
import subprocess
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
fixture = ticket / "canvas-raster-residency-reuse-dec13.csv"
archive = generated / "wgpu-mounted-canvas-raster-residency-dec13.zip"
capture = generated / "wgpu-mounted-canvas-raster-jpeg-admitted-dec13-texture-owners-dependencies-peer.zip"

def ledger(source):
    text = source.decode()
    return text[text.index("pub const RASTER_TEXTURE_TABLE_CAPACITY"):text.index("pub(super) fn raster_texture_bytes")]

def expected(rows):
    db = sqlite3.connect(":memory:")
    db.executescript("""
        create table entries (role text, key text, primary key (role, key));
        create table turn (witness integer primary key, sealed integer not null default 0);
    """)
    result = []
    for row in rows:
        kind, witness, key = row["action"], int(row["witness"]), row["key"]
        active = db.execute("select witness,sealed from turn").fetchone()
        accepted = True
        if kind == "begin" and not active:
            db.execute("insert into turn(witness) values(?)", (witness,))
        elif kind == "publish" and active == (witness, 0):
            db.execute("insert or ignore into entries values('candidate',?)", (key,))
        elif kind == "seal" and active and active[0] == witness:
            db.execute("update turn set sealed = 1")
        elif kind == "commit" and active == (witness, 1) and not db.execute("select 1 from entries where role = 'previous'").fetchone():
            db.execute("update entries set role = 'previous' where role = 'committed'")
            db.execute("update entries set role = 'committed' where role = 'candidate'")
            db.execute("delete from turn")
        elif kind == "abort" and (not active or active[0] == witness):
            db.execute("delete from entries where role = 'candidate'")
            db.execute("delete from turn")
        elif kind == "release":
            db.execute("delete from entries where role = 'previous'")
        elif kind == "remove":
            db.execute("delete from entries where key = ?", (key,))
        elif kind == "clear":
            db.execute("delete from entries")
            db.execute("delete from turn")
        else:
            accepted = False
        counts = dict(db.execute("select role,count(*) from entries group by role").fetchall())
        protected = {key for key, in db.execute("select distinct key from entries")}
        result.append([int(accepted), *[counts.get(role, 0) for role in ("committed","candidate","previous")],
                       *[int(key in protected) for key in ("old","shared","later","last")]])
    db.close()
    return result

with ZipFile(archive) as staged, ZipFile(capture) as peer:
    manifest = json.loads(staged.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    path, = (name for name in manifest["outputs"] if name.endswith("🔑️texture-keys-ledger-and-registry/🦀️.rs"))
    previous_hash = manifest["bases"][path]
    assert not guard["guardFailures"] and guard["effective"][path]["sha256"] == previous_hash
    baseline = peer.read("peer/" + previous_hash)
    updated = staged.read("tree/" + path)
    assert sha256(baseline).hexdigest() == previous_hash and sha256(updated).hexdigest() == manifest["outputs"][path]

with fixture.open() as file:
    rows = expected(csv.DictReader(file))

with TemporaryDirectory(prefix="raster-residency-", dir=generated) as scratch:
    work = Path(scratch)
    (work / "baseline.rs").write_text(ledger(baseline))
    (work / "staged.rs").write_text(ledger(updated))
    shutil.copyfile(fixture, work / "operations.csv")
    shutil.copyfile(ticket / "canvas-raster-residency-ledger-run-dec13.rs", work / "run-ledger.rs")
    entry = work / "main.rs"
    shutil.copyfile(ticket / "canvas-raster-residency-allocator-dec13.rs", entry)
    exe = work / "ledger"
    rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
    subprocess.run([rustc, "--edition=2021", "-C", "opt-level=2", "-A", "dead_code",
                    str(entry),
                    "-o", str(exe)], check=True)
    observed = subprocess.check_output([str(exe)], text=True)

coverage = {"baseline": set(), "staged": set()}
totals = {"baseline": [0, 0], "staged": [0, 0]}
for line in csv.reader(observed.splitlines()):
    name, index, *values = line
    index = int(index)
    *state, allocated, released = map(int, values)
    assert index not in coverage[name] and state == rows[index], (name, index, state, rows[index])
    coverage[name].add(index)
    totals[name][0] += allocated
    totals[name][1] += released
assert all(len(exercised) == len(rows) for exercised in coverage.values())
assert totals["baseline"][0] > 0 and totals["baseline"][1] > 0
assert totals["staged"] == [0, 0], totals
print(json.dumps({"transitions": len(rows), "bytes": totals, "oracle": "SQLite"}))

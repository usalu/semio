from pathlib import Path
import json
import re
import sqlite3

base = Path("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any")
fixture = json.loads((base / "🧪️tests/🪞️mirrors/command-splits.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table expected (kind text, role text, dependency text, primary key(kind,role,dependency))")
db.execute("create table actual (kind text, role text, dependency text, primary key(kind,role,dependency))")
for kind, directory in [("media", "📤️media"), ("paint", "🖌️paint")]:
    expected = fixture[kind]
    text = (base / "✏️editor/🎮️commands" / directory / "📦️packages/🦀️rust/Cargo.toml").read_text()
    assert re.search(r'^name\s*=\s*"' + re.escape(expected["package"]) + r'"\s*$', text, re.M)
    assert re.search(r'^path\s*=\s*"../../🦀️.rs"\s*$', text, re.M)
    section = None
    for line in text.splitlines():
        if line.startswith("["):
            section = {"[dependencies]": "normal", "[dev-dependencies]": "dev"}.get(line)
        elif section and re.match(r'^[-_A-Za-z0-9]+\s*=', line):
            db.execute("insert into actual values (?,?,?)", (kind, section, line.split("=", 1)[0].strip()))
    for role in ("normal", "dev"):
        db.executemany("insert into expected values (?,?,?)", ((kind, role, name) for name in expected[role]))
assert not db.execute("select * from expected except select * from actual").fetchall()
assert not db.execute("select * from actual except select * from expected").fetchall()
print("SQLite confirms both command package identities and exact normal/dev dependency rosters")

import json
import os
import re
import sqlite3
import subprocess
from pathlib import Path

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
fixture = json.loads((ticket / "original-query-routes.json").read_text(encoding="utf-8"))
catalog = root / "🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🗜️guest-codec/native-query.rs"
source = catalog.read_text(encoding="utf-8")
constants = re.findall(r'const PAIR_(?:KIND|SCHEMA): &str = "[^"]+";', source)
selector = re.search(r"pub fn requires_protected_original_query\(&self\) -> bool \{[^}]+\}", source).group()
probe = '''
struct Identity { artifact_kind: &'static str, artifact_schema: &'static str }
struct VerifiedNativeArtifactCodec { identity: Identity }
''' + "\n".join(constants) + f'''
impl VerifiedNativeArtifactCodec {{ {selector} }}
fn main() {{
    let pairs = {json.dumps([[row["kind"], row["schema"]] for row in fixture])};
    for [artifact_kind, artifact_schema] in pairs {{
        let codec = VerifiedNativeArtifactCodec {{ identity: Identity {{ artifact_kind, artifact_schema }} }};
        println!("{{}}", if codec.requires_protected_original_query() {{ "retained-job" }} else {{ "absent" }});
    }}
}}
'''
out = ticket / "🗑️generated"
out.mkdir(exist_ok=True)
rust = out / "query-routes.rs"
binary = out / ("query-routes.exe" if os.name == "nt" else "query-routes")
rust.write_text(probe, encoding="utf-8")
subprocess.run(["rustc", "--edition=2024", str(rust), "-o", str(binary)], check=True)
actual = subprocess.check_output([str(binary)], text=True).splitlines()
with sqlite3.connect(":memory:") as sql:
    sql.execute("create table declared (kind text, schema text, route text, primary key (kind, schema))")
    protected = [row for row in fixture if row["route"] == "retained-job"]
    sql.executemany("insert into declared values (:kind, :schema, :route)", protected)
    observed = [sql.execute("select coalesce((select route from declared where kind=? and schema=?), 'absent')",
                           (row["kind"], row["schema"])).fetchone()[0] for row in fixture]
expected = [row["route"] for row in fixture]
assert actual == expected == observed, (actual, expected, observed)
print(f"PASS production Rust query selection and independent SQLite lookup on {len(fixture)} routes")

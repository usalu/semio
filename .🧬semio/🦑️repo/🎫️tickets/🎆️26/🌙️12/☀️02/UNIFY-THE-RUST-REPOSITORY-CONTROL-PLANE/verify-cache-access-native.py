"""Exercise the native public cache status model using its registered Cargo artifacts."""
import json
from pathlib import Path
import sqlite3
import subprocess
import sys

root=Path.cwd()
ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/📊️status"
cases=json.loads((source/"🧪️tests/🔣️cases.json").read_bytes())["probeAccess"]
with sqlite3.connect(":memory:") as db:
    for row in cases:
        query="""WITH a(v) AS (SELECT CASE WHEN value IN (200,404) THEN 1 WHEN value IN (401,403) THEN 0 END FROM json_each(?))
                 SELECT CASE WHEN MIN(v)=0 THEN 0 WHEN COUNT(v)=COUNT(*) AND COUNT(*)>0 THEN 1 END FROM a"""
        assert db.execute(query,(json.dumps(row["codes"]),)).fetchone()[0]==row["aggregate"]
deps=generated/"entry/debug/deps"
compiler=Path(sys.argv[1])
args=[compiler,"--test","--edition=2021","-Cdebuginfo=0","-L","dependency="+str(deps)]
for name in ("semio_framework_pack_json","semio_framework_repo_metrics","semio_framework_schema_validator"):
    path=max(deps.glob("lib"+name+"-*.rlib"),key=lambda p:p.stat().st_mtime)
    args+=["--extern",name+"="+str(path)]
exe=generated/"routes/cache-access-native-test"
subprocess.run([*args,source/"🦀️.rs","--crate-name","cache_access","-o",exe],check=True)
subprocess.run([exe],check=True)
print("SQLite independently reproduced",len(cases),"protocol aggregates")

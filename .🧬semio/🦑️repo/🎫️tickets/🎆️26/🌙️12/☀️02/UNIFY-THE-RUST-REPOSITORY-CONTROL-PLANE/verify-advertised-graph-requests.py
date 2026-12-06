"""🧭 Verify each reported Rust graph request against independent SQLite JSON extraction."""
from pathlib import Path
import json,sqlite3,subprocess,sys
binary,root=map(Path,sys.argv[1:])
build=root/'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'
fixture=(build/'⌨️command/🧭️selection/🧪️tests/native-graph-requests.json').read_text()
catalog=(build/'⚙️operations/🔣️catalog.json').read_text()
db=sqlite3.connect(':memory:')
public=subprocess.check_output([binary,'doctor','--build-routes','--json','--lang=en'],cwd=root,text=True)
reported=[row["operation"] for row in json.loads(public)["operations"]]
authored=[row["name"] for row in json.loads(catalog)["operations"]]
assert len(reported)==len(set(reported)) and len(authored)==len(set(authored))
assert set(reported)==set(authored) and set(json.loads(fixture))<=set(authored)
checks=list(db.execute("""
SELECT json_extract(r.value,'$.operation'),json_extract(r.value,'$.nativeGraphRequests'),
coalesce(json_extract(c.value,'$.nativeGraphRequests'),'[]'),coalesce(f.value,'[]')
FROM json_each(?, '$.operations') r JOIN json_each(?, '$.operations') c
ON json_extract(c.value,'$.name')=json_extract(r.value,'$.operation')
LEFT JOIN json_each(?) f ON f.key=json_extract(c.value,'$.name')
""",(public,catalog,fixture)))
assert len(checks)==len(authored)
for op,observed,declared,expected in checks:
    assert observed==declared==expected,(op,observed,declared,expected)
print(json.dumps({"operations":len(checks),"selectedNative":len(json.loads(fixture)),"matches":True}))

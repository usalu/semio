"""🧭 Verify each reported Rust graph request against independent SQLite JSON extraction."""
from pathlib import Path
import sqlite3,subprocess,sys
binary,root=map(Path,sys.argv[1:])
build=root/'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'
fixture=(build/'⌨️command/🧭️selection/🧪️tests/native-graph-requests.json').read_text()
catalog=(build/'⚙️operations/🔣️catalog.json').read_text()
db=sqlite3.connect(':memory:')
public=subprocess.check_output([binary,'doctor','--build-routes','--json','--lang=en'],cwd=root,text=True)
for op,observed,declared,expected in db.execute("""
SELECT json_extract(r.value,'$.operation'),json_extract(r.value,'$.nativeGraphRequests'),
coalesce(json_extract(c.value,'$.nativeGraphRequests'),'[]'),coalesce(f.value,'[]')
FROM json_each(?, '$.operations') r JOIN json_each(?, '$.operations') c
ON json_extract(c.value,'$.name')=json_extract(r.value,'$.operation')
LEFT JOIN json_each(?) f ON f.key=json_extract(c.value,'$.name')
""",(public,catalog,fixture)):
    assert observed==declared==expected,(op,observed,declared,expected)
print('All advertised operation graph request families agree')

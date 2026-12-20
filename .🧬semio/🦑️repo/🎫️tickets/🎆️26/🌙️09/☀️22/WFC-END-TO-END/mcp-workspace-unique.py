import json, sqlite3, sys
from pathlib import Path
fixture=json.loads(Path(__file__).with_name("mcp-workspace-unique.json").read_text())
db=sqlite3.connect(":memory:")
failed=[]
for item in fixture["checks"]:
    text=Path(item["path"]).read_text()
    python_count=sum(item["line"] in line for line in text.splitlines())
    sqlite_count=db.execute("select (length(?) - length(replace(?, ?, ''))) / length(?)",(text,text,item["line"],item["line"])).fetchone()[0]
    if python_count != item["count"] or sqlite_count != item["count"]: failed.append((item["path"],item["line"],python_count,sqlite_count))
print(json.dumps({"checks":len(fixture["checks"]),"failed":failed},ensure_ascii=False))
sys.exit(bool(failed))

import difflib
import json
from pathlib import Path

ticket=Path(__file__).parent
base=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🧾️stage-completion")
changes=[]
fixture=base/"🔣️.json"
old=fixture.read_text()
rows=json.loads(old)
assert not any(row["change"]=="unrelated" for row in rows)
rows.insert(1,{"name":"unrelated workspace drift","exit":0,"change":"unrelated","result":"applied"})
changes.append((fixture,old,json.dumps(rows,ensure_ascii=False,indent=2)+"\n"))
test=base/"🟦️.ts"
old=test.read_text()
anchor='   if(row.change==="digest")writeFileSync(f.input,"changed");\n'
assert old.count(anchor)==1
changes.append((test,old,old.replace(anchor,anchor+'   if(row.change==="unrelated")writeFileSync(join(f.root,"unrelated-input"),"changed");\n')))
oracle=base/"🐍️.py"
old=oracle.read_text()
needle='case["change"] == "none"'
assert old.count(needle)==1
changes.append((oracle,old,old.replace(needle,'case["change"] in ("none", "unrelated")')))
patch=[]
for path,old,new in changes:
    patch.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
ticket.joinpath("ready-unrelated-test.patch").write_text("".join(patch))
print("staged unrelated-drift completion regression")

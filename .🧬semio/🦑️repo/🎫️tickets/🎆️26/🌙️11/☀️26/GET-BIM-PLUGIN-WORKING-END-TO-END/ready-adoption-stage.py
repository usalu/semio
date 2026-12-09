import difflib
from pathlib import Path

path=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts")
original=path.read_text()
line=' if(input.yield===true&&stale>=0&&input.repo)return act("idle",-1,null,P.idlePollMilliseconds);\n'
anchor=' if(input.inflight!==null)return act("run",index,null,0);\n'
assert original.count(line)==1 and original.count(anchor)==1
changed=original.replace(line,"").replace(anchor,anchor+line)
patch=difflib.unified_diff(original.splitlines(keepends=True),changed.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path))
Path(__file__).with_name("ready-adoption-order.patch").write_text("".join(patch))
print("staged inflight adoption before yield")

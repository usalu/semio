"""📦 Stage and verify changed affected-planner inputs on the private physical checkout."""
from hashlib import sha256
from pathlib import Path
import json,sys
root=Path.cwd();stage=Path(sys.argv[1]).resolve();base=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build')
paths=['🔧️tools/🐙️semio/🔌️backend/🟦️.ts','🕸️graph/🔍️projection/📡️worker/🟦️.ts','🕸️graph/🔍️projection/📡️worker/🔣️.json','⚙️operations/🔣️catalog.json','🧭️selection/📥️options/🟦️.ts','🧭️selection/🏃️run-many/🧬️schema/🔣️.json','🧭️selection/🟦️.ts']
rows={}
for name in paths:
 path=base/name;source=root/path;target=stage/path;before=source.read_bytes();target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(before);after=source.read_bytes();assert before==after==target.read_bytes(),path;rows[str(path)]=sha256(before).hexdigest()
print(json.dumps(rows,ensure_ascii=False))

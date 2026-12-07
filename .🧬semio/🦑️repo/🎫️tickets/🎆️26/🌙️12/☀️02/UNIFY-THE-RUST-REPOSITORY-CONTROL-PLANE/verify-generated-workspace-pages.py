"""📖 Compare every compiled workspace help page with the independent registry renderer."""
from pathlib import Path
import hashlib
import json
import re
import subprocess
import sys

generated=Path(__file__).resolve().parent/"🗑️generated"
path=Path(sys.argv[1])
source=path.read_text()
start=source.index("fn workspace_help_page")
stop=source.index("    _ => None,",start)
table={}
for line in source[start:stop].splitlines()[1:]:
    lhs,rhs=line.strip().split(" => Some(",1)
    command,language=json.loads("["+lhs[1:-1]+"]")
    literal=re.sub(r"\\u\{([a-fA-F0-9]+)\}",lambda match:json.dumps(chr(int(match[1],16)))[1:-1],rhs[:-2])
    assert (command,language) not in table
    table[command,language]=json.loads(literal)
registry=next(Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/📚*/🎛*/🗂*/🟦*.ts"))
js="import {rootCommandRegistryV1,renderRootCommandHelpV1} from "+json.dumps(str(registry))+";const r=rootCommandRegistryV1();console.log(JSON.stringify(r.commands.filter(c=>c.id!==\"repo\").flatMap(c=>r.languages.map(l=>[c.id,l,renderRootCommandHelpV1(r,c.id,l)]))))"
expected={(c,l):p for c,l,p in json.loads(subprocess.check_output(["repo","--lang=en","tools","exec","--light","bun","--","-e",js]))}
assert table==expected
report={"pages":len(table),"sha256":hashlib.sha256(path.read_bytes()).hexdigest(),"commands":sorted({c for c,l in table})}
(generated/"routes/explicit-workspace-generator.json").write_text(json.dumps(report,indent=2))
print(json.dumps(report))

"""🎯 Compare native revision decisions with the independently authored Git process corpus."""
from pathlib import Path
import json,subprocess,sys
ticket=Path(__file__).resolve().parent
root=next(p for p in ticket.parents if (p/'Cargo.toml').exists())
build=next(root.glob('🧰*/🛍*/🦑*/🔨*/📚*/🏗*build'))
policy=json.loads(next(build.glob('🕸*/🔍*/📡*/🔣️.json')).read_bytes())['definitions']['Worker']['const']
source=json.loads(next(build.glob('🧭*/🧪*/🔣️.json')).read_bytes())
cases=json.loads(next(build.glob('🧭*/🏃*/🧪*/changed-revisions.json')).read_bytes())
for row in source['tasks']:
 if row['args'][0]!='affected':continue
 commands=row['git'];diff=next((x for x in commands if 'diff' in x),[])
 cases.append({'argv':row['args'][1:],'revisions':diff[6:],'untracked':any('ls-files' in x for x in commands)})
for row in cases:
 p=subprocess.run([sys.argv[1],policy['argument']],input=json.dumps({'version':1,'operation':'affected-git-query','argv':row['argv']}).encode(),capture_output=True,timeout=4)
 assert p.returncode==0,(row,p.returncode)
 assert json.loads(p.stdout)=={'version':1,'query':{'revisions':row['revisions'],'untracked':row['untracked']}}
print(len(cases),'typed changed-file query decisions')

"""🐍️ Independently checks nested Cargo argument ownership and ordering."""
import json
from pathlib import Path

root=Path.cwd()
fixture=root/'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/🧪️tests/workspace-arguments.json'
v=json.loads(fixture.read_text(encoding='utf8'))
owners={p['package']:p.get('workspace','Cargo.toml') for p in v['packages']}
groups={}
for part in v['parts']:
    groups.setdefault(owners[part['package']],[]).append(part)
actual=[]
for workspace,parts in groups.items():
    command=['cargo','--store=shared','--configuration=prototype','--','test']
    if workspace!='Cargo.toml': command.extend(['--manifest-path',workspace])
    for name in dict.fromkeys(part['package'] for part in parts): command.extend(['-p',name])
    command.extend(['--lib','--no-fail-fast','--'])
    command.extend(dict.fromkeys(f for part in parts for f in part['filters']))
    command.append('--exact')
    actual.append({'workspace':workspace,'args':command})
assert actual==v['expected'],json.dumps({'actual':actual,'expected':v['expected']},ensure_ascii=False)
print('workspace routing oracle: 3 groups passed')

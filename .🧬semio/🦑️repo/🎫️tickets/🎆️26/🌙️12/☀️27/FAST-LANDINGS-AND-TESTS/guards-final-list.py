"""🧾️ Writes `test-guards-a-final-list.md` from the logs of the night: every test file with its last run on the stage, reds with live's verdict."""
import json,os,re
G='🗑️generated/'
def runs(f):
    o={}
    if not os.path.exists(G+f):return o
    t=open(G+f,encoding='utf8',errors='replace').read()
    for x in re.split(r'^\[stage\] \(\d+/\d+\) ',t,flags=re.M)[1:]:
        p=x.split('\n')[0].strip();a=re.findall(r'^ *(\d+) pass$',x,re.M);b=re.findall(r'^ *(\d+) fail$',x,re.M);n=int(b[-1]) if b else None
        o[p]=(int(a[-1]) if a else None,n,[re.sub(r' \[[\d.]+m?s\]$','',l[7:]) for l in x.split('\n') if l.startswith('(fail) ')] if n else [])
    return o
old={l.strip()[4:].strip() for f in('reds-guards.txt','reds-guards-a.txt') for l in open(G+f,encoding='utf8') if l.strip().startswith('OLD ')}
old.add('oracle: every fixed Linux unit and launch script is checked by an independent python implementation (unit carries no class, script carries the declared class and execs)')
last={}
for f,w in(('guards.log','whole stage, 04:18'),('guards-a.log','this stage, 04:36'),('guards-worker.log','this stage, last text')):
    for p,v in runs(f).items():last[p]=(v,w)
last={p:x for p,x in last.items() if '🧯️machine-commands/' not in p}
green=[p for p,(v,_) in last.items() if v[1]==0 and v[0]];red=[p for p,(v,_) in last.items() if v[1]];none=[p for p in last if p not in green and p not in red]
new=[(p,c) for p in red for c in last[p][0][2] if c not in old]
d=json.load(open(os.path.expanduser('~/.local/share/semio/test-guards-a-stage/stage.json')))
o=f'# 🧾️ `test-guards-a-stage`: final list\n\n{len(d["bases"])} files, {len(d["deletes"])} deletes. {len(last)} test files: {len(green)} green, {len(red)} with reds, {len(none)} without a result. Cases red and not proven old: {len(new)}.\n'
for h,l in(('Green',green),('With reds',red),('No result',none)):
    o+=f'\n## {h}\n\n'
    for p in sorted(l):
        v,w=last[p];o+=f'- `{p}`: {v[0]} green, {v[1]} red ({w})\n'+''.join(f'  - {"old" if c in old else "NEW"}: {c}\n' for c in v[2])
open('test-guards-a-final-list.md','w',encoding='utf8').write(o)
print(o.split('\n')[2]);[print('NEW',p[-70:],c[:140]) for p,c in new];[print('NONE',p[-90:]) for p in none]

"""🔗️ Test files that directly import a program file a stage changes, per file, nearest first; and the choice of at most two per file when all together are too many. Usage: python3 -I direct-importers.py <stage> <declared.json> <maximum>"""
import json,os,re,subprocess,sys
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/')+sys.argv[1]+'/';d=json.load(open(S+'stage.json'));declared=set(json.load(open(sys.argv[2]))['declared']);limit=int(sys.argv[3])
prog=[p for p in d['bases'] if p not in d['deletes'] and '/🧪️tests/' not in p and p.endswith(('.ts','.mjs','.json'))]
IMP=re.compile(r'''(?:from|import|require)\s*\(?\s*["'](\.{1,2}/[^"']+)["']''');hits={p:[] for p in prog}
out=subprocess.run(['git','-c','core.quotepath=false','ls-files','-z','🧰️framework/🛍️products/🦑️repo','🧰️framework/🔨️modules'],cwd=R,capture_output=True).stdout.decode().split('\0')
tests=[p for p in out if '/🧪️tests/' in p and p.endswith(('.ts','.mjs')) and '/node_modules/' not in p]
for t in tests:
    try: s=open(S+'tree/'+t if os.path.exists(S+'tree/'+t) else R+t,encoding='utf8').read()
    except OSError: continue
    if 'bun:test' not in s and 'node:test' not in s and 'vitest' not in s: continue
    for m in set(IMP.findall(s)):
        q=os.path.normpath(os.path.join(os.path.dirname(t),m))
        if q in hits: hits[q].append(t)
far=lambda p,t:len(os.path.relpath(t,os.path.dirname(p)).split('/'));every={t for v in hits.values() for t in v if t not in declared};print('changed program files',len(prog),'| tests that import one directly, not declared:',len(every))
pick=set()
for p,v in hits.items():
    v=sorted((t for t in v if t not in declared),key=lambda t:(far(p,t),t));print(f"  {len(v):3} {p[-70:]}");pick|=set(v if len(every)<=limit else v[:2])
print('chosen',len(pick));[print('   ',p.replace('🧰️framework/🛍️products/🦑️repo/🔨️modules/','M/').replace('🧰️framework/🔨️modules/','F/')) for p in sorted(pick)];json.dump(sorted(pick),open('🗑️generated/direct-importers.json','w'),ensure_ascii=False)

#!/usr/bin/env python3
"""Proves that the partitions of typecheck-partitions.py cover every file the root inventory of `repo typecheck` names, minus what tsconfig.json excludes and git ignores.
usage: typecheck-coverage.py <out-dir> [limit]  (reads <out-dir>/root-inventory.json, a JSON list of paths from `repo typecheck --dry-run --json --no-importers .`)"""
import json,os,re,subprocess,sys,fnmatch
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import importlib.util
spec=importlib.util.spec_from_file_location('tp',os.path.join(os.path.dirname(os.path.abspath(__file__)),'typecheck-partitions.py'));tp=importlib.util.module_from_spec(spec);spec.loader.exec_module(tp)
out=sys.argv[1];limit=int(sys.argv[2]) if len(sys.argv)>2 else 1500
cfg=json.load(open('tsconfig.json'))
def rx(g):
    g=g.rstrip('/')
    p=re.escape(g).replace('\\*\\*/','(?:.*/)?').replace('\\*\\*','.*').replace('\\*','[^/]*')
    return re.compile('^'+p+'(?:/.*)?$')
excl=[rx(g) for g in cfg['exclude']]
def excluded(f):return any(r.match(f) for r in excl)
inv=json.load(open(os.path.join(out,'root-inventory.json'),encoding='utf8'))
ignored=subprocess.run(['git','check-ignore','--stdin','-z'],input='\0'.join(inv),capture_output=True,text=True).stdout.split('\0')
ignored=set(x for x in ignored if x)
want={f for f in inv if not excluded(f) and f not in ignored}
union=set();per=[]
for i,(c,paths) in enumerate(tp.plan(limit)):
    r=subprocess.run(['repo','typecheck','--dry-run','--json','--no-importers','--language=en','--']+paths,capture_output=True,text=True)
    s=r.stdout;a=s.find('{');d=json.loads(s[a:s.rindex('}')+1]);t=set(d['touched']);union|=t;per.append((i,len(t)))
missing=sorted(want-union);extra=sorted(union-want)
json.dump({'inventory':len(inv),'excluded_or_ignored':len(inv)-len(want),'wanted':len(want),'covered':len(union),'missing':missing,'extra':extra,'partitions':per},open(os.path.join(out,'coverage.json'),'w',encoding='utf8'),ensure_ascii=False,indent=1)
print('inventory',len(inv),'wanted',len(want),'covered',len(union),'missing',len(missing),'extra',len(extra))
for m in missing[:30]:print('MISSING',m)

"""🧷️ Type errors in direct importers of a stage's files, read from the compiler's incremental records, and which of them a record from before did not have. Usage: python3 -I importer-errors.py <stage> <records with the stage, comma separated> <records before, comma separated>"""
import json,os,sys
T=os.path.expanduser('~/Library/Caches/semio/typecheck/');stage=json.load(open(os.path.expanduser('~/.local/share/semio/')+sys.argv[1]+'/stage.json'))['bases']
def text(m):
    while isinstance(m,dict): m=m.get('messageText','')
    return str(m)
def read(rel):
    f=T+rel;j=json.load(open(f));n=[]
    for x in j['fileNames']:
        p=os.path.normpath(os.path.join(os.path.dirname(f),x));i=min((p.find(k) for k in ('/🧰️framework/','/✏️s/','/🌎️hub/','/.storybook/') if p.find(k)>=0),default=-1);n.append(p[i+1:] if i>=0 else p)
    refs={n[a-1]:{n[b-1] for b in j['fileIdsList'][l-1]} for a,l in j['referencedMap']};errors={}
    for e in j['semanticDiagnosticsPerFile']:
        if isinstance(e,list): errors.setdefault(n[e[0]-1],[]).extend((d['code'],text(d['messageText'])[:220]) for d in e[1])
    return n,refs,errors
now=[read(r) for r in sys.argv[2].split(',')];old=[read(r) for r in sys.argv[3].split(',')]
before={(f,c,m) for _,_,e in old for f,l in e.items() for c,m in l};known={f for n,_,_ in old for f in n};seen=set();total=set()
for n,refs,e in now:
    print('files',len(n),'with errors',len(e),'errors',sum(map(len,e.values())))
    for f,l in e.items():
        for c,m in l:
            total.add((f,c,m))
            hit=sorted(refs.get(f,set())&set(stage))
            if f not in stage and hit: seen.add((f,c,m,hit[0]))
new=[x for x in sorted(seen) if x[:3] not in before]
print('distinct errors',len(total),'in direct importers',len(seen),'not in the record from before',len(new))
s=lambda p:p.split('🔨️modules/')[-1][-95:]
for f,c,m,h in new: print(s(f),'TS%d'%c,m[:200],'| imports',s(h),'' if f in known else '| file not in the record before')
rest=sorted(x for x in total if x not in before and x[0] not in stage and not any(x[:3]==y[:3] for y in seen))
print('errors in other files, not in the record from before:',len(rest))
for f,c,m in rest: print('  ',s(f),'TS%d'%c,m[:130],'' if f in known else '| file not in the record before')

"""🔎️ Reads the log of one `cargo carried --action=check` and says for every crate of the sent folder: checked, broken (with each error's code, text, file, line and the last change of that file on live), hidden (cargo never began it and a crate below it is broken) or not needed (never begun, nothing broken below it: an optional or test-only dependency). Works on the readable text, since the worker sends the JSON rows of finished crates only in part. A crate that cargo began and that is not among the broken counts as checked only when the whole call came to its own end. The last editor is not known here, only when the file last changed on the hub. Usage, from the checkout root: nice -n 19 python3 -I what-a-check-found.py <log> <folder>.crates.txt [--json=<file>]"""
import collections,json,os,re,sys,time
t=open(sys.argv[1],errors='replace').read();lines=t.split('\n');place=dict(l.split('\t') for l in open(sys.argv[2],encoding='utf8').read().split('\n') if l)
began=set(re.findall(r'(?m)^ +(?:Checking|Compiling) (\S+) v',t));broken=collections.OrderedDict((n,int(k)) for n,k in re.findall(r'(?m)^error: could not compile `([^`]+)`[^\n]*? due to (\d+) previous error',t))
for n in re.findall(r'(?m)^error: could not compile `([^`]+)`',t):broken.setdefault(n,1)
whole=bool(re.search(r'(?m)^ +Finished ',t)) or bool(broken) and 'cancelled while' not in t
E=[]
for i,l in enumerate(lines):
    m=re.match(r'error(?:\[(E\d+)\])?: (.*)',l)
    if not m or m[2].startswith('could not compile'):continue
    at=next((re.search(r'--> (.+?):(\d+):(\d+)',x) for x in lines[i+1:i+6] if '-->' in x),None);E.append((m[1] or '-',m[2][:200],os.path.normpath(at[1]) if at else None,int(at[2]) if at else None))
def live(f):
    if f is None:return None
    f=re.sub(r'^.*?/\.cache/f/w/\d+/t/','',f)
    if os.path.exists(f):return f
    hit=sorted({d+'/'+f for d in list(place.values())+[os.path.dirname(x.split('/📦️packages/')[0]) for x in place.values()]+[x.split('/🏅️standards/')[0] for x in place.values()] if os.path.exists(d+'/'+f)},key=len);return os.path.normpath(hit[0]) if hit else None
rows=[]
for code,text,f,line in dict.fromkeys(E):
    p=live(f);rows.append({'code':code,'text':text,'file':p or f,'line':line,'onLive':p is not None,'changed':time.strftime('%d.%m. %H:%M',time.localtime(os.stat(p).st_mtime)) if p else None})
seen=began|set(broken);need={}
for n,d in place.items():
    s=set();x=''
    for l in (open(d+'/Cargo.toml',errors='replace').read() if os.path.exists(d+'/Cargo.toml') else '').split('\n'):
        h=re.match(r'\[(.+)\]\s*$',l)
        if h:
            x=h[1];q=re.search(r'(?:^|\.)(?:build-)?dependencies\.["\']?([\w-]+)',x)
            if q and 'dev-' not in x:s.add(q[1])
        elif 'dev-' not in x and re.search(r'(^|\.)(build-)?dependencies$',x):
            q=re.match(r'["\']?([\w-]+)["\']?\s*[.=]',l)
            if q:s.add(q[1])
    need[n]=s&set(place)
over=collections.defaultdict(set)
for n,s in need.items():
    for d in s:over[d].add(n)
def above(b):
    s=set();q=[b]
    while q:
        for x in over[q.pop()]:
            if x not in s:s.add(x);q.append(x)
    return s
up={b:above(b)-seen for b in broken};hidden=sorted(set().union(*up.values())) if up else [];unneeded=sorted(set(place)-seen-set(hidden))
print(f"{len(place)} crates in the folder | checked {len((began-set(broken))&set(place)) if whole else 'unknown, the call did not end by itself'} | broken {len(broken)} | hidden behind a broken one {len(hidden)} | not needed {len(unneeded)} | outside crates {len(began-set(place))}")
for n,k in broken.items():print('BROKEN',n,k,'errors, hides',len(up[n]),'|',place.get(n,'?'))
for r in rows:print(f"  {r['code']} {r['file']}:{r['line']} | changed {r['changed'] or 'unknown'} | {r['text'][:140]}")
out=next((a[7:] for a in sys.argv if a.startswith('--json=')),None)
if out:json.dump({'broken':broken,'errors':rows,'hidden':hidden,'hides':{b:len(s) for b,s in up.items()},'notNeeded':unneeded,'whole':whole},open(out,'w'),ensure_ascii=False,indent=1)

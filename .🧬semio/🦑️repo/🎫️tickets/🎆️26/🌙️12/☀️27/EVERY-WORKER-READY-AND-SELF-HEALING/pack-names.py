"""🧩 The fourth gate, in the database: names a machine's area uses that live's sources do not have at all, and where they are defined: in the area itself, in the machine's other unsent files (then those must come too), or nowhere. Also the machine's non-area edits that the area needs, with their verdict. Writes `<m>-area-needs.json`. Usage: pack-names.py <m05> <area part>"""
import collections,json,os,re,sqlite3,sys,time,zlib
m,A=sys.argv[1:3];U=os.path.expanduser('~/.local/share/semio/');db=sqlite3.connect(U+m+'-unsent.sqlite');LIVE=set(open(U+'unsealed-2026-12-29/live-words.txt').read().split('\n'));T=lambda s:(zlib.decompress(r[0]) if (r:=db.execute('select z from texts where sha256=?',(s,)).fetchone()) else open(f'/Users/Shared/semio-store/v1/blobs/{s[:2]}/{s}','rb').read()).decode(errors='replace')
D=re.compile(r"^\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+|unsafe\s+|const\s+)*(?:fn|struct|enum|trait|type|mod|static|const|macro_rules!)\s+([A-Za-z_]\w{6,})|^\s*(?:export\s+)?(?:default\s+)?(?:async\s+)?(?:abstract\s+)?(?:const|let|function\*?|class|interface|type|enum)\s+([A-Za-z_]\w{6,})|^\s*(?:pub\s+)?([A-Za-z_]\w{6,})\s*[:({,=]",re.M);K=lambda t:set(re.findall(r'[A-Za-z_]\w{6,}',re.sub(r'//[^\n]*|"(?:[^"\\\n]|\\.)*"','',t),re.A));EN=re.compile(r'\benum\s+\w+[^{;]*\{([^}]*(?:\{[^}]*\}[^}]*)*)\}');AS=re.compile(r'\bas\s+([A-Za-z_]\w{6,})\s*[,;}]');LO=re.compile(r'(?:\blet\s+(?:mut\s+)?|\bfor\s+|\bref\s+|\|)[\[(]?\s*([a-z_]\w{6,})|[\[,(|]\s*(?:mut\s+)?([a-z_]\w{6,})\s*(?=[,\])|:])');F=lambda t:{y for z in D.findall(t) for y in z if y}|{w for b in EN.findall(t) for w in re.findall(r'[A-Za-z_]\w{6,}',b)}|set(AS.findall(t))|{y for z in LO.findall(t) for y in z if y}
use=collections.defaultdict(set);own=set();oth=collections.defaultdict(set);ver={}
for p,s,v in db.execute("select path,sha256,verdict from verdict where verdict in('new','clean','join','new-live-has-other') and path not like '%🎫️tickets%'").fetchall():
    if not p.endswith(('.rs','.ts','.tsx','.mjs')): continue
    t=T(s);ver[p]=v
    if A in p:
        for w in K(t)-LIVE: use[w].add(p)
        own|=F(t)
    else:
        for w in F(t)-LIVE: oth[w].add(p)
C=collections.Counter();need=collections.defaultdict(set);nowhere={}
for w,P in use.items():
    if w in own: C['defined in the area']+=1
    elif w in oth:
        C['defined in the machine\'s other files']+=1
        for f in oth[w]: need[f].add(w)
    else: C['nowhere']+=1;nowhere[w]=sorted(P)
json.dump({'needs':{f:{'verdict':ver[f],'names':sorted(w)} for f,w in need.items()},'nowhere':nowhere},open(f'{m}-area-needs.json','w'),ensure_ascii=False,indent=0)
print(time.strftime('%T'),'names of the area that live lacks',len(use),dict(C));print('other files needed',len(need),collections.Counter(ver[f] for f in need))
for f,w in sorted(need.items(),key=lambda x:-len(x[1]))[:40]: print('  ',ver[f],len(w),f[-115:],sorted(w)[:4])
print('nowhere:',[(w,len(p)) for w,p in sorted(nowhere.items(),key=lambda x:-len(x[1]))[:60]])

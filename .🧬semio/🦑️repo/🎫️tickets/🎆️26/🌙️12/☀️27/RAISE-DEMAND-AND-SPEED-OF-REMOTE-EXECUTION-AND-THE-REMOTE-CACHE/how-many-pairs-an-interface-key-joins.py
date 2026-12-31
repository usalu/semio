"""🔗️ Of the pairs of machines whose newest units of one slot have different keys (the pairs of `why-two-machines-differ.py`): how many would have equal keys if a dependency counted by its interface alone. Upper limit: every change inside a dependency is taken as invisible (blind); the true number is this times the share of changes that leave the interface alone. Input: the file of `collect-stored-units.py`. Usage: python3 -I how-many-pairs-an-interface-key-joins.py <units.jsonl> <hours>"""
import collections,hashlib,itertools,json,sys
sys.setrecursionlimit(50000);U=[json.loads(l) for l in open(sys.argv[1])];hours=float(sys.argv[2]);now=max(u['at'] or 0 for u in U);made={}
for u in U:
    for n,s in u['outs'].items():
        if n.endswith(('.rmeta','.rlib','.dylib','.semio-deps')):made.setdefault(s[:16],u)
W=[u for u in U if u['at'] and now-u['at']<hours*3600e3 and u['parts']];total=sum(u['cost'] or 0 for u in W)/1000
print(f"{len(W)} units stored in {hours:g} h, {total:.0f} s of compile time")
slots=collections.defaultdict(dict)
for u in sorted(W,key=lambda u:u['at']):slots[u['slot']][u['origin']]=u
P=[(o[a],o[b]) for o in slots.values() for a,b in itertools.combinations(sorted(o),2)]
sec=lambda r:sum(min(a['cost'] or 0,b['cost'] or 0) for a,b in r)/1000
print(len(P),'pairs,',round(sec(P)),'s (the cheaper of the two)')
def run(name,reads,frame,blind=0):
    memo={}
    def key(u):
        k=u['key']
        if k in memo:return memo[k]
        memo[k]='circle:'+k;rows=[]
        for n,v in sorted(u['parts'].items()):
            if n=='source' and reads:continue
            if n=='env:⟨snapshot-frame⟩' and frame:continue
            if n.startswith('extern:'):
                p=made.get(v)
                if blind and (blind==2 or p is None or not n.startswith('extern:') or p['parts'].get('source')):v=('kept:'+(p['slot'] if blind==1 else '')) if p is not None else ('gone' if blind==2 else v)
                else:v=key(p) if p is not None else v
            rows.append([n,v])
        memo[k]=hashlib.sha256(json.dumps([rows,sorted(u['deps'].values()) if reads else 0,sorted(map(str,u['env'].items())) if reads else 0]).encode()).hexdigest();return memo[k]
    e=[(a,b) for a,b in P if key(a)==key(b)];print(f"{name:62} equal {len(e):6} pairs ({100*len(e)/len(P):4.1f} %), {sec(e):6.0f} s ({100*sec(e)/sec(P):4.1f} %)")
run('keys as they are',False,False);run('both key repairs (files really read, no snapshot frame)',True,True)
run('dependency by its interface, upper limit',False,False,1);run('the same with both repairs',True,True,1)

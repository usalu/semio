"""♻️ How many stored units were the same work done again: gives every unit a key made only of what the compiler really read (contents, whatever the spelling of their paths, arguments, environment, and the same kind of key of each dependency) and counts the units beyond the first of each such key, with their compile time. A dependency no longer in the store keeps its digest, so the counts are lower bounds. Input: the file of `collect-stored-units.py`. Usage: python3 -I how-much-was-compiled-twice.py <units.jsonl> <hours>"""
import collections,hashlib,json,sys
sys.setrecursionlimit(50000);U=[json.loads(l) for l in open(sys.argv[1])];hours=float(sys.argv[2]);now=max(u['at'] or 0 for u in U);made={}
for u in U:
    for n,s in u['outs'].items():
        if n.endswith(('.rmeta','.rlib','.dylib','.semio-deps')):made.setdefault(s[:16],u)
W=[u for u in U if u['at'] and now-u['at']<hours*3600e3 and u['parts']];total=sum(u['cost'] or 0 for u in W)/1000
print(f"{len(W)} units stored in {hours:g} h, {total:.0f} s of compile time")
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
    g=collections.defaultdict(list)
    for u in W:g[key(u)].append(u)
    again=[u for v in g.values() for u in sorted(v,key=lambda u:u['at'])[1:]];s=sum(u['cost'] or 0 for u in again)/1000
    other=sum(1 for v in g.values() if len({u['origin'] for u in v})>1)
    print(f"{name:58} done again {len(again):6} units ({100*len(again)/len(W):4.1f} %), {s:7.0f} s ({100*s/total:4.1f} %), groups over several machines {other}")
run('keys as they are, dependencies followed',False,False);run('without the snapshot frame',False,True);run('only the files really read',True,False);run('both',True,True)
print('Upper limits: a change inside a dependency never counts')
run('  dependency by its configuration alone, keys as today',False,False,1);run('  the same, only files read, no snapshot frame',True,True,1);run('  no dependency counts at all, only files read, no frame',True,True,2)

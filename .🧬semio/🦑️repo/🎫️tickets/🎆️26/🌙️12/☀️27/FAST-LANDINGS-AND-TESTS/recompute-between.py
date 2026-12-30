"""🧮 Which part of the edits between the hub's records gives a pointer a worker held in between. Usage: python3 -I recompute-between.py <entry prefix> <digest prefix> [more digest prefixes]; bases are the hub's last records, every subset of what differs between neighbours (up to 12 files) is tried."""
import glob,hashlib,json,os,re,sys,time
C='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/⚡️cache/implementation/';d=glob.glob(C+sys.argv[1]+'*')[0];goals=sys.argv[2:]
fs=sorted((f for f in glob.glob(d+'/*.json') if re.fullmatch('[0-9a-f]{64}\\.json',os.path.basename(f))),key=os.path.getmtime)[-6:]
R=[json.load(open(f)) for f in fs];M=[{x['path']:(x['sha256'],x.get('size')) for x in r['files']} for r in R];enc=lambda v:json.dumps(v,ensure_ascii=False,separators=(',',':'))
found=set()
for a in range(len(R)):
    for b in range(len(R)):
        if a==b or set(M[a])!=set(M[b]):continue
        diff=[k for k in M[a] if M[a][k]!=M[b][k]]
        if not 0<len(diff)<=12:continue
        at={x['path']:i for i,x in enumerate(R[a]['files'])};order=sorted(diff,key=at.get);pieces=[];last=0
        text=enc(R[a]);parts=[];pos=0
        for k in order:
            old=enc(R[a]['files'][at[k]]);i=text.index(old,pos);parts.append(text[pos:i].encode());new=enc({**R[a]['files'][at[k]],'sha256':M[b][k][0],**({'size':M[b][k][1]} if M[b][k][1] is not None else {})});parts.append((old.encode(),new.encode()));pos=i+len(old)
        tail=text[pos:].encode()
        def walk(i,h,picked):
            if i==len(parts):
                h=h.copy();h.update(tail);g=h.hexdigest()
                for goal in goals:
                    if g.startswith(goal) and goal not in found:found.add(goal);print(goal,'= hub',os.path.basename(fs[a])[:12],'of',time.strftime('%T',time.localtime(os.path.getmtime(fs[a]))),'with',len(picked),'of',len(order),'edits towards',os.path.basename(fs[b])[:12]+':');[print('     ',k[-90:]) for k in picked]
                return
            h=h.copy();h.update(parts[i])
            for w in(0,1):
                q=h.copy();q.update(parts[i+1][w]);walk(i+2,q,picked+([order[i//2]] if w else []))
        walk(0,hashlib.sha256(),[])
for g in goals:
    if g not in found:print(g,'NOT FOUND in the parts between the hub\'s records')

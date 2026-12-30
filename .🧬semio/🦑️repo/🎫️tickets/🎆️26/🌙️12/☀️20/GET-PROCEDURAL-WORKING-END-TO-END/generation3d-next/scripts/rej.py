import os,re,sys
for d,_,fs in os.walk('.'):
    for f in fs:
        if not f.endswith('.rej'): continue
        p=os.path.join(d,f); t=p[:-4]
        src=open(t,errors='replace').read() if os.path.exists(t) else ''
        lines=open(p,errors='replace').read().split('\n')
        hunks=[];cur=None
        for l in lines:
            if l.startswith('@@'): cur=[];hunks.append((l,cur))
            elif cur is not None: cur.append(l)
        missing=[]
        for h,body in hunks:
            add=[l[1:] for l in body if l.startswith('+') and len(l[1:].strip())>8]
            m=[a for a in add if a.strip() not in src]
            if m: missing.append((h,len(m),len(add),m[0][:120]))
        if missing: print(t,len(hunks),len(missing),missing[0][1:])

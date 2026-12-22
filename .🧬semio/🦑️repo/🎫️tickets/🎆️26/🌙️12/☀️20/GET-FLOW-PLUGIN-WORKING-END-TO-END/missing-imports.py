import sys,re,os,time
since=time.time()-float(sys.argv[1])*60;bad=set()
for root in ('🧰️framework','✏️s','🌎️hub'):
    for d,ds,fs in os.walk(root):
        ds[:]=[x for x in ds if x not in('node_modules','target','.cache') and '🤖️generated' not in x and '🗑️generated' not in x]
        for f in fs:
            if not f.endswith(('.ts','.tsx','.mjs')): continue
            p=os.path.join(d,f)
            try:
                if os.stat(p).st_mtime<since: continue
                t=open(p,encoding='utf-8',errors='replace').read()
            except OSError: continue
            for m in re.findall(r'''^\s*(?:import|export)\b[^;"']*?["'](\.[^"']+)["']''',t,re.M):
                q=os.path.normpath(os.path.join(d,m))
                if not os.path.exists(q) and '🤖️generated' not in q: bad.add((q,p))
for q,p in sorted(bad): print('MISSING',q,'<-',p)
print(len(bad),'missing')

import re,os,sys
Q=r'\\?"';V=r'(?:null|-?\d+(?:\.\d+)?)'
R=[(re.compile(Q+r'attachedImages'+Q+r'\s*:\s*'+V+r'\s*,\s*'),''),
   (re.compile(r'\s*,\s*'+Q+r'attachedImages'+Q+r'\s*:\s*'+V),''),
   (re.compile(r'(?<![\w"])attachedImages\s*:\s*'+V+r'\s*,\s*'),''),
   (re.compile(r'\s*,\s*(?<![\w"])attachedImages\s*:\s*'+V),''),
   (re.compile(Q+r'attaches'+Q+r'\s*:\s*\{\s*'+Q+r'maximum'+Q+r'\s*:\s*\d+\s*\}\s*,\s*'),''),
   (re.compile(r'\s*,\s*'+Q+r'attaches'+Q+r'\s*:\s*\{\s*'+Q+r'maximum'+Q+r'\s*:\s*\d+\s*\}'),''),
   (re.compile(r'(?<![\w"])attaches\s*:\s*\{\s*maximum\s*:\s*\d+\s*\}\s*,\s*'),''),
   (re.compile(r'\s*,\s*(?<![\w"])attaches\s*:\s*\{\s*maximum\s*:\s*\d+\s*\}'),'')]
EXT={'.ts','.json','.rs','.py','.mjs','.md'}
changed=[]
for root,ds,fs in os.walk(sys.argv[1]):
    ds[:]=[d for d in ds if d not in('node_modules','target','.git')]
    for f in fs:
        if os.path.splitext(f)[1] not in EXT: continue
        p=os.path.join(root,f)
        try:t=open(p,encoding='utf8').read()
        except Exception:continue
        if 'attachedImages' not in t and 'attaches' not in t: continue
        n=t
        for rx,rp in R:n=rx.sub(rp,n)
        if n!=t:open(p,'w',encoding='utf8').write(n);changed.append(p)
open('bulkfix-changed.txt','w').write("\n".join(changed))
print(len(changed))

import os,filecmp,shutil
H=os.path.expanduser('~');n=H+'/.sbct/next';o=H+'/.sbct/ccy0';s=H+'/.frz/site-1228/src'
KEEP=('🧩️catalog/','World3dNavigationHint');c=[];both=[]
for top in('🧰️framework','✏️s/🔌️plugins/🏙️bim'):
    for r,d,f in os.walk(n+'/'+top):
        d[:]=[x for x in d if x not in('node_modules','.cache','target')]
        for x in f:
            if x.endswith(('.rs','.lock','.rej','.orig')) : continue
            p=r+'/'+x;rel=os.path.relpath(p,n);a=o+'/'+rel;b=s+'/'+rel
            if os.path.islink(p): continue
            if os.path.exists(a) and filecmp.cmp(p,a,False): continue
            if os.path.exists(b) and filecmp.cmp(p,b,False): continue
            if any(k in rel for k in KEEP): both.append(rel);continue
            os.makedirs(os.path.dirname(b),exist_ok=True)
            if os.path.exists(b): os.chmod(b,0o644)
            shutil.copyfile(p,b);c.append(rel)
print(len(c),'copied');print('\n'.join(x[-90:] for x in c if x.endswith(('.ts','.tsx')))[:2500]);print('BOTH CHANGED',both)

import os,re,sys
roots=sys.argv[1:]
pat=re.compile(r'''(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"']+)["']''')
bad=0
for r in roots:
  for d,ds,fs in os.walk(r):
    ds[:]=[x for x in ds if x!='node_modules']
    for f in fs:
      if not f.endswith(('.ts','.tsx','.mts')): continue
      p=os.path.join(d,f)
      for m in pat.findall(open(p,encoding='utf-8',errors='ignore').read()):
        t=os.path.normpath(os.path.join(d,m))
        if not (os.path.exists(t) or os.path.exists(t+'.ts') or os.path.exists(t+'.tsx') or os.path.isdir(t)):
          print(p,'->',m); bad+=1
print('missing',bad)

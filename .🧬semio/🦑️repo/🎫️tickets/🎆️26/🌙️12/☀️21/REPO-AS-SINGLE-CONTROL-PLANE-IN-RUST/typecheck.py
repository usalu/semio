import os,sys,json,subprocess,re
root=sys.argv[1];out=sys.argv[2];heap=sys.argv[3]
real='/Users/ueli/Documents/semio'
j=real+'/.cache/b/d/m/j/a9e7944cae8497be6107/node_modules'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/'
files=[]
for base in ['🏛️sealed','🧰️tool-setup/📋️report']:
    for d,_,fs in os.walk(root+'/'+L+base):
        files+=[os.path.join(d,f) for f in fs if f.endswith('.ts') and not f.endswith('.d.ts') and '🧫️fixtures' not in d]
cfg={"extends":root+'/tsconfig.json',"compilerOptions":{"typeRoots":[j+'/@types'],"types":["bun","node"],"baseUrl":j,"paths":{"*":["*"]}},"include":[],"files":sorted(files)}
p=out+'.tsconfig.json';json.dump(cfg,open(p,'w'),ensure_ascii=False)
r=subprocess.run(['/usr/bin/time','-l',real+'/.local-none' if False else 'node','--max-old-space-size='+heap,j+'/typescript/bin/tsc','-p',p,'--noEmit','--pretty','false'],capture_output=True,text=True,cwd=root,timeout=500)
open(out,'w').write(r.stdout+r.stderr)
peak=re.search(r'(\d+)\s+maximum resident',r.stderr)
print(len(files),'files exit',r.returncode,'errors',len(re.findall(r'error TS\d+',r.stdout)),'peakMB',int(peak.group(1))//1048576 if peak else '?')

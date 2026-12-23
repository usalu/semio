import subprocess,re,os,shutil,json,glob
O='/Users/ueli/.l/3f08/st-agent-581eb8';L='/Users/ueli/Documents/semio';S='/private/tmp/claude-501/s/289452926649/scratchpad'
B=glob.glob(os.path.expanduser('~/Library/Caches/semio/runtimes/bun/90987a3a16d7*/bun'))[0]
X='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/'
E=[X+'🐚️Shell/🟦️.tsx',X+'🏛️ShellHost/🟦️.tsx',X+'🌐️World3dHost/🟦️.tsx',X+'🔌️PluginRuntime/🟦️.tsx','🧰️framework/📦️packages/🟦️typescript/🟦️.ts']
base={p for h,p in json.load(open(S+'/basediff.json'))}
for r in range(25):
    bad=set();other=set()
    for e in E:
        o=subprocess.run([B,'build','./'+e,'--target=browser','--packages=external','--outdir='+S+'/bundle-x'],cwd=O,capture_output=True,text=True);t=o.stdout+o.stderr
        for m in re.finditer(r'error: (.*)',t):
            k=re.search(r'No matching export in "([^"]+)" for import "([^"]+)"',m[1])
            if k: bad.add((k[1],k[2]))
            else: other.add((e[-22:],m[1][:220]))
    if not bad: break
    n=0
    for f,s in sorted(bad):
        if f in base and os.path.isfile(L+'/'+f) and open(L+'/'+f,errors='replace').read()!=open(O+'/'+f,errors='replace').read(): shutil.copy2(L+'/'+f,O+'/'+f);n+=1;print('newer again',f[-80:],'for',s)
        else: print('OPEN',f[-90:],s)
    if not n: break
print('rounds',r+1,'missing exports left',len(bad));[print('other',x) for x in sorted(other)[:12]]

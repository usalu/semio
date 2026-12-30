"""🔎️ Parses every file of `queue-waits-for-a-living-capture-stage` (TypeScript through node's type stripping, JSON and Python through this interpreter) without running any."""
import json,os,subprocess,sys
TREE=os.path.expanduser('~/.local/share/semio/queue-waits-for-a-living-capture-stage/tree')
NODE="const{stripTypeScriptTypes}=require('node:module'),vm=require('node:vm'),fs=require('node:fs');const s=stripTypeScriptTypes(fs.readFileSync(process.argv[1],'utf8'));new vm.SourceTextModule(s)"
bad=0;count=0
for folder,_,names in os.walk(TREE):
    for name in names:
        path=os.path.join(folder,name);count+=1
        try:
            if name.endswith('.json'):json.load(open(path,encoding='utf8'))
            elif name.endswith('.rs'):
                done=subprocess.run(['rustfmt','--edition','2021','--emit','stdout'],input=open(path,encoding='utf8').read(),capture_output=True,text=True)
                if done.returncode:raise ValueError(done.stderr.strip()[-600:])
            elif name.endswith('.py'):compile(open(path,encoding='utf8').read(),path,'exec')
            else:
                done=subprocess.run(['node','--experimental-vm-modules','--no-warnings','-e',NODE,path],capture_output=True,text=True)
                if done.returncode:raise ValueError(done.stderr.strip()[-600:])
        except Exception as error:bad+=1;print(path[len(TREE):],error)
print(count,'files,',bad,'do not parse');sys.exit(1 if bad else 0)

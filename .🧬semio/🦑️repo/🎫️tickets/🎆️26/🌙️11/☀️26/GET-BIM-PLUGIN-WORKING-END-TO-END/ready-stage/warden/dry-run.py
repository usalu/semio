import os,shutil,subprocess,sys
S=os.path.dirname(os.path.abspath(__file__));FW=sys.argv[1];R=S+'/dry2';shutil.rmtree(R,ignore_errors=True)
chain=['🔨️modules','🏃️process','🏗️build','🌡️host-capacity','🛡️warden']
def mirror(real,dry,descend,overrides):
    os.makedirs(dry,exist_ok=True)
    for name in os.listdir(real):
        if name in overrides or name==descend: continue
        os.symlink(os.path.join(real,name),os.path.join(dry,name))
mirror(FW,R+'/fw',chain[0],{})
real=FW;dry=R+'/fw'
for i,part in enumerate(chain):
    real=os.path.join(real,part);dry=os.path.join(dry,part)
    last=i==len(chain)-1
    if not last: mirror(real,dry,chain[i+1],{})
W=dry;RW=real
mirror(RW,W,'🪓️memory-safety',{'🟦️.ts','🧪️tests','🔁️loop'})
shutil.copy(S+'/warden.ts',W+'/🟦️.ts')
mirror(RW+'/🪓️memory-safety',W+'/🪓️memory-safety',None,{'🟦️.ts'});shutil.copy(S+'/safety.ts',W+'/🪓️memory-safety/🟦️.ts')
mirror(RW+'/🧪️tests',W+'/🧪️tests',None,{'🪓️memory-safety'})
os.makedirs(W+'/🧪️tests/🏷️pause-role-backoff');shutil.copy(S+'/newtest/test.ts',W+'/🧪️tests/🏷️pause-role-backoff/🟦️.test.ts');shutil.copy(S+'/newtest/vector.json',W+'/🧪️tests/🏷️pause-role-backoff/🔣️.json')
mirror(RW+'/🧪️tests/🪓️memory-safety',W+'/🧪️tests/🪓️memory-safety',None,{'🔣️.json','🐍️.py'})
shutil.copy(S+'/safety-cases-new.json',W+'/🧪️tests/🪓️memory-safety/🔣️.json');shutil.copy(S+'/safety.py',W+'/🧪️tests/🪓️memory-safety/🐍️.py')
os.symlink(RW+'/🔁️loop',W+'/🔁️loop')
BUN='/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
for t in ['🏷️pause-role-backoff/🟦️.test.ts','🪓️memory-safety/🟦️.test.ts']:
    r=subprocess.run([BUN,'test',W+'/🧪️tests/'+t],cwd=FW,capture_output=True,text=True);print(t,r.returncode);print((r.stdout+r.stderr)[-700:])

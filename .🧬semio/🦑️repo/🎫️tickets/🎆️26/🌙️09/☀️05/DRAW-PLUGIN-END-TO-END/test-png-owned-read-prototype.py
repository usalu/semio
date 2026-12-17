import base64, os, random, subprocess
from pathlib import Path
root=Path(__file__).parent
stage=Path(os.environ.get('PNG_PROOF_DIR',str(root/'🗑️generated'/'png-owned-read-proof')))
stage.mkdir(parents=True,exist_ok=True)
source=root/'png-owned-read-prototype.rs'
rustc=os.environ.get('PNG_PROOF_RUSTC')
prefix=[rustc] if rustc else ['repo','capacity','run','--memory=256','--','repo','tools','exec','--light','rustc','--']
def compile_to(name,*args):
 subprocess.run(prefix+['--edition=2021',*args,str(source),'-o',str(stage/name)],check=True,env={**os.environ,'TMPDIR':str(stage)})
compile_to('test','--test')
subprocess.run([str(stage/'test')],check=True)
compile_to('run','-O')
r=random.Random(222);count=0
for n in list(range(20))+[63,64,65,255,256,257,4095,4096,4097,16385,1048576]:
 data=bytes(r.randrange(256) for _ in range(n));(stage/'input').write_bytes(data)
 for page in ([1,3,7,4096] if n<300 else [7,4096] if n<20000 else [4096]):
  out=subprocess.check_output([str(stage/'run'),str(stage/'input'),str(stage/'output'),str(page)],text=True)
  assert (stage/'output').read_bytes()==b'data:image/png;base64,'+base64.b64encode(data)
  count+=1
  if n==1048576:print(out.strip())
print(count,'independent Python Base64 cases passed')

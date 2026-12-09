import os,subprocess,sys
root=sys.argv[1]; prefixes=sys.argv[2:]
out=subprocess.run(["git","ls-files","-s","-z","--",*prefixes],capture_output=True,check=True).stdout.split(b"\0")
todo=[]
for e in out:
    if not e: continue
    meta,path=e.split(b"\t",1); mode,sha,_=meta.split()
    p=os.fsdecode(path)
    if not os.path.lexists(p): todo.append((mode.decode(),sha.decode(),p))
print("missing",len(todo),flush=True)
proc=subprocess.Popen(["git","cat-file","--batch"],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
n=0
for mode,sha,p in todo:
    proc.stdin.write((sha+"\n").encode()); proc.stdin.flush()
    hdr=proc.stdout.readline().split(); size=int(hdr[2]); data=proc.stdout.read(size); proc.stdout.read(1)
    if mode=="160000" or os.path.lexists(p): continue
    os.makedirs(os.path.dirname(p) or ".",exist_ok=True)
    if mode=="120000": os.symlink(data,p)
    else:
        with open(p,"wb") as f: f.write(data)
        if mode=="100755": os.chmod(p,0o755)
    n+=1
print("restored",n)

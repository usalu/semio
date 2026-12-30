import subprocess,os,ctypes
L='/Users/ueli/Documents/semio';C='/private/tmp/claude-501/s/630522798485/scratchpad/slot'
out=subprocess.run(['git','--no-optional-locks','-C',L,'ls-files','-z','-co','--exclude-standard','--','🧰️framework','✏️s/🔌️plugins/📕️norm',':(glob)*'],capture_output=True).stdout.decode().split('\0')
lib=ctypes.CDLL(None,use_errno=True);n=size=0
for p in out:
    s=os.path.join(L,p);d=os.path.join(C,p)
    if not p or os.path.islink(s) or not os.path.isfile(s):continue
    os.makedirs(os.path.dirname(d),exist_ok=True)
    if lib.clonefile(s.encode(),d.encode(),0)==0:n+=1;size+=os.path.getsize(s)
print('cloned',n,size>>20,'MB apparent')

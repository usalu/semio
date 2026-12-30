"""Builds ~/.sbct/live: a copy-on-write copy of the live sources with ~/.sbct/live-merge laid over it."""
import os,ctypes,shutil,subprocess
src='/Users/ueli/Documents/semio';h=os.path.expanduser('~');dst=h+'/.sbct/live';ov=h+'/.sbct/live-merge'
lib=ctypes.CDLL(None)
z=subprocess.run(['git','-C',src,'-c','core.quotepath=off','ls-files','-co','--exclude-standard','-z','--','🧰️framework','✏️s','🌎️hub','.cargo','Cargo.toml','Cargo.lock','rust-toolchain.toml','rustfmt.toml','♻️mit-bestand','🏢️semio-tech'],capture_output=True).stdout.split(b'\0')
if os.path.isdir(dst): shutil.rmtree(dst)
made=set();n=0
def put(s,d):
    p=os.path.dirname(d)
    if p not in made: os.makedirs(p,exist_ok=True);made.add(p)
    if os.path.lexists(d): os.remove(d)
    if lib.clonefile(s,d,1): shutil.copy2(s,d,follow_symlinks=False)
for f in z:
    s=src.encode()+b'/'+f
    if f and os.path.lexists(s) and not (os.path.isdir(s) and not os.path.islink(s)): put(s,dst.encode()+b'/'+f);n+=1
m=0
for r,ds,fs in os.walk(ov):
    for f in fs:
        rel=os.path.relpath(r+'/'+f,ov)
        if rel.startswith('_'): continue
        put((r+'/'+f).encode(),(dst+'/'+rel).encode());m+=1
k=0
for l in open(ov+'/_DELETE.txt'):
    p=dst+'/'+l.strip()
    if l.strip() and os.path.isfile(p): os.remove(p);k+=1
print(n,'live',m,'laid over',k,'deleted')

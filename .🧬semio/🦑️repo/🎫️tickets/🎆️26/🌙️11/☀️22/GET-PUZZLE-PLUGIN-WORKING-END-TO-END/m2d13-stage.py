import sys,re,shutil,os
src,wip,out,name=sys.argv[1:5]
os.makedirs(out,exist_ok=True)
for f in ("Cargo.lock","lib.rs"):shutil.copy(src+"/"+f,out+"/"+f)
t=open(src+"/Cargo.toml").read().replace('name = "m2d12b-mutations"','name = "'+name+'"')
open(out+"/Cargo.toml","w").write(t)
lk=open(out+"/Cargo.lock").read().replace('name = "m2d12b-mutations"','name = "'+name+'"')
open(out+"/Cargo.lock","w").write(lk)
m=open(src+"/mirror.rs").read()
old=src+"/engine.rs"
assert old in m
open(out+"/mirror.rs","w").write(m.replace(old,out+"/engine.rs"))
e=open(wip+"/🧮️engine/🦀️.rs").read()
e=re.sub(r'#\[path="([^"]*)"\]',lambda g:'#[path="'+wip+"/"+g.group(1)+'"]',e)
open(out+"/engine.rs","w").write(e)

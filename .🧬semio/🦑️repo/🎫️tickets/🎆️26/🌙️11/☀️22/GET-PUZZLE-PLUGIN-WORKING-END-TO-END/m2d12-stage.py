import sys,re,shutil,os
src,out=sys.argv[1],sys.argv[2]
d="/home/deck/semio/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained"
os.makedirs(out,exist_ok=True)
for f in ("Cargo.toml","Cargo.lock","lib.rs"):shutil.copy(src+"/"+f,out+"/"+f)
t=open(src+"/Cargo.toml").read().replace('name = "m2d12-mutations"','name = "m2d12b-mutations"')
import re as _r
t=_r.sub(r'(semio-s-artifact-puzzle-2d-mut-any-10 = \{ path = "[^"]*")( \})',r'\1, features = ["testkit"]\2',t)
open(out+"/Cargo.toml","w").write(t)
m=open(src+"/mirror.rs").read()
old=d+"/🦀️.rs"
assert old in m
open(out+"/mirror.rs","w").write(m.replace(old,out+"/engine.rs"))
e=open(d+"/🧮️engine/🦀️.rs").read()
e=re.sub(r'#\[path="([^"]*)"\]',lambda g:'#[path="'+d+"/"+g.group(1)+'"]',e)
open(out+"/engine.rs","w").write(e)

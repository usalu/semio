import importlib.util,sys,pathlib,os
sys.dont_write_bytecode=True
R,N,S=sys.argv[1:4]
def load(name,p):
    s=importlib.util.spec_from_file_location(name,p); m=importlib.util.module_from_spec(s); sys.modules[name]=m; s.loader.exec_module(m); return m
load("semio_repo_test",R+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🖥️host/🐍️.py")
load("🐍️",N+"/🔮️oracles/🏃️execution/🐍️.py")
ad=load("case",S+"/🧪️tests/🔩️mutate-en1993-1/🐍️.py").adapter()
class C:
    scenario={}
    def input_bytes(self,uri): return (pathlib.Path(S)/"🧪️tests/🧫️fixtures"/uri.split("://")[1]).read_bytes()
h=next(v for v in vars(ad).values() if isinstance(v,dict) and any("mutate-" in str(k) for k in v))
ok=0;bad=[]
for k,f in h.items():
    name=k if isinstance(k,str) else [x for x in k if isinstance(x,str) and "-" in x][0]
    if name=="identity-round-trip": continue
    try: (f if callable(f) else list(f.values())[0])(C()); ok+=1
    except Exception as e: bad.append((name,repr(e)[:260]))
print("handlers",len(h),"ok",ok,"bad",len(bad),"case kinds",sum("-case-" in str(k) or str(k).endswith("-case") for k in h)); print(*bad[:12],sep="\n")

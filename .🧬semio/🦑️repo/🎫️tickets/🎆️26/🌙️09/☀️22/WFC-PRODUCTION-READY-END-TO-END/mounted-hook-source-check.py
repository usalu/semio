from pathlib import Path
import re,sys
r=Path(sys.argv[1] if len(sys.argv)>1 else ".")/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
a=(r/"📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs").read_text()
e=(r/"📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs").read_text()
d=(r/"📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs").read_text()
pattern=r"\bfn\s+((?:take_)?mounted_[a-zA-Z0-9_]+)\s*\((.*?)\)\s*->\s*([^\{]+)\{"
def signatures(source):
 out={}
 for name,args,ret in re.findall(pattern,source,re.S):
  types=re.sub(r"\b_?[a-zA-Z][a-zA-Z0-9_]*(?=\s*:\s*(?!:))", "ARG",args)
  out[name]=re.sub(r"\s+", "",types+"->"+ret)
 return out
app,editor,adapter=map(signatures,(a,e,d))
calls={}
for path in r.rglob("*.rs"):
 if "🧪️tests" in str(path):continue
 for i,line in enumerate(path.read_text().splitlines(),1):
  for name in re.findall(r"\bA::((?:take_)?mounted_[a-zA-Z0-9_]+)\s*\(",line):calls.setdefault(name,[]).append((path,i))
missing=sorted(set(calls)-set(app)); assert not missing, f"missing ArtifactApp hooks: {missing}"
for name in sorted(calls):
 assert name in editor and name in adapter, f"missing editor hook or adapter: {name}"
 assert app[name]==editor[name]==adapter[name],f"signature differs: {name}\n{app[name]}\n{editor[name]}\n{adapter[name]}"
 assert f"E::{name}(" in d, f"missing editor delegation: {name}"
print(f"{len(calls)} distinct mounted A:: calls declared; {sum(map(len,calls.values()))} call sites; matching editor signatures and delegation")

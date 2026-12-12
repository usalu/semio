from pathlib import Path
import difflib,hashlib,json
ticket=Path(__file__).parent
path=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗄️content/🟦️.ts")
before=path.read_text();after=before
def edit(old,new):
 global after
 assert after.count(old)==1,(old,after.count(old))
 after=after.replace(old,new,1)
edit('  const preview=await refusalPreview(response,signal);\n  refuse(response,what,preview.text,preview.complete);','  if(response.status===401){await response.body?.cancel();refuse(response,what,"",true,"PUT");}\n  const preview=await refusalPreview(response,signal);\n  refuse(response,what,preview.text,preview.complete,"PUT");')
edit('const refuse=(response:Response,what:string,reason="",complete=true):never=>{','const refuse=(response:Response,what:string,reason="",complete=true,method:"HEAD"|"GET"|"PUT"="GET"):never=>{')
edit('for ${what}${reason===""?"":": "+reason}`','for ${what}${response.status===401?` (${method})`:reason===""?"":": "+reason}`')
edit('return refuse(response,`cas/${hash}`);','return refuse(response,`cas/${hash}`,"",true,"HEAD");')
patch="".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
hash=lambda value:hashlib.sha256(value.encode()).hexdigest()
w={"path":str(path),"before":hash(before),"after":hash(after),"patchSha256":hash(patch)}
(ticket/"cas-401-method.patch").write_text(patch);(ticket/"cas-401-method-witness.json").write_text(json.dumps(w,indent=2)+"\n")
print(json.dumps(w))

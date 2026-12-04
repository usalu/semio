"""🧪️ Execute the exact mounted-session admission branch in a small standalone Rust harness."""
import hashlib
import pathlib
import re
import subprocess

ticket=pathlib.Path(__file__).resolve().parent
root=ticket.parents[6]
out=ticket/"🗑️generated"/"session-reuse-probe"
out.mkdir(parents=True,exist_ok=True)
source=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/📂️documents-and-backbone/🦀️.rs"
original=source.read_text(encoding="utf8")
match=re.search(r"(        scope\.checkpoint\(\)\?;\n        match self\.session_documents\.get\(&instance\) \{.*?\n        \}\n)        self\.ensure_instance_scoped",original,re.S)
if not match:raise SystemExit("source branch missing")
compiler=pathlib.Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
prefix="use std::collections::HashMap; struct ActivationScope(bool); type Fault=(); impl ActivationScope { fn checkpoint(&self)->Result<(),Fault>{if self.0{Err(())}else{Ok(())}} } struct Channel{session_documents:HashMap<u32,String>,discarded:bool} impl Channel {fn discard_instance(&mut self,_:u32){self.discarded=true;} fn load(&mut self,instance:u32,artifact_id:&str,scope:&ActivationScope)->Result<(),Fault>{\n"
tests="\nOk(())}} fn main(){ for (cancelled,loaded,expected,discarded) in [(false,Some(\"cad\"),Ok(()),false),(true,Some(\"cad\"),Err(()),false),(false,None,Ok(()),false),(true,Some(\"other\"),Err(()),false),(false,Some(\"other\"),Ok(()),true)] {let mut c=Channel{session_documents:HashMap::new(),discarded:false};if let Some(v)=loaded{c.session_documents.insert(1,v.to_owned());}assert_eq!(c.load(1,\"cad\",&ActivationScope(cancelled)),expected);assert_eq!(c.discarded,discarded);} }\n"
body=match.group(1)
old=body.replace("        scope.checkpoint()?;\n","")
for name,code,expected in [("red",old,False),("green",body,True)]:
    src=out/(name+".rs");binary=out/name
    src.write_text(prefix+code+tests,encoding="utf8")
    subprocess.run([str(compiler),"--edition=2021",str(src),"-o",str(binary)],check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    result=subprocess.run([str(binary)],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    if (result.returncode==0)!=expected:raise SystemExit(name+" unexpected result")
    print(name,"passed" if result.returncode==0 else "failed as expected")
if source.read_text(encoding="utf8")!=original:raise SystemExit("source changed during probe")
print("source sha256",hashlib.sha256(original.encode()).hexdigest())

import {readFile,readdir} from "node:fs/promises";
import {join} from "node:path";
import {createHash} from "node:crypto";
const source="🧰️framework/🔨️modules/🧵️job/📬️outcome/📦️builder/🎟️descriptor/🦀️.rs",generated=join(import.meta.dir,"🗑️generated"),deps=join(generated,"checkpoint-wasm-deps");
let code=await readFile(source,"utf8");if(createHash("sha256").update(code).digest("hex")!=="9506aad699a9dc1fa4c2af024212af8c414728a2e9c66a39385e7de7efe3245b")throw Error("unwitnessed descriptor source");
function edit(a:string,b:string){if(code.split(a).length!==2)throw Error("anchor: "+a);code=code.replace(a,b)}
edit("pub enum JobOutcomeKind{Yield,", "pub enum JobOutcomeKind{Yield,Progress{applied_progress:u64},");
edit(" Yield{admission:&'a A},", " Yield{admission:&'a A},\n Progress{applied_progress:u64,admission:&'a A},");
edit(" pub fn preview<'a>(&'a self,payload:"," pub fn progress(&self)->Result<OriginalOutcomeView<'_,A>,ValueError>{let JobOutcomeKind::Progress{applied_progress}=self.kind else{return Err(invalid())};self.matches(self.kind,[None,None])?;Ok(OriginalOutcomeView::Progress{applied_progress,admission:&self.admission})}\n pub fn preview<'a>(&'a self,payload:");
edit("Self::Yield{admission}|Self::PreviewReady", "Self::Yield{admission}|Self::Progress{admission,..}|Self::PreviewReady");
code=code.replace(/^\/\/!.*\n/,"");code="pub use semio_framework_job_payload::RetainedJobPayload;\nmod descriptor {\n"+code+"\n}\nuse descriptor::*;\n"+await readFile(join(import.meta.dir,"cadence-descriptor-real.rs"),"utf8");
const files=await readdir(deps),args=["semio_framework_job_payload","semio_framework_value_retained_clone","semio_framework_trace"].flatMap(name=>[".rmeta",".rlib"].flatMap(ext=>{const f=files.filter(x=>x.startsWith("lib"+name+"-")&&x.endsWith(ext));if(f.length!==1)throw Error("missing/ambiguous "+name+": "+f);return["--extern",name+"="+join(deps,f[0]!)];}));
const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc","--edition=2021","--target=wasm32-wasip2","-Awarnings","-L","dependency="+deps,...args,"-o",join(generated,"cadence-descriptor.wasm"),"-"],{stdin:Buffer.from(code),stdout:"ignore",stderr:"pipe"});if(r.exitCode!==0)throw Error(r.stderr.toString());console.log("progress descriptor Wasm linked");

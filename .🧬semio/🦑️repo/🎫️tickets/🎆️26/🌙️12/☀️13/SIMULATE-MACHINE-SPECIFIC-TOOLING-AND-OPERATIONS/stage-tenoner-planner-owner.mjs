import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/";
const cut=root+"🔨️modules/🪚️cut-planning/", inf=root+"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/", owner=inf+"🛠️machine-planning/";
const prefix=globalThis.tenonerCenteredPrefix, edits=[];
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
async function edit(p,f){let s=prefix?.get(p)??await readFile(p,"utf8");edits.push([p,s,f(s)]);}
let planner=await readFile(import.meta.dir+"/wood-tenoner-centered-planner.rs","utf8");
planner=once(planner,"pub struct Plan{pub core:Bounds","pub struct Plan{pub stock:Bounds,pub core:Bounds");
planner=once(planner,"Ok(Plan{core,shoulder:x","Ok(Plan{stock,core,shoulder:x");
const newFile=cut+"🪵️tenon/🦀️.rs";
assert(!(await Bun.file(newFile).exists())&&!prefix?.has(newFile));
edits.push([newFile,null,planner]);
await edit(cut+"🦀️.rs",s=>s+'\n#[path = "🪵️tenon/🦀️.rs"]\npub mod tenoner;\n');
await edit(owner+"🦀️.rs",s=>once(s,"pub use process3d_cut_plans::chain_bar;","pub use process3d_cut_plans::chain_bar;\npub use process3d_cut_plans::tenoner;"));
await edit(inf+"🦀️.rs",s=>once(s,"machine_planning::{","machine_planning::{tenoner,"));
for(const [p,,value] of edits){assert(Buffer.byteLength(process.cwd()+"/"+p)<=256,p);let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString());}
console.log("Tenoner pure planner and reexports staged.");
export {edits as plannedEdits};

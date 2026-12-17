import assert from "node:assert/strict";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {applyPatch,parsePatch} from "diff";
import {buildRevalidation,digest} from "./interaction-revalidation-bundle.ts";

const plugin="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin",root=plugin+"/🧪️tests/",foundation=root+"🔬️plugin-runtime-plugin-builder-contract-foundation/🦀️.rs",short=root+"🔬️plugin-runtime-plugin-builder-contract-foundation/a.rs",part=root+"🔬️plugin-runtime-plugin-builder-contract-part-5/🦀️.rs",originalFoundation=root+"🔬️plugin-runtime-plugin-builder-contract-foundation/🎛️test-app-artifact-app/🦀️.rs",originalTest=root+"🔬️plugin-runtime-plugin-builder-contract-part-5/🎚️selection-modes-verbs-and-hover/🦀️.rs",manifest=plugin+"/🧷️companions/🪛️tests-09-2/📦️packages/🦀️rust/Cargo.toml";
const expected=new Map([[foundation,"b96f6f17cbc0580a0c9de0bfb3aa30ab34771a70f298cfada2c83c29d9c30868"],[part,"146dc9f2be5d0a011d009ec6317f164421f93ac8e65576a9bf766977b37b4316"],[originalFoundation,"c37d6233e7591e29909b2ecd8aeb71599308836ae6f1f49d9e28197128ec111a"],[originalTest,"2ccb7bf14e6e5419d6b6ca86ddace4ab419755d00738c5a9693e95ce07eb2e99"],[manifest,"26991be55b36c5dc077f3d98e2f452015a5e9d1a2824910d41cdd2e9afe6d102"]]);
const once=(text:string,anchor:string,replacement:string)=>{assert.equal(text.split(anchor).length,2,"anchor: "+anchor);return text.replace(anchor,replacement)};
const base=new Map<string,string>();for(const [path,hash] of expected){const text=await readFile(path,"utf8");assert.equal(digest(text),hash,"source changed: "+path);base.set(path,text);}
assert(!(await Bun.file(short).exists()),"short fixture path already exists in live tree");
const patch=await readFile(join(import.meta.dir,"interaction-topology-fault-regression.patch"),"utf8");assert.equal(digest(patch),"7100aea35018ec1ef67b0004dc7cd686df1d65ab36da77af1228c867d83367bf","regression patch changed");
const rows=parsePatch(patch);assert.equal(rows.length,2);
const patched=(path:string)=>{const row=rows.find(row=>row.oldFileName==="a/"+path);assert(row,"missing patch: "+path);const result=applyPatch(base.get(path)!,row);assert.notEqual(result,false,"patch does not apply: "+path);return result as string;};
const replacement=patched(originalFoundation),cases=patched(originalTest);
assert(!/include!|include_str!|include_bytes!|#\s*\[\s*path|file!/u.test(replacement),"relative-path-sensitive fixture cannot be relocated");
const start=cases.indexOf("    #[semio_framework_async_macros::async_test]\n    async fn topology_failure_preserves_pruned_selection_for_retry()"),end=cases.indexOf("    /// ↩️ A selection pruned because its id left the document",start);
assert(start>=0&&end>start,"test anchors");const body=cases.slice(start,end);assert(body.includes("failed revalidation must preserve pruned selection"));
const baseFoundation=once(base.get(foundation)!, 'include!("🎛️test-app-artifact-app/🦀️.rs");', 'include!("a.rs");');
const basePart=base.get(part)!+"\n"+body;const candidate=await buildRevalidation();
const rowsFor=(green:boolean)=>new Map([[foundation,baseFoundation],[short,replacement],[part,basePart],...(green?[[candidate.path,candidate.candidate] as [string,string]]:[])]);
const generated=join(import.meta.dir,"🗑️generated"),names=["r","g"];
for(const [index,name] of names.entries())for(const [path] of rowsFor(index===1)){const out=resolve(generated,name,"tree",path);assert(out.length+15<=256,"stage/atomic temporary path exceeds 256 UTF-16 units: "+out);}
const checks=Object.fromEntries([...rowsFor(true)].map(([path,value])=>[path,digest(value)]));
if(process.argv.includes("--check")){console.log(JSON.stringify({package:"semio-plugin-tests-09-2",test:"plugin_builder_contract_tests_5::topology_failure_preserves_pruned_selection_for_retry",candidate:digest(candidate.candidate),staged:checks},null,2));process.exit(0);}
assert(process.argv.includes("--prepare"),"use --check or --prepare");await mkdir(generated,{recursive:true});
for(const [index,name] of names.entries()){const stage=join(generated,name),rows=rowsFor(index===1);await mkdir(stage);
 const child=Bun.spawn(["repo","land","checkout",stage,...rows.keys()],{env:{...Bun.env,SEMIO_LANGUAGE:"en"},stdin:"ignore",stdout:"inherit",stderr:"inherit"});assert.equal(await child.exited,0,"stage checkout: "+name);
 for(const [path,value] of rows){const out=join(stage,"tree",path);await mkdir(join(out,".."),{recursive:true});await writeFile(out,value);assert.equal(digest(await readFile(out,"utf8")),digest(value),"staged readback: "+path);}
}
const rel="./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated";
for(const name of names)console.log(`repo stage cargo '${rel}/${name}' --store=shared --configuration=prototype --parallelism=1 --capture='${rel}/interaction-fault-${name}-root-capture.json' -- test --frozen --manifest-path Cargo.toml -p semio-plugin-tests-09-2 --lib --features artifact-app-testing plugin_builder_contract_tests_5::topology_failure_preserves_pruned_selection_for_retry -- --exact --nocapture`);

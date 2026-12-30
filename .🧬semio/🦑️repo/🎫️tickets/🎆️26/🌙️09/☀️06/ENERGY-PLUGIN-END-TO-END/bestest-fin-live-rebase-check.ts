import {readFileSync,existsSync,writeFileSync} from "node:fs";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {strict as assert} from "node:assert";
import {applyPatch,createTwoFilesPatch,parsePatch} from "diff";
import Parser from "web-tree-sitter";

const root=process.cwd(),cut="/Users/ueli/.l/3f08/c/e4eedb829d55", here=import.meta.dir;
const files=new Map<string,{before:string;after:string;created:boolean}>();
for(const draft of ["bestest-fin-detached.patch","bestest-fin-standalone-test.patch"]){
 for(const patch of parsePatch(readFileSync(resolve(here,draft),"utf8"))){
  const name=patch.newFileName?.replace(/^b\//u,"");assert(name&&name!=="/dev/null");
  const created=patch.oldFileName==="/dev/null", live=resolve(root,name), old=resolve(cut,name);
  assert(!files.has(name), "each owner appears once in standalone patches");
  if(created)assert(!existsSync(live),"new target already exists: "+name);
  else assert(existsSync(live)&&existsSync(old),"missing source: "+name);
  const before=created?"":readFileSync(live,"utf8");
  const after=applyPatch(before,patch,{fuzzFactor:0});assert.notEqual(after,false,"stale hunk: "+name);
  files.set(name,{before,after:after as string,created});
 }
}
assert.equal(files.size,5);
const encoder=[...files].find(([name])=>name.endsWith("🧬️encoder/🦀️.rs"));assert(encoder);
const refusal=(source:string)=>{const a=source.indexOf("    for ventilation in &model.mechanical_ventilations {");const b=source.indexOf("    let mut unwritten",a);assert(a>=0&&b>a);return source.slice(a,b);};
assert.equal(refusal(encoder[1].before),refusal(encoder[1].after));
assert(refusal(encoder[1].after).includes("epjson.mechanical-ventilation-unsupported"));
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for(const [name,row] of files)if(name.endsWith(".rs"))assert.equal(parser.parse(row.after).rootNode.hasError(),false,name);
let rebased="",changed=0;
for(const [name,row] of files){
 if(!row.created&&readFileSync(resolve(cut,name),"utf8")!==row.before){changed++;console.log("DIFF from e4:",name);}
 rebased+=createTwoFilesPatch(row.created?"/dev/null":"a/"+name,"b/"+name,row.before,row.after,"","",{context:3});
}
assert.equal(changed,1);
for(const patch of parsePatch(rebased)){
 const name=patch.newFileName?.replace(/^b\//u,"");assert(name);const row=files.get(name);assert(row);
 assert.equal(applyPatch(row.before,patch,{fuzzFactor:0}),row.after,"rebased patch failed self-check: "+name);
}
writeFileSync(resolve(here,"bestest-fin-live-rebased.patch"),rebased);
console.log("PASS exact zero-fuzz live application; four Rust syntax trees; unchanged mechanical-ventilation refusal; "+changed+" changed preimage; detached rebased patch only");

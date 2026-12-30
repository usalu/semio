import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative, sep } from "node:path";

const generated=join(import.meta.dirname,"🗑️generated"), out=join(generated,"ly");
const hash=(value)=>createHash("sha256").update(value).digest("hex");
const owner="🧰️framework/🔨️modules/🖼️canvas/🎬️scene/🏷️text/🦀️.rs";
const inputs=[
 ["lm","a78c4c62930ecb3be69262c78da351941b255732151ac9c8c6eeffda362822fc"],
 ["lq","011ef15781e26460176b904f74d3e1927001a3bb2f3382b8288e34e9d1c34b21"],
];
const known=async(path)=>{try{return await readFile(path);}catch(error){if(error.code==="ENOENT")return null;throw error;}};
const apply=(live,old,value)=>{assert.equal(live.split(old).length,2,"Canvas edit does not have a unique live anchor");return live.replace(old,()=>value);};
const take=(text,start,end)=>{const a=text.indexOf(start),b=text.indexOf(end,a+start.length);assert(a>=0&&b>a);return text.slice(a,b);};
const bases={}, pending=new Map(), livePins=new Map(), sourcePins=new Map();
for(const [id,digest] of inputs){
 const parent=join(generated,id), tree=join(parent,"tree"), manifest=join(parent,"stage.json");
 const bytes=await readFile(manifest);assert.equal(hash(bytes),digest,id);sourcePins.set(manifest,digest);
 const stage=JSON.parse(bytes.toString("utf8"));assert.equal(stage.id,id);assert.deepEqual(stage.deletes,[]);
 for(const row of await readdir(tree,{recursive:true,withFileTypes:true})){
  if(row.isDirectory())continue;
  assert(row.isFile());
  const file=join(row.parentPath,row.name), rel=relative(tree,file).split(sep).join("/");
  assert(!livePins.has(rel),rel);
  const old=await known(rel), stageBytes=await readFile(file), actual=old&&hash(old), expected=stage.bases[rel]??null;
  let next=stageBytes;
  sourcePins.set(file,hash(stageBytes));
  if(rel===owner){
   assert.equal(actual,"c112d19191c116466610be2fb54591a6e3aebec2fdc46721d118211b400013af");
   assert.equal(hash(stageBytes),"8b5af35ac51e0cc281c3e07dee69ae0af23a59add2dd6ae4def40b5cf6c6615a");
   const before=await readFile(join(parent,"base",expected));
   assert.equal(hash(before),expected);
   const common=before.toString("utf8"), fixed=stageBytes.toString("utf8");
   let latest=old.toString("utf8");
   const marker="/// 🌈️ Paint markup of one line";
   latest=apply(latest,marker,take(fixed,"fn label_byte_boundary(",marker)+marker);
   const spanStart="    for &(start, end, fill) in spans {", spanEnd="    if inner.is_empty()";
   latest=apply(latest,take(common,spanStart,spanEnd),take(fixed,spanStart,spanEnd));
   const prefixStart="fn label_prefix_advance_svg(", prefixEnd="/// 🌐️ World x for a byte offset";
   latest=apply(latest,take(common,prefixStart,prefixEnd),take(fixed,prefixStart,prefixEnd));
   const wasiStart="pub fn label_byte_world_x(line: &str, byte_offset: usize, origin_x: f64, px: f64) -> f64 {\n    let end", wasiEnd="/// 🌎️ World x range";
   latest=apply(latest,take(common,wasiStart,wasiEnd),take(fixed,wasiStart,wasiEnd));
   const hostStart="    let (indent, width) = line_indent(line, px);\n    if byte_offset <= indent {";
   latest=apply(latest,hostStart,"    let byte_offset = label_byte_boundary(line, byte_offset);\n"+hostStart);
   latest+=take(fixed,"#[cfg(test)]\n#[test]\nfn utf8_label_offsets_share_the_same_boundary_on_every_target","#[cfg(all(test, not(all(target_arch = \"wasm32\", target_env = \"p2\"))))]");
   assert(latest.includes('xml:space="preserve"')&&latest.includes("fn line_indent("));
   next=Buffer.from(latest);
  }else assert.equal(actual,expected,rel);
  if(actual){
   bases[rel]=actual;
   pending.set(join(out,"base",actual),old);
  }
  pending.set(join(out,"tree",rel),next);
  livePins.set(rel,actual);
 }
}
assert.equal(livePins.size,11);
const verify=async()=>{
 for(const [path,digest] of sourcePins)assert.equal(hash(await readFile(path)),digest,path);
 for(const [path,expected] of livePins){const value=await known(path);assert.equal(value&&hash(value),expected,path);}
};
await verify();
const staged={version:1,id:"ly",lane:"agent",title:"Rebase Jack editor and Canvas UTF-8 fixes over preserved indentation and whitespace",bases,deletes:[]};
const manifest=Buffer.from(JSON.stringify(staged,null,2)+"\n");
pending.set(join(out,"stage.json"),manifest);
assert([...pending.keys()].every(path=>path.length<=256));
await mkdir(out);
try{
 for(const [path,value] of pending){
  await mkdir(dirname(path),{recursive:true});
  await writeFile(path,value,{flag:"wx"});
  assert((await readFile(path)).equals(value),path);
 }
 await verify();
 console.log(JSON.stringify({stage:"ly",files:livePins.size,hash:hash(manifest)}));
}catch(error){await rm(out,{recursive:true,force:true});throw error;}

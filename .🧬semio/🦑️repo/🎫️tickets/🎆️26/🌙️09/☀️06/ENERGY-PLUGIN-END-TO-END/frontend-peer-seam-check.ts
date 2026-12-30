/** 🔗️ Resolves only two exact missing source seams against authenticated bytes in memory. */
import {strict as assert} from "node:assert";
import {readFileSync,existsSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {createHash} from "node:crypto";
const root=process.cwd();
const receipt=(run:string)=>JSON.parse(readFileSync(resolve(root,".cache/f/runs",run,"output.log"),"utf8").split("\n").find(line=>line.startsWith('{"ok"'))!);
const server=receipt("20261230T044816542Z-11104-o3f7it"), peer=receipt("20261230T044816542Z-11105-k04aae");
assert.equal(server.target,"g1-server");assert.equal(peer.target,"g1-m01");
const targets=[
 {suffix:"/📤️segmented-download/bridge.ts",sha:"1d29e9eb587cb9b13506023e5b141a6e3654126c956904e63ee8863b7f244777",other:false},
 {suffix:"/🗜️packed/🔁️deferred/static-site.ts",sha:"495d3903872e1abc4181192deb7ced09f653fc17156994ea81952a6ab97c89b6",other:true},
].map(item=>{
 const row=server.result.rows.find((row:{path:string})=>row.path.endsWith(item.suffix));assert(row?.base64);const bytes=Buffer.from(row.base64,"base64");
 assert.equal(bytes.length,row.bytes);assert.equal(createHash("sha256").update(bytes).digest("hex"),item.sha);assert.equal(row.sha256,item.sha);
 const second=peer.result.rows.find((entry:{path:string})=>entry.path===row.path);assert(second);
 if(item.other){assert.equal(second.sha256,item.sha);assert(bytes.equals(Buffer.from(second.base64,"base64")));}else assert.equal(second.error,"missing");
 return {...item,path:resolve(root,row.path),bytes};
});
const common="🧰️framework/🛍️products/💻️os/🔨️modules/";
const entries=[
 "📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🟦️.ts",
 "📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🔌️boot-and-plugins/🟦️.ts",
 "🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts",
].map(name=>resolve(root,common,name));
for(const [path,symbol] of [
 ["📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/📤️segmented-download/🟦️.ts","export function attachWgpuDownloadDelivery"],
 ["📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🟦️.ts","pluginHandleForBridge"],
 ["🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📥️loader/🟦️.ts","export type PackedLoadEvent"],
] as const)assert(readFileSync(resolve(root,common,path),"utf8").includes(symbol),path);
const includeSiblings = process.argv.includes("--with-siblings");
const siblings = [
 "📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/📤️segmented-download/🟦️.ts",
 "📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🟦️.ts",
 "🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📥️loader/🟦️.ts",
 "🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🔁️deferred/🟦️.ts",
 "🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📨️protocol/🟦️.ts",
].map(name=>resolve(root,common,name));
const included = new Set<string>();
for(const overlay of [false,true]){
 const seen=new Set<string>();
 const result=await Bun.build({entrypoints:entries,target:"browser",write:false,throw:false,plugins:[{name:"exact-peer-seams",setup(build){
  build.onResolve({filter:/.*/},args=>{
   if(!args.importer)return;
   const hit=targets.find(item=>resolve(dirname(args.importer),args.path)===item.path);
   if(hit){seen.add(args.importer+" -> "+hit.suffix);return overlay?{path:hit.path,namespace:"peer"}:{path:hit.path};}
   const resolved=resolve(dirname(args.importer),args.path);
   if(includeSiblings && siblings.includes(resolved)){included.add(resolved);return {path:resolved};}
   return {path:args.path,external:true};
  });
  build.onLoad({filter:/.*/,namespace:"peer"},args=>{const hit=targets.find(item=>item.path===args.path);assert(hit);return {contents:hit.bytes.toString("utf8"),loader:"ts",resolveDir:dirname(hit.path)};});
 }}]});
 assert.equal(seen.size,3);
 console.log(JSON.stringify({overlay,includeSiblings,included:included.size,success:result.success,links:seen.size,currentlyPresent:targets.map(t=>existsSync(t.path)),diagnostics:result.logs.map(x=>x.message)}));
 if(overlay){assert(result.success);if(includeSiblings)assert(included.size>=4);}
 else if(targets.every(t=>!existsSync(t.path)))assert(!result.success);
}

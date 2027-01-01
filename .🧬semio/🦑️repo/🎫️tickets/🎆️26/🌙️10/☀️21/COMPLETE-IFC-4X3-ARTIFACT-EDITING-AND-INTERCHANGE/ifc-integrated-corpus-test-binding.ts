/** 🔒 Binds retained tests to the integrated browser package and authenticated historical inputs. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
import {captureR373SourceCut} from "./ifc-r373-installed.ts";

const root=import.meta.dirname,normal=resolve(root,"🗑️generated/rebased-a"),auth=resolve(root,"🗑️generated/integrated-auth");
const pin="aebe44c0e5b0b3f59db832694eb536ba074be7cb8ff0768bef6c375395549c48";
const selected=resolve(process.env.IFC_POC_TEST_DIR??"");
assert.ok(selected===normal||selected===auth);
assert.equal(process.env.IFC_POC_TEST_MANIFEST,pin);
const {predecessor,receipt}=await captureR373SourceCut();
const indexed=resolve(receipt.files[0]!.file),indexedBefore=predecessor.get(indexed);
assert.ok(indexedBefore);

const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(source:string,before:string,after:string){
 assert.equal(source.split(before).length,2,before);
 return source.replace(before,()=>after);
}
const previousNormal="🗑️generated/r369-a",previousPin="8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8";
const normalTest=(source:string)=>{
 assert.equal(selected,normal);
 return once(once(source,previousNormal,"🗑️generated/rebased-a"),previousPin,pin);
};
const historicalRead=(source:string,query:string)=>once(source,query,JSON.stringify(indexedBefore));
const files:ReadonlyArray<readonly [string,string,(source:string)=>string]>=[
 ["ifc-r368-normal-open-browser.test.ts","91b6c1e32bf05ad76e6b3e01bcd089dfd56300e0622e0e20215452ba40df0876",normalTest],
 ["ifc-r369-diagnostics-browser.test.ts","65c3b7c6b5b204b3e74bdef8a623e464160072ecb4e7e739a4abede1ef518123",normalTest],
 ["ifc-r372-source-cut.test.ts","63bc458513270c880392b9d1ee73a3371609c90b2d10d14837ad54534afa0161",source=>historicalRead(source,"readR372Ordinary(indexed)!")],
 ["ifc-r372-delta.ts","322b1a3cb534f5e0d16aa2c755e3f5458096ace025baf53d9378dc263d91ec07",source=>historicalRead(source,'readFileSync(indexed,"utf8")')],
 ["ifc-texture-pn-overlay.ts","d526e7fb808e3d5ed2b0f2ec82546f583dbe64d9f4a87ba04a0c2f244470f97d",source=>historicalRead(source,'readFileSync(pnSourcePath,"utf8")')],
 ["ifc-standalone-r370-portable.ts","1cf295c3d6d3fe05d02168668a7976b469b70dc16cb79336f27e75c1905c7b43",()=>"export const candidateUpdates=new Map("+JSON.stringify([...predecessor])+");"],
];
plugin({name:"ifc-integrated-inherited-corpus",setup(build){
 for(const [name,expected,transform] of files){
  const path=resolve(root,name);
  const pattern=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");
  build.onLoad({filter:pattern},()=>{
   const source=readFileSync(path,"utf8");assert.equal(hash(source),expected,path);
   return {contents:transform(source),loader:"ts",resolveDir:dirname(path)};
  });
 }
}});

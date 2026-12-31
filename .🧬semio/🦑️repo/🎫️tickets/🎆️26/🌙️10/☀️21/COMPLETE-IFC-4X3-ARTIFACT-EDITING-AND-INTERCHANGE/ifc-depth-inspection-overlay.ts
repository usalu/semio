/** 🔍 Adds an explicit read-only proof for the authored IFC4 extrusion depth. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {guardedUnitDepthUpdates} from "./ifc-r335-portable.ts";

const directory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io");
const owner=resolve(directory,"name-owner.ts"),proof=resolve(directory,"column-depth-proof.ts");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function replaceOnce(source:string,anchor:string,result:string){
  assert.equal(source.split(anchor).length,2,"Depth inspection anchor drift");
  return source.replace(anchor,()=>result);
}

export function inspectedDepthSources(){
  const ownerSource=readFileSync(owner,"utf8");
  assert.equal(hash(ownerSource),"1cbe591c774cbdf83de42e225ff82c43423e945203aaa0d1709d4619dd12f67c");
  const unitPin="5ec91a7fb3cf55302e8a8910e0cb3e9a230ca3770228a1051f69d95a0a9ccde2";
  const ordinaryProof=readFileSync(proof,"utf8");
  const proofSource=hash(ordinaryProof)===unitPin?ordinaryProof:guardedUnitDepthUpdates().get(proof);
  assert.ok(proofSource);
  assert.equal(hash(proofSource),unitPin);
  const proofNext=replaceOnce(proofSource,"profile:profile.id,unit:unit.unit,scene","profile:profile.id,unit:unit.unit,scale10:unit.scale10,scene");
  const anchor=" async prepareColumnDepth(revision:string,request:{product:bigint;value:string},control:PrivateLabelControl)";
  const ownerNext=replaceOnce(ownerSource,anchor,` /** 🔎 Inspect the current exact depth without allocating a write token or publishing history. */
 async inspectColumnDepth(revision:string,product:bigint,control:PrivateLabelControl){
  this.#check(revision);
  const source=this.#source,snapshot=this.#snapshot;
  if(source===undefined)throw Error("ifc.depth.source");
  const proof=await proveColumnDepth(snapshot,product,revision,()=>this.revision,control);
  const span=await depthSpan(source,proof.solid,control);
  control.signal.throwIfAborted();
  this.#check(revision);
  if(snapshot!==this.#snapshot||source!==this.#source)throw Error("ifc.depth.stale");
  const value=this.#depthCurrent.get(proof.solid)??span.raw;
  return {revision,product:proof.product,solid:proof.solid,representation:proof.representation,value,scale10:proof.scale10};
 }
`+anchor);
  return new Map([[owner,ownerNext],[proof,proofNext]]);
}

if(process.env.IFC_INSPECT_DEPTH_OVERLAY==="1"){
  const sources=inspectedDepthSources();
  Bun.plugin({name:"ifc-depth-inspection",setup(builder){
    builder.onResolve({filter:/(?:name-owner|column-depth-proof)[.]ts$/u},({path,resolveDir})=>{
      const file=path==="./column-depth-proof.ts"?proof:resolve(resolveDir??process.cwd(),path);
      if(sources.has(file))return {path:file};
    });
    builder.onLoad({filter:/(?:name-owner|column-depth-proof)[.]ts$/u},({path})=>{
      const contents=sources.get(resolve(path));
      if(contents!==undefined)return {contents,loader:"ts",resolveDir:dirname(path)};
    });
  }});
}

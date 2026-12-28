import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./reuse.json" with {type:"json"};

test("retained font reads only a validated publication of its live cut",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("export async function withRetainedFontArtifactV1<");
 expect(start).toBeGreaterThan(-1);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start)).replace("export async function", "async function"),db=new Database(":memory:");
 db.run("create table result (presence text, expected text)");for(const row of fixture.cases)db.run("insert into result values (?,?)",[row.presence,row.expected]);
 try{for(const row of fixture.cases){
  const phase={signal:new AbortController().signal},store={root:"/products",storage:{},control:phase},bytes=new Uint8Array([1]);let published=0,checked=0,rechecked=0,read=false,consumed=false;
  const ports:Record<string,unknown>={
   join:(...parts:string[])=>parts.join("/"),FONT_ASSET:"font",protocol:{owner:"owner",maximumAssetBytes:10,maximumManifestBytes:10,maximumFiles:1},
   readNativeCallerAuthorityV1:()=>({repositoryRoot:"/workspace"}),requireRetainedFontPreparationV1:(_claim:unknown,_invocation:unknown,control:unknown)=>{expect(control).toBe(phase);checked++;if(row.presence==="cancelled")throw Error("cancelled");return {sourceDigest:"digest"};},
   publishFontArtifactV1:async()=>{published++;},fontAssetRootV1:()=>"/products/cut/font",
   withRepositoryCacheStoreV1:async(_w:unknown,_id:unknown,_i:unknown,_c:unknown,run:Function)=>run(store,phase),
   withRepositoryArtifactV1:async(options:any,run:Function)=>{expect(options.phaseControl).toBe(phase);if(["missing","permission","invalid"].includes(row.presence))throw Error(row.presence);return run({});},
   withRepositoryArtifactTaskV1:async(_reader:unknown,_invocation:unknown,run:Function)=>run({path:"/artifact",control:phase,files:row.presence==="roster"?["other"]:["font"],recheck:async()=>{rechecked++;if(row.presence==="changed"&&rechecked===2)throw Error("changed");}}),
   readFile:async()=>{read=true;return bytes;},validateFontAsset:()=>{if(row.presence==="font")throw Error("invalid font");},
  };
  const fn=new Function(...Object.keys(ports),code+";return withRetainedFontArtifactV1;")(...Object.values(ports));let actual="reject";
  try{await fn({}, {capabilities:{}},phase,async(value:Uint8Array)=>{expect(value).toBe(bytes);consumed=true;});actual="accept";}catch{}
  const oracle=db.query("select expected from result where presence=?").get(row.presence) as {expected:string};expect(actual,row.name).toBe(oracle.expected);
  expect(published,row.name).toBe(row.presence==="cancelled"?0:1);expect(consumed,row.name).toBe(row.presence==="valid");
  if(read)expect(bytes[0],row.name).toBe(0);if(actual==="accept"){expect(checked).toBeGreaterThan(1);expect(rechecked).toBeGreaterThan(1);}
 }}finally{db.close();}
});

import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./reuse.json" with {type:"json"};

test("prepared reuse requires an authenticated, exact and valid publication",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("async function reusePreparedFontV1("),end=source.indexOf("/** 🏭️",start);expect(start).toBeGreaterThan(-1);expect(end).toBeGreaterThan(start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end)),db=new Database(":memory:");db.run("create table result (presence text, expected text)");for(const row of fixture.cases)db.run("insert into result values (?,?)",[row.presence,row.expected]);
 try{for(const row of fixture.cases){let built=false,checked=0,rechecked=0;const phase={signal:new AbortController().signal},store={root:"/products",storage:{},control:phase},bytes=new Uint8Array([1]);
 const ports:Record<string,unknown>={join:(...parts:string[])=>parts.join("/"),FONT_ASSET:"font",protocol:{owner:"owner",maximumAssetBytes:10,maximumManifestBytes:10,maximumFiles:1},fontAssetRootV1:()=>"/products/cut/font",lstat:async()=>{if(row.presence==="missing")throw Object.assign(Error("missing"),{code:"ENOENT"});if(row.presence==="permission")throw Object.assign(Error("denied"),{code:"EACCES"});return {};},withRepositoryArtifactV1:async(options:any,run:Function)=>{expect(options.phaseControl).toBe(phase);if(row.presence==="invalid")throw Error("receipt");return run({});},withRepositoryArtifactTaskV1:async(_reader:unknown,_invocation:unknown,run:Function)=>run({path:"/artifact",control:phase,files:row.presence==="roster"?["other"]:["font"],recheck:async()=>{rechecked++;if(row.presence==="changed"&&rechecked===2)throw Error("changed");}}),readFile:async()=>bytes,validateFontAsset:()=>{if(row.presence==="font")throw Error("invalid font");}};
 const fn=new Function(...Object.keys(ports),code+";return reusePreparedFontV1;")(...Object.values(ports));let actual="reject";try{const reused=await fn("/workspace",{},phase,store,(c:unknown)=>{expect(c).toBe(phase);checked++;if(row.presence==="cancelled")throw Error("cancelled");return {sourceDigest:"digest"};});actual=reused?"reuse":"build";built=!reused;}catch{}const oracle=db.query("select expected from result where presence=?").get(row.presence) as {expected:string};expect(actual,row.name).toBe(oracle.expected);if(actual==="reuse"){expect(checked).toBeGreaterThan(1);expect(rechecked).toBeGreaterThan(1);expect(bytes[0]).toBe(0);}expect(built).toBe(row.expected==="build");}}
 finally{db.close();}
});


test("a verified cut publication avoids the packer build",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("async function publishFontArtifactV1("),end=source.indexOf("/** 👓️",start),code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end));let built=0,reused=0;const control={},store={root:"/products"};
 const ports:Record<string,unknown>={join:(...parts:string[])=>parts.join("/"),manifest:"font/Cargo.toml",tool:"packer",readNativeCallerAuthorityV1:()=>({original:{buildMode:"prototype"}}),withRepositoryCacheStoreV1:async(_w:unknown,_p:unknown,_i:unknown,_c:unknown,run:Function)=>run(store,control),reusePreparedFontV1:async()=>{reused++;return true;},buildRepositoryCargoArtifacts:async()=>{built++;}};
 const fn=new Function(...Object.keys(ports),code+";return publishFontArtifactV1;")(...Object.values(ports));await fn("/workspace",{capabilities:{}},control,()=>({sourceRoot:"/cut",sourceDigest:"digest"}));expect(reused).toBe(1);expect(built).toBe(0);
});

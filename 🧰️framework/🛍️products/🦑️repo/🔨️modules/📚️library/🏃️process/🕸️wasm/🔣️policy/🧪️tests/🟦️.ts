import{test,expect}from"bun:test";
import{createRequire}from"node:module";
import{resolve,join,win32}from"node:path";
import{mkdtempSync,mkdirSync,writeFileSync,rmSync,realpathSync}from"node:fs";
import{tmpdir}from"node:os";
import{createHash}from"node:crypto";
import fixture from"./📸️source.json"with{type:"json"};
import schema from"./📸️source.schema.json"with{type:"json"};
import nested from"./🪞️nested.json"with{type:"json"};
import nestedSchema from"./🪞️nested.schema.json"with{type:"json"};
import{resolveRepositoryWasmSourceV1,type WasmSourcePortV1}from"../🟦️.ts";
import{readNativeCallerAuthorityV1}from"../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import{requireCheckoutSnapshotRootV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const authorityOf=(root:string,owner:string,args:readonly string[]=[])=>readNativeCallerAuthorityV1({
 version:1,buildMode:"release",repositoryRoot:root,codeRoot:root,artifactDirectory:join(root,"artifacts"),
 command:{kind:"native-owner-command",manifest:join(root,owner,"Cargo.toml"),workingDirectory:owner,program:"bun",arguments:args},
 transport:{maximumBytes:4096,maximumLines:32},child:{maximumElapsedMilliseconds:1000},network:{offline:true},
});

test("WASM source admits only the retained run snapshot and the issued owner",async()=>{
 const Ajv=createRequire(import.meta.url)("ajv").default;expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);
 const live=resolve("wasm-live"),snapshot=resolve("wasm-snapshot"),foreign=resolve("wasm-foreign"),digest="a".repeat(64),authority=authorityOf(live,"owner");
 const roots=new Map([["live",live],["snapshot",snapshot],["foreign",foreign],["other",snapshot]]);
 for(const row of fixture){
  const sourceRoot=roots.get(row.source),componentRoot=roots.get(row.component);
  if(sourceRoot===undefined||componentRoot===undefined)throw Error("Unknown fixture root");
  let holds=0;const port:WasmSourcePortV1={read:()=>row.pinned?{root:snapshot,origin:live,digest}:undefined,hold:async(root,origin)=>{holds++;return{root,origin,digest:"wrongDigest"in row&&row.wrongDigest?"b".repeat(64):digest};},physical:path=>"symlink"in row&&row.symlink&&path===join(snapshot,"owner")?join(foreign,"owner"):path},rs=join(sourceRoot,row.source==="other"?"other":"owner"),component=join(componentRoot,"component");
  if(row.accepted){const result=await resolveRepositoryWasmSourceV1(authority,rs,component,{},port);expect(result.owner,row.id).toBe("owner");expect(result.root,row.id).toBe(row.pinned?snapshot:live);if(row.pinned)expect(result.snapshot.SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST,row.id).toBe(digest);else expect(result.snapshot.SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST,row.id).toBeUndefined();}else await expect(resolveRepositoryWasmSourceV1(authority,rs,component,{},port),row.id).rejects.toThrow();
  expect(holds,row.id).toBe(row.pinned?1:0);
 }
});
test("issued outer command maps onto a separately verified inner snapshot",async()=>{
 const Ajv=createRequire(import.meta.url)("ajv").default;expect(new Ajv({strict:true}).compile(nestedSchema)(nested)).toBe(true);
 const scratch=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"wasm-roots-")),live=join(scratch,"live"),outer=join(scratch,"source-a"),rows="f\tCargo.toml\t"+"a".repeat(64)+"\t-\n",digest=createHash("sha256").update(rows).digest("hex"),inner=join(scratch,"c",digest.slice(0,12)),marker="sha256:"+"b".repeat(64),receipt=outer+".receipt.json",owner="pkg/owner",component="pkg/component";
 try{
  for(const root of[live,outer,inner])for(const path of[owner,component])mkdirSync(join(root,path),{recursive:true});writeFileSync(join(outer,owner,"📜️script.ts"),"");writeFileSync(join(inner,".snapshot.rows"),rows);writeFileSync(join(inner,".snapshot.json"),JSON.stringify({origin:live,digest,files:1,bytes:rows.length}));
  for(const row of nested){
   writeFileSync(receipt,JSON.stringify({version:1,mode:"root",consistent:row.change!=="inconsistent",digest:marker,liveRoot:live,snapshotRoot:outer}));
   const environment={SEMIO_SOURCE_SNAPSHOT:row.change==="marker"?"sha256:"+"c".repeat(64):marker,SEMIO_SOURCE_SNAPSHOT_RECEIPT:row.change==="receipt"?join(scratch,"foreign.receipt.json"):receipt},authority=authorityOf(live,owner,[join(row.change==="command"?live:outer,owner,"📜️script.ts")]),port:WasmSourcePortV1={read:()=>({root:inner,origin:live,digest:row.change==="inner"?"f".repeat(64):digest}),hold:async(root,origin)=>({root,origin,digest:(await requireCheckoutSnapshotRootV1(root,origin)).digest}),physical:realpathSync};
   const task=()=>resolveRepositoryWasmSourceV1(authority,join(outer,owner),join(row.change==="component"?live:outer,component),environment,port);
   if(row.accepted){const result=await task();expect(result.root).toBe(inner);expect(result.owner).toBe(owner);expect(result.rsDir).toBe(join(inner,owner));expect(result.componentDir).toBe(join(inner,component));expect(win32.relative("C:\\cut",win32.join("C:\\cut",owner)).replaceAll("\\","/")).toBe(owner);}else await expect(task(),row.id).rejects.toThrow();
  }
 }finally{rmSync(scratch,{recursive:true,force:true});}
});

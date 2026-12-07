/** 🔭️ Exercise the real native watcher and fenced scoped projection with physical renames. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstatSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,statSync,writeFileSync } from "node:fs";
import { dirname,join,resolve } from "node:path";
import { fileURLToPath,pathToFileURL } from "node:url";
import fg from "fast-glob";
const checkout=process.cwd();
const src=path=>pathToFileURL(join(checkout,path)).href;
const {runChangeJournalServiceV1}=await import(src("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/📜️journal/🟦️.ts"));
const {createWatchSupervisorV1}=await import(src("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔭️watch/🟨️.mjs"));
const {POLICY_V1}=await import(src("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/📨️protocol/🎚️policy/🟨️.mjs"));
const {createChangeJournalClientV1}=await import(src("🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes/🧭️client/🟦️.ts"));
const {readCoveredProjectionV1}=await import(src("🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes/projection-cache.ts"));
const ticket=fileURLToPath(new URL(".",import.meta.url));
const binary=resolve(process.argv[2]);
assert.ok(lstatSync(binary).isFile());
const fixture=JSON.parse(readFileSync(join(checkout,"🧰️framework/🔨️modules/📁️filesystem/📝️workspace/🧫️fixtures/scoped-inventory.json"),"utf8"));
const privateRoot=mkdtempSync(join(ticket,"🗑️generated","scoped-watch-"));
const root=join(privateRoot,"work"),directory=join(privateRoot,"journal"),file=join(privateRoot,"projection.json");
let service,started=[];
try{
 for(const entry of fixture.before){
  const path=join(root,entry.path);
  if(entry.directory)mkdirSync(path,{recursive:true});
  else {mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"native source");}
 }
 service=await runChangeJournalServiceV1({root,directory,fence:".fence",exclude:{rooted:[],names:[]},binary,watcherPolicy:POLICY_V1,
  createSupervisor:createWatchSupervisorV1,residentBytes:()=>0,log:(kind,detail)=>started.push({kind,detail})});
 const observe=()=>fg.sync(fixture.scope+"/**/*",{cwd:root,onlyFiles:false,dot:true,stats:true,followSymbolicLinks:false})
  .map(entry=>({path:entry.path,directory:entry.stats.isDirectory()}))
  .sort((a,b)=>a.path<b.path?-1:Number(a.path>b.path));
 const client=createChangeJournalClientV1({directory,root,environment:{}});
 let scans=0;
 const identity=()=>{
  const keys=[root,join(root,fixture.scope)].map(path=>{const facts=statSync(path,{bigint:true});return [facts.dev,facts.ino,facts.birthtimeNs].join(":");});
  return keys.join("/");
 };
 const baseline={client,file,policy:"neutral-scoped-paths-v1",scopes:[fixture.scope],opaque:{rooted:[],names:[]},
  physicalIdentity:identity,validate:value=>Array.isArray(value)&&value.every(row=>typeof row?.path==="string"&&typeof row?.directory==="boolean"),
  scan:async()=>{scans++;return observe();}};
 const read=()=>readCoveredProjectionV1({...baseline,signal:AbortSignal.timeout(14000)});
 const first=await read();assert.deepEqual(first,{value:fixture.before,reused:false});
 const warmed=await read();assert.deepEqual(warmed,{value:fixture.before,reused:true});
 for(const step of fixture.renames)renameSync(join(root,step.from),join(root,step.to));
 const changed=await read();assert.deepEqual(changed,{value:fixture.after,reused:false});
 const reused=await read();assert.deepEqual(reused,{value:fixture.after,reused:true});
 mkdirSync(join(root,"Outside"));renameSync(join(root,"Source/new.rs"),join(root,"Outside/new.rs"));
 const moved=await read();assert.deepEqual(moved,{value:fixture.after.filter(row=>row.path!=="Source/new.rs"),reused:false});
 assert.equal(scans,3);
 console.log(JSON.stringify({kind:"passed",binarySha256:createHash("sha256").update(readFileSync(binary)).digest("hex"),first,warmed,changed,reused,moved,scans,started}));
}catch(error){
 console.error(JSON.stringify({kind:"failed",started,error:String(error),stack:error.stack}));
 process.exitCode=2;
}finally{await service?.stop("scoped-fixture");rmSync(privateRoot,{recursive:true,force:true});}

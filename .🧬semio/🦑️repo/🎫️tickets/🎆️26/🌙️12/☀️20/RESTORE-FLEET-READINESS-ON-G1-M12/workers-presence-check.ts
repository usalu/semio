import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const root=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers"),generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12/🗑️generated");
const {hasStoredWorkersAsyncV1}=await import(pathToFileURL(join(root,"🟦️.ts")).href),{storeGateV1}=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts")).href);
const cases=JSON.parse(readFileSync(join(root,"🧪️tests/🔣️stored-presence.json"),"utf8")),scratch=mkdtempSync(join(generated,"workers-presence-")),db=new Database(":memory:");
try{
 const sql=db.query("SELECT EXISTS(SELECT 1 FROM json_each(?1) WHERE length(value) BETWEEN 1 AND 64 AND substr(value,1,1) GLOB '[A-Za-z0-9]' AND value NOT GLOB '*[^A-Za-z0-9._-]*' AND substr(value,-7)<>'-server') AS present");
 for(const row of cases){
  const store=join(scratch,row.name),base=join(store,"v1","origins");mkdirSync(base,{recursive:true});
  for(const name of row.directories)mkdirSync(join(base,name));for(const name of row.files)writeFileSync(join(base,name),"");
  const oracle=Boolean((sql.get(JSON.stringify(row.directories)) as {present:number}).present);
  if(await storeGateV1.settle(store)!=="ok")throw Error(`store gate failed: ${row.name}`);
  const actual=await hasStoredWorkersAsyncV1(store,new AbortController().signal);
  console.log(JSON.stringify({name:row.name,expected:row.present,oracle,actual}));
  if(actual!==row.present||actual!==oracle)throw Error(`presence mismatch: ${row.name}`);
 }
 const stopped=new AbortController(),reason=Error("cancelled");stopped.abort(reason);
 try{await hasStoredWorkersAsyncV1(scratch,stopped.signal);throw Error("cancellation ignored");}catch(error){if(error!==reason)throw error;}
 const pending=new AbortController(),probe=hasStoredWorkersAsyncV1(join(scratch,"worker-without-readiness-record"),pending.signal);pending.abort(reason);
 try{await probe;throw Error("pending cancellation ignored");}catch(error){if(error!==reason)throw error;}
 console.log("pre-aborted and pending cancellation preserved");
}finally{db.close();rmSync(scratch,{recursive:true,force:true});}

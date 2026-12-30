import assert from "node:assert/strict";
import { open, readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { requireJavascriptLocksInSyncV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";

const root=process.cwd(), output=join(import.meta.dirname,"🗑️generated");
const predecessor="20261228T051150604Z-74338-bn9dce";
const stop=new AbortController();
const interrupt=()=>stop.abort();
process.once("SIGINT",interrupt);
process.once("SIGTERM",interrupt);
try{
  console.log("Waiting for the accepted Bun lock refresh before retrying the named Flow owner.");
  while(true){
    const record=JSON.parse(await readFile(join(root,".cache","f","runs",predecessor,"run.json"),"utf8"));
    assert.equal(record.id,predecessor);
    if(record.state!=="running"){
      assert.equal(record.state,"finished");
      assert.equal(record.exitCode,0);
      break;
    }
    await delay(20_000,undefined,{signal:stop.signal});
  }
  requireJavascriptLocksInSyncV1(root,undefined,process.env);
  const file=await open(join(output,"flow-after-lock.log"),"wx");
  try{
    const child=Bun.spawn(["repo","run","semio-framework-os-flow-browser-package:wasm:release","--exclude-dependencies","--output=stream"],{cwd:root,stdin:"ignore",stdout:file.fd,stderr:file.fd,signal:stop.signal});
    assert.equal(await child.exited,0,"The named Flow Wasm producer did not complete successfully");
  }finally{await file.close();}
  const audit=await open(join(output,"flow-after-lock-audit.log"),"wx");
  try{
    const child=Bun.spawn(["repo","tools","exec","--light","bun","--",join(import.meta.dirname,"audit-release-artifacts.ts")],{cwd:root,stdin:"ignore",stdout:audit.fd,stderr:audit.fd,signal:stop.signal});
    assert.equal(await child.exited,0);
  }finally{await audit.close();}
  const rows=(await readFile(join(output,"flow-after-lock-audit.log"),"utf8")).split("\n").filter(line=>line.startsWith('{"request":')).map(line=>JSON.parse(line));
  const flow=rows.find(row=>JSON.stringify(row.request).toLowerCase().includes("flow"));
  assert(flow?.entries.some(entry=>entry.name.endsWith(".wasm")&&entry.bytes>8), "The Flow audit did not find a Wasm payload");
  assert(flow.entries.some(entry=>entry.name===".semio-artifact.json"),"The Flow artifact manifest is absent");
  console.log("The accepted named Flow producer published its release Wasm.");
}finally{
  process.removeListener("SIGINT",interrupt);
  process.removeListener("SIGTERM",interrupt);
}

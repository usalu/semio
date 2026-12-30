import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { requireJavascriptLocksInSyncV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";

const root = process.cwd(), ticket = import.meta.dirname;
const generated = join(ticket,"🗑️generated");
const source = "20261228T045617992Z-77703-x4gki6";
const signal = new AbortController();
const interrupt = () => signal.abort();
process.once("SIGINT",interrupt);
process.once("SIGTERM",interrupt);

async function verify(log: string, scope: string) {
  const lines=(await readFile(log,"utf8")).split("\n");
  if(lines.some(line=>line==="The requested Bun scope already satisfies its frozen lock check."))return;
  const report=lines.filter(line=>line.startsWith('{"scope":')).map(line=>JSON.parse(line)).find(value=>value.scope===scope&&"exit" in value);
  assert(report,scope+" did not report its resulting lock");
  assert.equal(report.exit,0);
  assert.equal(report.packagesChanged,report.examples.length,"Unexpected broad package changes");
  assert(report.examples.every((key:string)=>/point[-_]?plot/iu.test(key)),"A package unrelated to the removed PointPlot scope changed");
}

try {
  while(true){
    const status=JSON.parse(await readFile(join(root,".cache","f","runs",source,"run.json"),"utf8"));
    assert.equal(status.id,source);
    if(status.state!=="running"){
      assert.equal(status.state,"finished","Root lock command did not finish normally");
      assert.equal(status.exitCode,0,"Root lock command failed");
      break;
    }
    await delay(20_000,undefined,{signal:signal.signal});
  }
  await verify(join(generated,"jack-bun-root-lock.log"),".");
  const more=["♻️mit-bestand","✏️s","🌎️hub","🎓️teaching","🏢️semio-tech"];
  for(const [index,scope] of more.entries()){
    signal.signal.throwIfAborted();
    const log=join(generated,"jack-bun-lock-"+(index+1)+".log");
    const file=await import("node:fs/promises").then(fs=>fs.open(log,"wx"));
    let status;
    try{
      const child=Bun.spawn(["repo","tools","exec","--light","bun","--",join(ticket,"refresh-jack-blocking-js-locks.ts"),scope],{
        cwd:root,stdin:"ignore",stdout:file.fd,stderr:file.fd,signal:signal.signal
      });
      status=await child.exited;
    }finally{await file.close();}
    assert.equal(status,0,scope+" lock command failed");
    await verify(log,scope);
  }
  requireJavascriptLocksInSyncV1(root,undefined,process.env);
  console.log("Every scoped Bun dependency lock passed its canonical frozen check.");
}finally{
  process.removeListener("SIGINT",interrupt);
  process.removeListener("SIGTERM",interrupt);
}

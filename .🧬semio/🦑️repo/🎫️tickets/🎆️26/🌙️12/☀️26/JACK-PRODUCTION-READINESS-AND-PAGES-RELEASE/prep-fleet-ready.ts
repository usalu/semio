import assert from "node:assert/strict";
import {once} from "node:events";
import {nextHeldPreparationProbeV1} from "./prep-fleet-hold";
import { readFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { preparePersistentPhysicalLockV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import { readRemoteExecutionFleetLoadV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts";
import { releasePreparationStages } from "./release-run-cut";

const id = "20261229T150327867Z-74312-shonnq";
const root = process.cwd(), ticket = import.meta.dirname, stageRoot = join(ticket, "🗑️generated");
const record = join(root, ".cache", "f", "runs", id, "run.json");
const command = ["repo land batch --json", ...releasePreparationStages.map(stage=>relative(root,join(stageRoot,stage)))].join(" ");
const abort = new AbortController(), stop = () => abort.abort();
const lease = preparePersistentPhysicalLockV1(join(stageRoot,"prep-fleet-ready.l"));
try {
  assert(lease.tryLock("exclusive"), "The preparation fleet readiness check already has an owner");
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  let previous: string | undefined, ticks = 0, nextProbe = 0;
  console.log("Waiting for a schedulable worker before retrying the remote-only handshake.");
  for (;;) {
    abort.signal.throwIfAborted();
    lease.verify();
    const run = JSON.parse(await readFile(record, "utf8"));
    assert.equal(run.id,id);
    assert.equal(run.command,new TextDecoder().decode(Buffer.from(command).subarray(0,200),{stream:true}));
    if (run.state !== "running") {
      console.log(JSON.stringify({ preparation:run.state, exitCode:run.exitCode }));
      break;
    }
    assert(Number.isSafeInteger(run.pid)&&run.pid>0);
    process.kill(run.pid,0);
    const now=Date.now();
    if(nextProbe>now){
      await delay(Math.min(45_000,nextProbe-now),undefined,{signal:abort.signal});
      continue;
    }
    const fact = await readRemoteExecutionFleetLoadV1({root,environment:process.env,timeoutMilliseconds:4500,signal:abort.signal}).catch(error=>{
      if(abort.signal.aborted)throw abort.signal.reason;
      return undefined;
    });
    const ready = fact?.table.machines.filter(m=>m.headroom&&m.worker.state==="idle").length;
    const state = JSON.stringify({ available:fact!==undefined, idleWithHeadroom:ready });
    if (state !== previous || ticks++ % 10 === 0) console.log(state);
    previous=state;
    if (ready) {
      const environment = {...process.env};
      delete environment.SEMIO_RUN_ID;
      delete environment.SEMIO_RUN_DIRECTORY;
      lease.verify();
      const child=Bun.spawn(["repo","tools","exec","--light","bun","--",relative(root,join(ticket,"fleet-test-handshake.ts"))],{
        cwd:root,env:environment,stdin:"ignore",stdout:"pipe",stderr:"inherit",signal:abort.signal,
      });
      let outcome:unknown, reports=0;
      const observe=async()=>{
        let pending="";
        for await(const part of child.stdout.pipeThrough(new TextDecoderStream())){
          if(!process.stdout.write(part))await once(process.stdout,"drain",{signal:abort.signal});
          const lines=(pending+part).split("\n");
          pending=lines.pop()!.slice(0,16385);
          for(const line of lines){
            if(line.length>16384||!line.startsWith('{"file":'))continue;
            try{outcome=JSON.parse(line).outcome;reports++;}catch{}
          }
        }
      };
      const [result]=await Promise.all([child.exited,observe()]);
      if (result === 0) break;
      assert.equal(result,2,"Fleet handshake failed unexpectedly");
      const retry=reports===1?nextHeldPreparationProbeV1(outcome,Date.now()):undefined;
      if(retry!==undefined){
        nextProbe=retry;
        console.log("The hub is holding preparation test offers. Next check "+new Date(retry).toISOString());
      }
    }
    await delay(45_000, undefined, {signal:abort.signal});
  }
} catch(error) {
  if(!abort.signal.aborted)throw error;
  process.exitCode=130;
} finally {
  process.removeListener("SIGINT",stop);
  process.removeListener("SIGTERM",stop);
  lease.close();
}

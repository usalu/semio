import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { preparePersistentPhysicalLockV1 } from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import { SCHEDULER_POLICY_V1 } from "../../🟦️.ts";
import { createFileSchedulerStoreV1, type SchedulerStoreV1 } from "../../💾️store/🟦️.ts";
import { runScheduledV1 } from "../../🎟️ticket/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import schema from "./🔣️schema.json" with { type: "json" };

test("submission and first observation wait for one real writer handoff without stealing the lock", async () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  using db = new Database(":memory:");
  const oracle = db.query("SELECT ? = 'release' AS admitted");
  const base = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated");
  mkdirSync(base, { recursive: true });
  for (const row of fixture.cases) {
    const directory = mkdtempSync(join(base, "sched-submit-"));
    const holder = preparePersistentPhysicalLockV1(join(directory, "lock")), stop = new AbortController(), stopper = new Error("stopped");
    try {
      if (row.phase === "submit") expect(holder.tryLock()).toBe(true);
      let waits = 0;
      const inner = createFileSchedulerStoreV1(directory, { ...SCHEDULER_POLICY_V1, pollMs: 2 }, {
        host: () => ({ budgetMegabytes: 1024 }),
        signal: stop.signal,
        onWait: () => { if (++waits === 1) { if (row.writer === "release") holder.close(); else stop.abort(stopper); } },
      });
      let executions = 0, completedTransactions = 0;
      const transact: SchedulerStoreV1["transact"] = async (body, after, operation) => {
        const result = await inner.transact(body, after, operation);
        if (++completedTransactions === 1 && row.phase === "observe") expect(holder.tryLock()).toBe(true);
        return result;
      };
      const request = {
        id: "request", agent: "agent", workspace: "workspace", class: "compile", priority: "agent" as const,
        depth: 0, key: "requested CAD target",
        estimate: { class: "phase:compile", floorMegabytes: 0, learnedPeakMegabytes: 20, limitMegabytes: 20 },
      };
      const outcome = runScheduledV1({ ...inner, transact }, request, async () => {
        executions++;
        return { exit: "ok" };
      });
      if (row.executions === 1) expect((await outcome).exit).toBe("ok");
      else await expect(outcome).rejects.toBe(stopper);
      expect(executions).toBe(row.executions);
      expect(waits).toBeGreaterThan(0);
      expect(Boolean((oracle.get(row.writer) as { admitted: number }).admitted)).toBe(executions === 1);
    } finally {
      holder.close();
      rmSync(directory, { recursive: true, force: true });
    }
  }
});


test("attaching fences restart before a publication failure",async()=>{
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});
 const directory=mkdtempSync(join(base,"sched-attach-")),inner=createFileSchedulerStoreV1(directory,{...SCHEDULER_POLICY_V1,pollMs:2},{host:()=>({budgetMegabytes:1024})});
 const request={id:"first",agent:"agent",workspace:"workspace",class:"compile",priority:"agent" as const,depth:0,key:"capacity shared child",estimate:{class:"phase:compile",floorMegabytes:0,learnedPeakMegabytes:20,limitMegabytes:20}};
 let ready:()=>void=()=>undefined,release:()=>void=()=>undefined,attached=false,runs=0;
 const started=new Promise<void>(resolve=>{ready=resolve;}),held=new Promise<void>(resolve=>{release=resolve;});
 const first=runScheduledV1(inner,request,async()=>{runs++;ready();await held;return{exit:"ok"};});
 try{
  await started;
  const stale=Object.assign(Error("publication changed"),{code:"SEMIO_STALE_IMPLEMENTATION"});
  const transact:SchedulerStoreV1["transact"]=async(body,after,operation)=>inner.transact((state,at)=>{const transaction=body(state,at);if(transaction.events.some(event=>event.type==="attached"))throw stale;return transaction;},after,operation);
  await expect(runScheduledV1({...inner,transact},{...request,id:"second"},async()=>{runs++;return{exit:"ok"};},{onAttached:()=>{attached=true;}})).rejects.toBe(stale);
  expect(attached).toBe(true);expect(runs).toBe(1);
 }finally{release();await first;rmSync(directory,{recursive:true,force:true});}
});

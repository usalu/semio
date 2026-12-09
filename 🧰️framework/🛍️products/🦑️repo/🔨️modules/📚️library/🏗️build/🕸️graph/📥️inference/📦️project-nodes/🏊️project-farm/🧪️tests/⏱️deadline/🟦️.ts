/** ⏱️ Contract: a project that waits longer than `projectDeadlineMilliseconds` of the farm policy for a child (a pool that dispatches nothing, a starved machine) is answered `queue deadline` and leaves the queue, so the parent refuses it with the typed `graph.farm-job-failed` instead of waiting behind the farm for hours; a job that a child already started is not touched by it.
 * @see ../../🏊️pool/🟨️.mjs */
import{expect,test}from"bun:test";
import{dirname,join}from"node:path";
import{fileURLToPath,pathToFileURL}from"node:url";
import{GRAPH_FARM_POLICY_V1,QUEUE_DEADLINE_LOST_V1,createFarmV1}from"../../🏊️pool/🟨️.mjs";

const here=dirname(fileURLToPath(import.meta.url)),worker=join(here,"..","..","👷️worker","🟨️.mjs"),service=pathToFileURL(join(here,"..","🛑️hold","🧫️fixtures","🟨️.mjs")).href;
const farm=(options:Record<string,unknown>={})=>createFarmV1({entry:worker,service,session:{identity:"law"},workers:1,megabytes:100000,environment:{...process.env},accept:(identity:unknown)=>identity==="law",policy:{...GRAPH_FARM_POLICY_V1,holdRecheckMilliseconds:20,projectDeadlineMilliseconds:150},...options} as never);

test("the deadline is declared in the schema policy and named by the pool",()=>{
 expect(GRAPH_FARM_POLICY_V1.projectDeadlineMilliseconds).toBeGreaterThan(0);expect(GRAPH_FARM_POLICY_V1.projectDeadlineMilliseconds).toBeLessThan(GRAPH_FARM_POLICY_V1.jobTimeoutMilliseconds);expect(QUEUE_DEADLINE_LOST_V1).toBe("queue deadline");
});

test("a job no child is allowed to start is answered queue deadline and leaves the queue",async()=>{
 const pool=farm({width:()=>0}),started=performance.now(),outcome=await pool.run({n:0,delay:10});
 expect(outcome).toEqual({lost:QUEUE_DEADLINE_LOST_V1});expect(performance.now()-started).toBeGreaterThanOrEqual(100);expect(pool.snapshot.queued).toBe(0);
 await pool.close();
},30000);

test("a job a child started is not cut by the deadline of the queue",async()=>{
 const pool=farm({policy:{...GRAPH_FARM_POLICY_V1,holdRecheckMilliseconds:20,projectDeadlineMilliseconds:1000}});
 expect(await pool.ready).toBe(true);
 const outcome=await pool.run({n:1,delay:1600});
 expect(outcome.reply).toBeDefined();expect(outcome.lost).toBeUndefined();
 await pool.close();
},30000);

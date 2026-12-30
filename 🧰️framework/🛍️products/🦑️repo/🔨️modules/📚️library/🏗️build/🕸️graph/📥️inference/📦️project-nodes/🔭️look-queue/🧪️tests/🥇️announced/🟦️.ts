/** 🥇 Contract: an owner the fleet announces as stored is looked at before every ordinary look, first come first served, also when the pass asked for it before; after `announcedInARow` announced looks one ordinary look is served. The oracle is the order of the jobs a scripted farm of one child receives; the cases are the data file beside this one.
 * @see ../../🟨️.mjs `createLookQueueV1` */
import{expect,test}from"bun:test";
import{createLookQueueV1}from"../../🟨️.mjs";
import{TAKE_POLICY_V1}from"../../../📥️take/🟨️.mjs";
import table from"./🔣️.json"with{type:"json"};

const refuse=(name:string,reason:string)=>Error(name+": "+reason);
for(const row of table.cases)test(row.name,async()=>{
 const order:string[]=[],farm={width:()=>row.children,observe:async(job:any)=>{for(const owner of job.owners)order.push(owner.name);await Bun.sleep(10);return{looks:job.owners.map((owner:any)=>({name:owner.name,native:false,pipeline:false,head:[owner.name],verdict:"holds"}))};}};
 const queue=createLookQueueV1({farm:farm as never,jobOf:(name:string)=>({name}),refuse,policy:{maximumOwnersPerJob:1,jobsPerChild:1,leadJobsPerChild:1,assumedChildren:1,freshMilliseconds:60000,announcedInARow:3} as never});
 queue.start([row.start]);
 const asks=[...row.ordinary.map(name=>queue.ask(name)),...row.announced.map(name=>queue.ask(name,undefined,true))];
 const answers=await Promise.all(asks);
 expect(answers.map(answer=>(answer as{name:string}).name)).toEqual([...row.ordinary,...row.announced]);
 expect(order.slice(0,row.order.length)).toEqual(row.order);
 expect(new Set(order).size,"no owner is looked at twice").toBe(order.length);
});

test("the read takes announced owners in bulk and asks for their looks first",async()=>{
 const source=await Bun.file(new URL("../../../🟨️.mjs",import.meta.url)).text(),take=await Bun.file(new URL("../../../📥️take/🟨️.mjs",import.meta.url)).text();
 expect(TAKE_POLICY_V1.adoptConcurrency).toBeGreaterThanOrEqual(16);
 expect(take).toContain("concurrency: Math.min(policy.adoptConcurrency, Math.max(concurrency, fetchConcurrency))");
 expect(source).toContain('lane==="adopt"?takeAnnounced:takeAway');
 expect(source).toContain("lookQueue.ask(name,withdraw,away.announced===true)");
});

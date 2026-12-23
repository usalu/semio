
test("a queued gate is queued on the worker for at most the declared bound, taken or put back, says where it stands, ends at once when cancelled and runs here when the bound is over",async()=>{
 expect(rule.queueSeconds).toBe(600);
 for(const row of vectors.cases){
  let clock=0;const notices:string[]=[],cancel=new AbortController(),asked:{queue?:boolean;queueMilliseconds?:number}[]=[],placed:{queueMilliseconds?:number;requeueMilliseconds?:number}[]=[],timers=new Set<{at:number;fire:()=>void}>();
  const sleep=(milliseconds:number,signal?:AbortSignal)=>new Promise<void>((resolve,reject)=>{const timer={at:clock+milliseconds,fire:resolve};timers.add(timer);signal?.addEventListener("abort",()=>{timers.delete(timer);reject(new Error("aborted"));},{once:true});});
  const execute=(async(input:{queueMilliseconds?:number;requeueMilliseconds?:number})=>{placed.push(input);}) as never;
  const offload=(async(input:{queue?:boolean;queueMilliseconds?:number;signal?:AbortSignal;onStage?:(stage:string)=>void;ports?:{execute?:(spec:object)=>Promise<unknown>}})=>{
   asked.push(input);await input.ports?.execute?.({queueMilliseconds:input.queueMilliseconds});
   const stages=[...row.stages] as [number,string][],times=(rows:(number|null)[])=>rows.filter((at):at is number=>at!==null).map(at=>at*1000);
   for(let turn=0;turn<200;turn++){
    await new Promise(settled=>setImmediate(settled));
    if(input.signal?.aborted)return {kind:"local",reason:"cancelled",detail:""};
    clock=Math.max(clock,Math.min(...times([stages[0]?.[0]??null,row.doneAtSeconds,row.cancelAfterSeconds]),...[...timers].map(timer=>timer.at)));
    if(row.cancelAfterSeconds!==null&&clock>=row.cancelAfterSeconds*1000){cancel.abort();continue;}
    for(const timer of [...timers])if(timer.at<=clock){timers.delete(timer);timer.fire();}
    while(stages[0]!==undefined&&stages[0][0]*1000<=clock)input.onStage?.(stages.shift()![1]);
    if(row.doneAtSeconds!==null&&clock>=row.doneAtSeconds*1000)return done;
   }
   throw new Error("the fake worker ran out of turns");
  }) as never;
  const answer=await landRemoteFleetV1("/root",{},{offload,execute,now:()=>clock,sleep} as never,limits)({gate,changeset,language:"en",notice:line=>notices.push(line),signal:cancel.signal});
  expect(answer.kind,row.name).toBe(row.expect.kind);
  if(answer.kind==="unavailable")expect(answer.reason,row.name).toBe(row.expect.reason!);
  expect(Math.round(clock/1000),row.name).toBe(row.expect.endsAtSeconds);
  expect(asked[0],row.name).toMatchObject({queue:true,queueMilliseconds:rule.queueSeconds*1000});
  expect(placed[0],row.name+": the put-back phase has the same bound as the queue").toMatchObject({requeueMilliseconds:rule.queueSeconds*1000});
  expect(notices.length,row.name+": a line per poll while queued").toBeGreaterThan(0);
  expect(notices[0]).toContain("queued");
 }
});

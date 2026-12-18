/** 🧱️ The task ids of a plan with the ids each one waits for (dependencies the plan names but does not contain are ignored). */
export type DistributionPlanV1=Readonly<{tasks:Readonly<{tasks:Readonly<Record<string,unknown>>;dependencies:Readonly<Record<string,readonly string[]>>}>}>;

/** 🌊️ How a task ended: where it ran (`remote` on a named worker, whose outputs the remote cache restores on the requester, or `local`) and for how long. */
export type DistributedTaskV1=Readonly<{id:string;where:"remote"|"local";worker?:string;seconds:number}>;

/** 🚩️ Runs one task. `remote` is true when the scheduler offered it to the fleet; the runner answers where it really ran (a refused remote task is run locally by the runner). */
export type DistributionRunnerV1=(id:string,remote:boolean,signal:AbortSignal)=>Promise<Readonly<{where:"remote"|"local";worker?:string}>>;

const edges=(plan:DistributionPlanV1):ReadonlyMap<string,readonly string[]>=>{
 const ids=new Set(Object.keys(plan.tasks.tasks));
 return new Map([...ids].map(id=>[id,(plan.tasks.dependencies[id]??[]).filter(dependency=>ids.has(dependency)&&dependency!==id)]));
};

/** 🌊️ The waves of a plan: wave 0 holds the tasks without dependencies, wave n the tasks whose longest dependency chain has n tasks. Tasks of one wave are independent of each other. A cycle is refused. Pure.
 * @see ../🧪️tests/🐍️.py */
export function taskWavesV1(plan:DistributionPlanV1):readonly(readonly string[])[]{
 const graph=edges(plan),depth=new Map<string,number>(),visiting=new Set<string>();
 const visit=(id:string):number=>{
  const known=depth.get(id);if(known!==undefined)return known;
  if(visiting.has(id))throw Error(`task graph cycle at ${id}`);
  visiting.add(id);const value=Math.max(-1,...graph.get(id)!.map(visit))+1;visiting.delete(id);depth.set(id,value);return value;
 };
 for(const id of graph.keys())visit(id);
 const waves:string[][]=[];
 for(const id of [...graph.keys()].sort())(waves[depth.get(id)!]??=[]).push(id);
 return waves;
}

/** 🚀️ Runs a plan so that every independent task is started as soon as its dependencies are done, at most `concurrency` at once, each remotable one offered to the fleet. The first failure stops starting tasks, lets the running ones settle and is thrown. Returns one record per task in completion order.
 * @see https://doc.rust-lang.org/cargo/reference/build-scripts.html (the same wave model as a build script graph) */
export async function distributeTaskGraphV1(input:Readonly<{plan:DistributionPlanV1;concurrency:number;remotable:(id:string)=>boolean;run:DistributionRunnerV1;signal?:AbortSignal;now?:()=>number}>):Promise<readonly DistributedTaskV1[]>{
 const graph=edges(input.plan),now=input.now??Date.now,done=new Set<string>(),started=new Set<string>(),records:DistributedTaskV1[]=[],control=new AbortController(),signal=input.signal?AbortSignal.any([input.signal,control.signal]):control.signal;
 taskWavesV1(input.plan);
 let failure:unknown,failed=false;
 await new Promise<void>(finish=>{
  let running=0;
  const pump=():void=>{
   if(!failed)for(const [id,needs] of graph){
    if(running>=input.concurrency)break;
    if(started.has(id)||!needs.every(dependency=>done.has(dependency)))continue;
    started.add(id);running++;
    const begun=now();
    input.run(id,input.remotable(id),signal).then(where=>{records.push({id,where:where.where,...where.worker===undefined?{}:{worker:where.worker},seconds:Math.round((now()-begun)/100)/10});done.add(id);},error=>{if(!failed){failed=true;failure=error;control.abort(error);}}).finally(()=>{running--;pump();});
   }
   if(running===0)finish();
  };
  pump();
 });
 if(failed)throw failure;
 if(done.size!==graph.size)throw Error("task graph did not complete");
 return records;
}

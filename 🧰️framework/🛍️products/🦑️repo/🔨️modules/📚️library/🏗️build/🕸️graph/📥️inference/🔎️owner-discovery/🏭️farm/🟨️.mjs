import{fileURLToPath}from"node:url";
import{WALK_FARM_V1,createWalkFarmV1,reserveWalkFarmV1,walkFarmCapacityV1,walkFarmSizeV1}from"../../../🧮️derived-nodes/🧩️closure-kinds/🏭️walk-farm/🟨️.mjs";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🏭️ The declared limits of the owner discovery farm; the schema file is the single source. */
export const OWNER_FARM_V1=Object.freeze(structuredClone(schema.definitions.Policy.const));

const POLICY=Object.freeze({...WALK_FARM_V1,...OWNER_FARM_V1}),DERIVER=fileURLToPath(new URL("./👷️deriver/🟨️.mjs",import.meta.url)),farms=new Map();

/** 🚫️ Whether the environment switched the farm off. */
export const ownerFarmOffV1=(environment=process.env)=>environment[OWNER_FARM_V1.environment]===OWNER_FARM_V1.disabledValue;

const closeFarm=root=>{const held=farms.get(root);if(held===undefined)return;farms.delete(root);clearTimeout(held.idle);held.farm.close();};
process.on("exit",()=>{for(const root of[...farms.keys()])closeFarm(root);});

/** 🧮️ The children one farm of this process may run: the granted processors minus the one the parent uses and the memory the grant of the process leaves, never fewer than two (one child beside the parent gains nothing).
 * @param {{cpus:number;availableBytes:number}} capacity */
export const ownerFarmSizeV1=capacity=>walkFarmSizeV1(capacity,POLICY);

/**
 * 🏭️ The discovery farm of one workspace, shared by every caller of this process: `discover(request, signal)` answers `{facts, rows}` (the admission facts and the rows their discovery observed) from a child or rejects, and the caller discovers the owner itself (the farm is never a reason for a read to fail or wait: `ready()` is false until a child is up and the caller does not wait for it). Children are booked as walk-farm workers of the memory plan of the process tree (`reserveWalkFarmV1`), started on the first call and closed after `idleMilliseconds` without one; undefined when the farm is off or fewer than two children are granted.
 * @param {string} workspaceRoot @param {{environment?:Record<string,string|undefined>;capacity?:{cpus:number;availableBytes:number};size?:number;spawn?:Function;module?:string}} [options]
 * @see ./🧬️schema/🔣️.json
 */
export function ownerFactsFarmV1(workspaceRoot,{environment=process.env,capacity,size,spawn,module=DERIVER}={}){
 if(ownerFarmOffV1(environment))return undefined;
 let held=farms.get(workspaceRoot);
 if(held===undefined){
  const lease=size===undefined?reserveWalkFarmV1(ownerFarmSizeV1(capacity??walkFarmCapacityV1()),{policy:POLICY,environment,yield:()=>closeFarm(workspaceRoot)}):undefined,children=size??lease.workers;
  if(children<2){lease?.release();return undefined;}
  const farm=createWalkFarmV1({root:workspaceRoot,size:children,module,policy:POLICY,...lease?{lease}:{},...spawn?{spawn}:{}});
  farm.warm();
  held={farm,idle:undefined,api:Object.freeze({size:children,ready:()=>farm.ready(),discover:(request,signal)=>farm.derive({kind:"owner-facts",path:JSON.stringify(request),fact:null},signal).then(answer=>answer.fact),stats:()=>farm.stats()})};
  farms.set(workspaceRoot,held);
 }
 clearTimeout(held.idle);held.idle=setTimeout(()=>closeFarm(workspaceRoot),OWNER_FARM_V1.idleMilliseconds);held.idle.unref?.();
 return held.api;
}

/** 🛑️ Ends the discovery farm of one workspace now (a test, the end of a read). */
export const closeOwnerFactsFarmV1=closeFarm;

let heavyQueue=Promise.resolve();
const heavyFailure=(code,message)=>Object.assign(new Error(message),{code});

/**
 * 🐘️ Discovers one giant owner (a stale memo of at least `heavyRows` rows) in a child process of its own, one giant at a time: the child is booked in the memory plan of the process tree at the peak a giant measured (`heavyChildBytes`, 4 GiB: the child of `framework-os-dev` peaked at 3,931 MB resident, the three largest giants one after the other), answers `{facts, rows}` and is closed (the next giant starts when the child has exited), so the memory of the discovery goes back to the operating system before the next giant starts and the slice worker stays near its base. Rejects with `OWNER_FARM_HEAVY_*` when the farm is off, the plan leaves no room for the child, or the child cannot start or fails; the caller then discovers the owner itself (the farm is never a reason for a read to fail).
 * @param {string} workspaceRoot @param {Record<string,unknown>} request the same request `ownerFactsFarmV1(...).discover` takes
 * @param {{environment?:Record<string,string|undefined>;signal?:AbortSignal;spawn?:Function;module?:string;reserve?:typeof reserveWalkFarmV1}} [options]
 * @see ./🧪️tests/🐘️heavy-child
 */
export function ownerFactsHeavyV1(workspaceRoot,request,{environment=process.env,signal,spawn,module=DERIVER,reserve=reserveWalkFarmV1}={}){
 if(ownerFarmOffV1(environment))return Promise.reject(heavyFailure("OWNER_FARM_HEAVY_OFF","The owner discovery farm is off"));
 const run=async()=>{
  signal?.throwIfAborted();
  const policy={...POLICY,childBytes:OWNER_FARM_V1.heavyChildBytes,recycleBytes:OWNER_FARM_V1.heavyChildBytes*2},lease=reserve(1,{policy,environment});
  if(!(lease.workers>=1)){lease.release?.();throw heavyFailure("OWNER_FARM_HEAVY_REFUSED","The memory plan of the process leaves no room for a child of "+Math.round(OWNER_FARM_V1.heavyChildBytes/1048576)+" MB");}
  const farm=createWalkFarmV1({root:workspaceRoot,size:1,module,policy,lease,...environment===process.env?{}:{environment},...spawn?{spawn}:{}});
  try{
   farm.warm();
   if(!await farm.whenReady(POLICY.startTimeoutMilliseconds))throw heavyFailure("OWNER_FARM_HEAVY_START","The child of a giant owner did not become ready");
   return (await farm.derive({kind:"owner-facts",path:JSON.stringify(request),fact:null},signal)).fact;
  }finally{farm.close();for(let waited=0;farm.stats().children>0&&waited<750;waited++)await new Promise(done=>setTimeout(done,20));}
 };
 const next=heavyQueue.then(run,run);heavyQueue=next.then(()=>undefined,()=>undefined);return next;
}

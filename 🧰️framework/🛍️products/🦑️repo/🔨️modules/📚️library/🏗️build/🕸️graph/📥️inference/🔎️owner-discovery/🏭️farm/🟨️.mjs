import{fileURLToPath}from"node:url";
import{WALK_FARM_V1,createWalkFarmV1,reserveWalkFarmV1,walkFarmCapacityV1,walkFarmSizeV1}from"../../../🧮️derived-nodes/🧩️closure-kinds/🏭️walk-farm/🟨️.mjs";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{adoptedCapturedBuildLaunchV1}from"../../../../📥️source/🔏️closure/🚪️command/🟦️.ts";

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
  const farm=createWalkFarmV1({root:workspaceRoot,size:children,module,...module===DERIVER?{moduleName:"owner-deriver"}:{},launch:adoptedCapturedBuildLaunchV1()??null,policy:POLICY,...lease?{lease}:{},...spawn?{spawn}:{}});
  farm.warm();
  held={farm,idle:undefined,api:Object.freeze({size:children,ready:()=>farm.ready(),discover:(request,signal)=>farm.derive({kind:"owner-facts",path:JSON.stringify(request),fact:null},signal).then(answer=>answer.fact),stats:()=>farm.stats()})};
  farms.set(workspaceRoot,held);
 }
 clearTimeout(held.idle);held.idle=setTimeout(()=>closeFarm(workspaceRoot),OWNER_FARM_V1.idleMilliseconds);held.idle.unref?.();
 return held.api;
}

/** 🛑️ Ends the discovery farm of one workspace now (a test, the end of a read). */
export const closeOwnerFactsFarmV1=closeFarm;

const heavyFarms=new Map();
const heavyFailure=(code,message)=>Object.assign(new Error(message),{code});

/** 🐘️ The pool of the giant owners of a workspace: requests running now, the most that ran at once, the children it holds; none without a pool. */
export const ownerHeavyStateV1=root=>{const held=heavyFarms.get(root);return held===undefined?undefined:{active:held.active,peak:held.peak,children:held.children};};
const closeHeavyFarm=root=>{const held=heavyFarms.get(root);if(held===undefined)return;heavyFarms.delete(root);clearTimeout(held.idle);held.farm.close();};
process.on("exit",()=>{for(const root of[...heavyFarms.keys()])closeHeavyFarm(root);});

/** 🛑️ Ends the giant owner children of one workspace now (a test, the end of a read). */
export const closeOwnerHeavyFarmV1=closeHeavyFarm;

/**
 * 🐘️ Discovers one giant owner (a stale memo of at least `heavyRows` rows) in a child process of its own: the children are booked in the memory plan of the process tree at the peak a giant measured (`heavyChildBytes`, 4 GiB), as many as the plan grants up to `maximumHeavyChildren`, so giants run concurrently within the memory the machine has, and a child stays warm for the next giant (its caches, its parsed sources) until `heavyIdleMilliseconds` pass without one; a child that ends on memory is replaced. Failure, an off farm, a plan without room or an aborted request reject with a typed code and the caller discovers the owner itself.
 * @param {string} workspaceRoot @param {Record<string,unknown>} request the same request `ownerFactsFarmV1(...).discover` takes
 * @param {{environment?:Record<string,string|undefined>;signal?:AbortSignal;spawn?:Function;module?:string;reserve?:typeof reserveWalkFarmV1}} [options]
 * @see ./🧪️tests/🐘️heavy-child
 */
export async function ownerFactsHeavyV1(workspaceRoot,request,{environment=process.env,signal,spawn,module=DERIVER,reserve=reserveWalkFarmV1}={}){
 if(ownerFarmOffV1(environment))throw heavyFailure("OWNER_FARM_HEAVY_OFF","The owner discovery farm is off");
 signal?.throwIfAborted();
 let held=heavyFarms.get(workspaceRoot);
 if(held===undefined){
  const policy={...POLICY,childBytes:OWNER_FARM_V1.heavyChildBytes,recycleBytes:OWNER_FARM_V1.heavyChildBytes*2},lease=reserve(OWNER_FARM_V1.maximumHeavyChildren,{policy,environment});
  if(!(lease.workers>=1)){lease.release?.();throw heavyFailure("OWNER_FARM_HEAVY_REFUSED","The memory plan of the process leaves no room for a child of "+Math.round(OWNER_FARM_V1.heavyChildBytes/1048576)+" MB");}
  const farm=createWalkFarmV1({root:workspaceRoot,size:lease.workers,module,...module===DERIVER?{moduleName:"owner-deriver"}:{},launch:adoptedCapturedBuildLaunchV1()??null,policy,lease,...environment===process.env?{}:{environment},...spawn?{spawn}:{}});
  held={farm,idle:undefined,active:0,peak:0,children:lease.workers};heavyFarms.set(workspaceRoot,held);farm.warm();
 }
 clearTimeout(held.idle);held.active++;held.peak=Math.max(held.peak,held.active);
 try{
  if(!await held.farm.whenReady(POLICY.startTimeoutMilliseconds)){closeHeavyFarm(workspaceRoot);throw heavyFailure("OWNER_FARM_HEAVY_START","The child of a giant owner did not become ready");}
  return (await held.farm.derive({kind:"owner-facts",path:JSON.stringify(request),fact:null},signal)).fact;
 }finally{
  held.active--;
  if(heavyFarms.get(workspaceRoot)===held&&held.active===0){clearTimeout(held.idle);held.idle=setTimeout(()=>closeHeavyFarm(workspaceRoot),OWNER_FARM_V1.heavyIdleMilliseconds);held.idle.unref?.();}
 }
}

/** 🧭️ Answers one owner through the places that can discover it, cheapest first: the giant pool when its prior rows reach `heavyRows`, the farm, then, once, the giant pool when the farm child ended on it (it is the owner no regular child holds), and only last the parent; a failure of one place is told to `report` and passes the owner on, an abort is rethrown.
 * @see ./🧪️tests/🧭️ordered/🟦️.ts */
export async function discoverOwnerOrderedV1({priorRows,heavyRows,heavy,farm,parent,aborted,report}){
 let heavyTried=false;
 const viaHeavy=async why=>{
  if(heavy===undefined||heavyTried)return {answered:false};
  heavyTried=true;
  try{return {answered:true,value:await heavy(why)};}catch(error){if(aborted())throw error;report({place:"heavy",why,error});return {answered:false};}
 };
 if(priorRows>=heavyRows){const first=await viaHeavy("rows");if(first.answered)return first.value;}
 if(farm!==undefined)try{return await farm();}catch(error){if(aborted())throw error;report({place:"farm",error});const second=await viaHeavy("farm-ended");if(second.answered)return second.value;}
 return parent();
}

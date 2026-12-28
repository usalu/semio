import{machinePathV1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {join} from "node:path";
import {fenceMaterializedPathsV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {cacheTextV1} from "../../../🧾️ledger/🟦️.ts";
import policy from "../🔣️policy.json" with {type:"json"};
import {rustPartitionPlacementV1} from "../📂️paths/📍️placement.ts";
import {repositoryPartitionRowDirectoryV1} from "../📂️paths/🏠️short-root.ts";
import {MACHINE_STATE_PROTOCOL_V1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import placement from "../📂️paths/🧬️placement.json" with {type:"json"};

/** 🧺️ Sets the state variables of this process aside, so the state of a temporary checkout stays inside it; the returned call puts them back. */
export function setAsideMachineStateV1(environment:Record<string,string|undefined>=process.env):()=>void{
 const saved=[MACHINE_STATE_PROTOCOL_V1.environment,MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment,placement.environment].map(name=>[name,environment[name]] as const);
 for(const [name] of saved)delete environment[name];
 return ()=>{for(const [name,value] of saved)if(value!==undefined)environment[name]=value;};
}

/** 🗺️ The live store of a checkout: every declared partition directory and the plain control directory beside them. @see ../🔣️policy.json */
export function repositoryStoreDirectoriesV1(checkout:string):string[]{
 const rows=Object.values(policy.partitions) as readonly {directory:string;placement?:string}[];
 return[...rows.filter(row=>row.placement!=="short-root").map(row=>row.directory),".cache/b/c"].map(directory=>machinePathV1(checkout,directory)).concat(rows.filter(row=>row.placement==="short-root").map(row=>repositoryPartitionRowDirectoryV1(checkout,row)),rustPartitionPlacementV1()??[]);
}
/** 🚧️ Fences the live store of a checkout for the rest of this process: every later image, lease or partition path inside it is refused in English and German, so a test that reaches it fails at the reach instead of queueing behind peers. */
export function fenceRepositoryStoreV1(checkout:string):void{fenceMaterializedPathsV1(repositoryStoreDirectoriesV1(checkout),cacheTextV1("en","store.fenced",{root:checkout})+"\n"+cacheTextV1("de","store.fenced",{root:checkout}));}

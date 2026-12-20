import{WALK_FARM_V1,bindWalkFarmCapacityV1,createWalkFarmV1,reserveWalkFarmV1,walkFarmOffV1,walkFarmSizeV1}from"../🟨️.mjs";
import{useWalkFarmV1}from"../../🟨️.mjs";

/** 🔌️ The walk farm as the port the closure settlers start their children from: installed when this module loads, by the processes that infer the graph, so the settlers of every other process (the memo derivation of a command invocation) never reach the farm and the inference its children run.
 * @see ../../🟨️.mjs `useWalkFarmV1`, the settler that takes it */
export const WALK_FARM_PORT_V1=Object.freeze({policy:WALK_FARM_V1,off:walkFarmOffV1,size:walkFarmSizeV1,reserve:reserveWalkFarmV1,create:createWalkFarmV1,bindCapacity:bindWalkFarmCapacityV1});
useWalkFarmV1(WALK_FARM_PORT_V1);

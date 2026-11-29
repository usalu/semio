import type {ReplicaFactsV1} from "../../🟦️.ts";
import type {DoctorProbeV1} from "../📋️contract/🟦️.ts";

type BacklogApi=Readonly<{readBacklogFactsV1(storeRoot:string,now:number,signal?:AbortSignal):Promise<ReplicaFactsV1>}>;
type StoreApi=Readonly<{fleetStoreRootV1(root:string):string|undefined}>;

/** 🌊️ The replication backlog of the group store as facts: the replicas behind the declared bound with the busiest source of the events they still have to read, and the ticket files that look like tool output. Read-only; it ends with the signal. @see ../../../../../../🤝️shared-worktree/🔁️replica/🌊️backlog/🟦️.ts */
export const replicaProbeV1:DoctorProbeV1=Object.freeze({
 area:"replica",phase:1,
 async read(ports){
  const api=await ports.optional("replica-backlog") as BacklogApi|undefined,store=await ports.optional("fleet-store") as StoreApi|undefined;
  if(!api||typeof api.readBacklogFactsV1!=="function"||!store||typeof store.fleetStoreRootV1!=="function")return {unavailable:"The replication module is not installed in this checkout"};
  const root=ports.environment.SEMIO_FLEET_STORE_ROOT??store.fleetStoreRootV1(ports.root);
  if(root===undefined||root==="")return {unavailable:"This checkout shares no group store"};
  return {sections:{replica:await api.readBacklogFactsV1(root,ports.now(),ports.signal)}};
 },
});

import {randomBytes} from "node:crypto";
import {lstatSync} from "node:fs";
import {acquireQueuedResourceLease} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {acquireResourceLeaseNamespaceGuardV1,requireResourceLeaseNamespaceOpenV1,ResourceLeaseNamespacePendingErrorV1,resourceLeaseNamespaceDataPathV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/📦️namespace/🚧️fence/🟦️.ts";
import {repositoryCacheControlDirectoryV1,repositoryPartitionBaseDirectoryV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {NATIVE_DIRECTORY_SHARED_READ_POLICY_V1,nativeDirectorySharedReadResourceV1,withNativeDirectorySharedReadV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🤲️shared-read/🟦️.ts";
import {planOnlyInvocationV1} from "../../🧭️selection/📥️options/🟦️.ts";

/** 🧾️ The commands whose success means every task of their plan ran: their tasks are recorded with the key the plan computed. */
export const TASK_RECORDING_COMMANDS_V1:readonly string[]=Object.freeze(["run","run-many","affected"]);

/** 🧾️ Records the keys of the tasks of a plan whose command succeeded in the host content store, so the next plan of an unchanged task reports it up to date; dry runs record nothing. */
export async function recordPlanSuccessV1(options:Readonly<{root:string;args:readonly string[];keys:Readonly<Record<string,string>>;cas?:import("../../🗄️cas/🗃️store/🟦️.ts").CasStoreV1}>):Promise<number>{
 const{root,args,keys}=options;
 if(!TASK_RECORDING_COMMANDS_V1.includes(args[0]??"")||planOnlyInvocationV1(args)||Object.keys(keys).length===0)return 0;
 const partition=repositoryPartitionBaseDirectoryV1(root,"leases"),directory=repositoryCacheControlDirectoryV1(root),binding={directory,partition};
 const wait=NATIVE_DIRECTORY_SHARED_READ_POLICY_V1.sampleWaitMilliseconds,signal=AbortSignal.timeout(wait*2);
 try{
  requireResourceLeaseNamespaceOpenV1(binding);
  const leaseDirectory=resourceLeaseNamespaceDataPathV1(partition);
  for(const path of [directory,leaseDirectory]){
   const physical=lstatSync(path,{throwIfNoEntry:false});
   if(physical===undefined)return 0;
   if(!physical.isDirectory()||physical.isSymbolicLink())throw Error("Original task recording lease directory required");
  }
  const guard=await acquireResourceLeaseNamespaceGuardV1(binding,()=>acquireQueuedResourceLease({
   directory,resource:nativeDirectorySharedReadResourceV1(partition),mode:"shared",owner:randomBytes(16).toString("base64url"),sharedCohort:true,signal,timeoutMs:wait,maximumDatabaseBytes:16384,
  }));
  try{
   await withNativeDirectorySharedReadV1({leaseDirectory,imageDirectory:repositoryPartitionBaseDirectoryV1(root,"graph"),signal,timeoutMs:wait},async()=>{
    const[{createTaskRecorderV1},{workspaceIdV1}]=await Promise.all([import("../../🕸️graph/🧮️derived-nodes/🎯️task-state/🧾️records.mjs"),import("../../🏡️resident/📨️protocol/📍️endpoint/🏠️host/🟨️.mjs")]);
    const cas=options.cas??(await import("../../🗄️cas/🗃️store/🟦️.ts")).createCasStoreV1();
    await createTaskRecorderV1({directory:machinePathV1(root,".cache/b/g/m/task-keys"),cas}).record(workspaceIdV1(root),Object.entries(keys).map(([id,key])=>({id,key})));
   });
  }finally{guard.release();}
 }catch(error){if(error instanceof ResourceLeaseNamespacePendingErrorV1||(signal.aborted&&error===signal.reason)||/timed out/iu.test(String((error as Error)?.message)))return 0;throw error;}
 return Object.keys(keys).length;
}

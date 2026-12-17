import {realpathSync} from "node:fs";
import {acquireResourceLease} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {createCapacityControlV1} from "../🎛️control/🟦️.ts";

/** 🚦️ Queues direct and provisioned dependency synchronization before either takes a large host memory grant. */
export async function acquireDependencyEnsureTurnV1(root:string, args:readonly string[]):Promise<(() => void) | undefined>{
 if(args[0]!=="dependencies"||args[1]!=="ensure")return;
 const canonical=realpathSync(root),waiting=createCapacityControlV1();
 try{
  const lease=await acquireResourceLease({directory:machinePathV1(canonical,".cache","f","provision-leases"),resource:"dependencies-ensure:"+canonical,mode:"exclusive",signal:waiting.control.signal});
  return ()=>lease.release();
 }finally{waiting.dispose();}
}

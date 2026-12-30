import{fileURLToPath}from"node:url";
import{readSealedPointerV1,sealedEntryOfV1}from"../../../../🏛️sealed/🟦️.ts";
import{repositoryCommandKernelKeyV1}from"../../../../⌨️command/🧭️selection/🟦️.ts";
import type{RemoteImplementationFloorV1}from"../📐️policy/🟦️.ts";

const DOOR=fileURLToPath(new URL("../../../../🏛️sealed/🚪️entry/🟦️.ts",import.meta.url));

/** ⌨️ The command entry whose promotion says from when the tools a worker runs are. */
export const IMPLEMENTATION_TASK_ENTRY_V1=fileURLToPath(new URL("../../../../⌨️command/🏃️task/🟦️.ts",import.meta.url));

/** 🪜️ The implementation this machine runs: the digest and promotion time of the sealed `kernel` (default: the door) of the checkout (the store of the partition pin when the process runs below one), `undefined` while no snapshot is promoted. It reads two small files and runs nothing.
 * @see ../📐️policy/🟦️.ts `remoteImplementationFloorMetV1`, ../../../../🏛️sealed/🚦️trampoline/🟦️.ts the same door entry */
export function localImplementationV1(root:string,environment:Readonly<Record<string,string|undefined>>=process.env,kernel:string=DOOR):RemoteImplementationFloorV1|undefined{
 const store=environment.SEMIO_SEALED_PARTITION_PIN?environment.SEMIO_SEALED_PARTITION_ROOT??root:root;
 try{
  const pointer=readSealedPointerV1(sealedEntryOfV1(store,repositoryCommandKernelKeyV1(kernel)));
  return pointer===undefined?undefined:Object.freeze({digest:pointer.digest,promotedAtMs:pointer.promotedAtMs});
 }catch{return undefined;}
}

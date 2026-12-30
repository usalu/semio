import {relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {readSealedLoaderV1,readSealedPointerV1,readSealedReceiptV1,readSealedSnapshotV1,sealedEntryOfV1} from "../../🏛️sealed/🟦️.ts";
import {hostImplementationV1,hostServiceRevisionPathsV1} from "../🛰️plan/🟦️.ts";
import {sealedServiceRevisionV1} from "./🔖️equivalent/🟦️.ts";
import {createPinnedSuccessorV1} from "./📌️pinned/🟦️.ts";
import {partitionRootOfV1,readPartitionPinV1} from "../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";

/** 🏷️ What the tree wants the host service to run: the digest of that implementation, and the reason it must not be loaded when it cannot be sealed (bilingual). */
export type HostIdentityV1=Readonly<{implementation:string;blocked?:string}>;

/** 🔌️ The seams of the tests: the entry of the store, the revision of the live code and the syntax check of its files. */
export type HostIdentityPortsV1=Readonly<{entry?:string;revision?:()=>string;successor?:typeof createPinnedSuccessorV1;syntaxRows?:(root:string,paths:readonly string[])=>Promise<readonly Readonly<{path:string;line:number;column:number;message:string}>[]>}>;

const SHA256=/^[0-9a-f]{64}$/u,library=fileURLToPath(new URL("../../",import.meta.url));
/** 🔑️ The key under which the promoter publishes its pointer: the path of the sealed entry below the checkout that owns this module, never below the root of the asking client (a client that runs a snapshot of another checkout than the one it asks about would otherwise look under a key nobody published and never follow the service that came up).
 * @see ../../⌨️command/🧭️selection/🟦️.ts `repositoryCommandKernelKeyV1` */
export async function hostSealedEntryKeyV1():Promise<string>{
 const{repositoryCommandKernelKeyV1}=await import("../../⌨️command/🧭️selection/🟦️.ts");
 return repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../🏛️sealed/🚪️entry/🟦️.ts",import.meta.url)));
}

/** 🧭️ The identity a running host service compares itself with, from the tree it was started in. A service that keeps failing deterministically (`failing`) takes any newer seal as another implementation: the revision of its host code says nothing about the modules it runs. A pinned host verifies its complete group first and then follows the newest published set as soon as that holds other service code and nobody uses the service (`idle`); a host whose pin lies in the store of another checkout keeps its group; a door-only sealed host follows the pointer of the store: a pointer exists only for a snapshot that was parsed, booted and checked by the promoter, and it is read back intact (snapshot, loader and receipt) before it counts, so a promotion that failed or a damaged store never moves it. A live host recomputes its identity from the files that make up the service (`HostPolicy.serviceRevisionFiles`) and accepts a changed one only when every named file still parses, so a half-finished edit never replaces a working service. The answer keeps `running` as the implementation whenever nothing newer is wanted.
 * @see ../🛰️plan/🟦️.ts `hostImplementationV1`, ../../🏛️sealed/🟦️.ts the store, ../../🏡️resident/🔄️reload/🟨️.mjs the caller */
export function hostReloadIdentityV1(root:string,environment:NodeJS.ProcessEnv,running:string,ports:HostIdentityPortsV1={}):(signal?:AbortSignal,failing?:boolean,idle?:boolean)=>Promise<HostIdentityV1>{
 let successor:ReturnType<typeof createPinnedSuccessorV1>|undefined;
 return async(_signal,failing=false,idle=true)=>{
  if(environment.SEMIO_SEALED_PARTITION_PIN){
   if(hostImplementationV1(root,environment)!==running)throw Error("The sealed host implementation digest disagrees");
   const store=partitionRootOfV1(root,environment);
   if(resolve(store)!==resolve(root))return {implementation:running};
   if(successor===undefined){const group=readPartitionPinV1(store,environment.SEMIO_SEALED_PARTITION_PIN);if(group===undefined)return {implementation:running};successor=(ports.successor??createPinnedSuccessorV1)({root:store,group,running});}
   return successor(failing,idle);
  }
  const door=environment.SEMIO_SEALED_DOOR_DIGEST;
  if(door!==undefined&&SHA256.test(door)){
   const store=sealedEntryOfV1(root,ports.entry??await hostSealedEntryKeyV1()),pointer=readSealedPointerV1(store);
   if(pointer===undefined)return{implementation:running,blocked:"no sealed snapshot is published / kein versiegelter Schnappschuss veröffentlicht"};
   if(pointer.digest===running)return{implementation:running};
   const named=pointer.digest.slice(0,12);
   if(readSealedSnapshotV1(store,pointer)===undefined||readSealedLoaderV1(store,pointer)===undefined)return{implementation:pointer.digest,blocked:`the sealed snapshot ${named} is damaged or incomplete / der versiegelte Schnappschuss ${named} ist beschädigt oder unvollständig`};
   if(readSealedReceiptV1(store,pointer.digest)===undefined)return{implementation:pointer.digest,blocked:`the sealed snapshot ${named} has no seal receipt / der versiegelte Schnappschuss ${named} hat keine Siegelquittung`};
   const kept=failing?undefined:sealedServiceRevisionV1(root,store,running);
   if(kept!==undefined&&kept===sealedServiceRevisionV1(root,store,pointer.digest))return{implementation:running};
   return{implementation:pointer.digest};
  }
  const wanted=hostImplementationV1(root,environment,ports.revision);
  if(wanted===running)return{implementation:wanted};
  const paths=hostServiceRevisionPathsV1().map(path=>relative(root,resolve(library,path)).split("\\").join("/")),rows=await(ports.syntaxRows??(async(base,files)=>(await import("../../🏛️sealed/📤️promotion/🟦️.ts")).syntaxRowsOfPathsV1(base,files)))(root,paths);
  return rows.length===0?{implementation:wanted}:{implementation:wanted,blocked:`${rows[0]!.path}:${rows[0]!.line}:${rows[0]!.column} ${rows[0]!.message}`};
 };
}

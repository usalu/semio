import{nativeAsifBirthReserveAdmittedV1,nativeAsifFormatAssociationV1,nativeAsifNoMountDeviceV1}from"../🟦️.ts";

type Association=Readonly<{image:string;device:string;before:Readonly<{dev:string;ino:string;format:"asif"}>;after:Readonly<{dev:string;ino:string;format:"asif"}>;rows:readonly Readonly<{image:string;devices:readonly string[];mounts:readonly string[]}>[]}>;
type Evidence=Readonly<{facts:unknown;association:Association}>;
type CleanupObservation=Readonly<{state:"absent"}|{state:"exact";device:string}|{state:"ambiguous"}>;
/** 🔌️ The real creator supplies each port under its retained writer and accepted physical cleanup. */
export type AsifBirthPortsV1=Readonly<{check():void;checkCleanup():void;reserve():Promise<unknown>;create():Promise<Association["before"]>;attach():Promise<void>;observe():Promise<Evidence>;format(device:string):Promise<void>;observeCleanup():Promise<CleanupObservation>;detach(device:string):Promise<void>;verifyInactive():Promise<boolean>}>;
/** 🧱️ Executes a creator-owned unformatted birth while retaining exact cleanup on every exit. */
export async function runOwnedAsifBirthV1(input:Readonly<{image:string;filesystemBytes:number}>,ports:AsifBirthPortsV1):Promise<void>{
 ports.check();const initialReserve=await ports.reserve();ports.check();if(!nativeAsifBirthReserveAdmittedV1(initialReserve))throw Error("Measured ASIF birth reserve required");let attempted=false,device:string|undefined,baseline:Association["before"]|undefined,failed=false,failure:unknown;
 try{const created=await ports.create();ports.check();if(created.format!=="asif"||!/^\d+$/.test(created.dev)||!/^\d+$/.test(created.ino))throw Error("Original ASIF creator identity required");baseline=created;attempted=true;await ports.attach();ports.check();
  const admit=async()=>{const observed=await ports.observe();ports.check();const found=nativeAsifNoMountDeviceV1(observed.facts),association=observed.association;if(found===undefined||(observed.facts as {expectedBytes?:unknown}).expectedBytes!==input.filesystemBytes||association.image!==input.image||association.device!==found||!nativeAsifFormatAssociationV1(association))throw Error("Exact original unmounted ASIF device required");if(baseline!.dev!==association.before.dev||baseline!.ino!==association.before.ino||device!==undefined&&device!==found)throw Error("Original ASIF device association changed");device=found;baseline=association.before;};
  await admit();await admit();const currentReserve=await ports.reserve();ports.check();if(!nativeAsifBirthReserveAdmittedV1(currentReserve))throw Error("Measured ASIF format reserve required");await ports.format(device!);ports.check();
 }catch(error){failed=true;failure=error;}
 if(attempted){try{ports.checkCleanup();const current=await ports.observeCleanup();ports.checkCleanup();if(current.state==="ambiguous")throw Error("Ambiguous ASIF attachment retained");if(current.state==="exact"){if(device!==undefined&&current.device!==device)throw Error("Original ASIF cleanup device changed");await ports.detach(current.device);ports.checkCleanup();}if(!await ports.verifyInactive())throw Error("ASIF attachment remains unresolved");ports.checkCleanup();}catch(error){if(failed)throw new AggregateError([failure,error],"ASIF birth and physical cleanup failed");throw error;}}
 if(failed)throw failure;
}

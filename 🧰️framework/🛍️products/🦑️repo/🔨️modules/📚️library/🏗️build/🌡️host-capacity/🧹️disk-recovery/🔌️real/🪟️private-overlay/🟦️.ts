import {join} from "node:path";
import policy from "../../../../📸️snapshot/🔣️.json" with {type:"json"};
import {snapshotLeaseOwnerV1,snapshotLeaseTakeV1} from "../../../../📸️snapshot/🔒️lease/🟦️.ts";
import {snapshotLaneReadersV1} from "../../../../📸️snapshot/👁️lane-readers/🟦️.ts";

type Ports=Readonly<{owner:(base:string,name:string)=>boolean;claim:(base:string,name:string)=>Promise<(()=>void)|undefined>}>;
const privateName=(name:string)=>/^o-[0-9a-f]{12}$/u.test(name);
export const PRIVATE_OVERLAY_PORTS_V1:Ports=Object.freeze({owner:(base,name)=>snapshotLeaseOwnerV1(join(base,policy.storage.directory),name,policy.storage.lockSuffix)!==undefined||snapshotLaneReadersV1(join(base,policy.storage.directory),name)>0,claim:(base,name)=>snapshotLeaseTakeV1(join(base,policy.storage.directory),name,policy.storage.lockSuffix,process.pid,false)});
/** 🛡️ Avoids walking a private overlay while its owner is alive. */
export function privateOverlayCandidateV1(base:string,name:string,ports:Ports=PRIVATE_OVERLAY_PORTS_V1):boolean{return !privateName(name)||!ports.owner(base,name);}
/** 🔒️ Holds the same snapshot custody across removal, closing the selection-to-deletion race. */
export async function withPrivateOverlayClaimV1<T>(base:string,name:string,ports:Ports,body:()=>Promise<T>):Promise<T|undefined>{if(!privateName(name))return body();const release=await ports.claim(base,name);if(!release)return undefined;try{return await body();}finally{release();}}

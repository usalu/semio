import {encodePreparedLayoutReadyV1,preparedLayoutActivationDigestV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/📨️layout-ready/🟦️.ts";

/** 🪪️ Matches a received serve to the authenticated original playground selection. */
export function receivedServeSelectionV1(request:Readonly<{variant:string;renderer:string;profile:string;sourceCut?:boolean}>|null,args:readonly string[],mode:string):boolean{
 return request?.sourceCut===true&&request.variant===args[0]&&request.renderer==="react"&&request.renderer===args[1]&&request.profile===args[2]&&request.profile===mode;
}

/** 🕰️ Publishes readiness only while its owning serve remains live. */
export function startServeReadinessV1(poll:(isDead:()=>boolean)=>Promise<"ready"|"dead"|"timeout">,publish:()=>void,prepare?:()=>Promise<void>):Readonly<{stop:()=>void;settled:Promise<void>}>{
 let live=true;
 const settled=poll(()=>!live).then(async outcome=>{if(live&&outcome==="ready"){await prepare?.();if(live)publish();}});
 return Object.freeze({stop:()=>{live=false;},settled});
}

/** 📨️ Publishes the exact retained Layout identity only after listener and custody proof. */
export async function publishLayoutReadinessV1(value:Readonly<{pid:number;nonce:string;sourceDigest:string;port:number;hubOrigin:string;receipt:unknown}>,recheck:()=>void,challenge:()=>Promise<void>,current:()=>unknown,publish:(wire:string)=>void):Promise<void>{
 recheck();await challenge();const activationSha256=preparedLayoutActivationDigestV1(value.receipt);if(preparedLayoutActivationDigestV1(current())!==activationSha256)throw Error("Prepared Layout activation changed");recheck();publish(encodePreparedLayoutReadyV1({version:1,kind:"layout-ready",pid:value.pid,nonce:value.nonce,sourceDigest:value.sourceDigest,profile:"release",port:value.port,activationSha256,hubOrigin:value.hubOrigin}));
}

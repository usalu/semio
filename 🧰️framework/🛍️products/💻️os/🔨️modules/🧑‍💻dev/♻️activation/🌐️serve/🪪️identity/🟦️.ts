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

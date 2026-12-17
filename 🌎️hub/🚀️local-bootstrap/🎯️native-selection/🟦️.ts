import {createHash,randomBytes} from "node:crypto";
import {parseDirectorySessionAuthorityJsonV1} from "@semio-tech/framework/directory/io/text/session-authority-v1";
import {parseDocumentOpenPlanV1} from "@semio-tech/framework-os/modules/directory/schema/document-open";
import {checkResourceLeaseControl} from "@semio-tech/process/leases";
import {withLocalHubRunTaskV1,type LocalHubRun} from "../🏃️execution/🟦️.ts";

type Session=ReturnType<typeof parseDirectorySessionAuthorityJsonV1>;
type Plan=ReturnType<typeof parseDocumentOpenPlanV1>;
type Coordinates=Readonly<{spaceId:string;documentId:string;mountedPlugins:readonly string[];surfaceId?:string}>;

/** 🧷️ Checks the session and authorized document plan against the exact issued native credential. */
export function selectNativeDocumentV1(origin:string,envelope:Readonly<Record<string,unknown>>,session:Session,plan:Plan,requested:Coordinates,now:number){
 const sessionId=envelope.sessionId;if(typeof sessionId!=="string"||sessionId.length===0||Buffer.byteLength(sessionId)>256||envelope.clientClass!=="native"||envelope.sessionKind!=="development-local"||session.sessionKind!=="development-local"||session.authorizationGeneration!==envelope.authorizationGeneration||session.expiresAt!==envelope.expiresAt||session.expiresAt<=now)throw Error("Exact live native session required");
 const u32=(n:number)=>{const b=Buffer.alloc(4);b.writeUInt32BE(n);return b},u64=(n:number)=>{const b=Buffer.alloc(8);b.writeBigUInt64BE(BigInt(n));return b},i64=(n:number)=>{const b=Buffer.alloc(8);b.writeBigInt64BE(BigInt(n));return b};
 const id=Buffer.from(sessionId),user=Buffer.from(session.userId);
 const binding=createHash("sha256").update(Buffer.concat([Buffer.from("semio/hub/directory-event-page/session-binding/v1\0"),u32(id.length),id,u32(user.length),user,u64(session.authorizationGeneration),i64(session.expiresAt)])).digest("hex");
 const port=origin.startsWith("http://127.0.0.1:")?Number(origin.slice(17)):0;
 if(binding!==session.sessionBindingSha256||plan.scope.spaceId!==requested.spaceId||plan.scope.documentId!==requested.documentId||!requested.mountedPlugins.includes(plan.package.pluginId)||requested.surfaceId!==undefined&&plan.surface.surfaceId!==requested.surfaceId||plan.surface.rendererTarget!=="wgpu"||!plan.grant.read||!/^http:\/\/127\.0\.0\.1:[1-9][0-9]{0,4}$/u.test(origin)||port>65535)throw Error("Exact authorized native document plan required");
 return Object.freeze({version:1,origin,userId:session.userId,sessionBindingSha256:binding,spaceId:requested.spaceId,documentId:requested.documentId,pluginId:plan.package.pluginId,appId:plan.surface.appId});
}

async function text(response:Response,limit:number,check:()=>void):Promise<string>{
 if(!response.ok||!response.body)throw Error("Native selection authority refused");const reader=response.body.getReader(),chunks:Uint8Array[]=[];let size=0;
 try{for(;;){check();const part=await reader.read();if(part.done)break;size+=part.value.byteLength;if(size>limit||chunks.length>=256)throw Error("Native selection authority response exceeded bound");chunks.push(part.value);}return new TextDecoder("utf-8",{fatal:true}).decode(Buffer.concat(chunks));}finally{await reader.cancel().catch(()=>{});reader.releaseLock();}
}

/** 📥️ Uses one retained local Hub run and its exact native session for both authority reads. */
export function issueNativeDocumentSelectionV1(run:LocalHubRun,envelope:Record<string,unknown>,requested:Coordinates,signal:AbortSignal,onSurface?:(surfaceId:string)=>void):Promise<ReturnType<typeof selectNativeDocumentV1>>{
 return withLocalHubRunTaskV1(run,async control=>{
  if(typeof envelope.capability!=="string"||!envelope.capability)throw Error("Original native credential required");
  if(!/^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$/u.test(requested.spaceId)||!/^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$/u.test(requested.documentId)||!requested.mountedPlugins.length||requested.mountedPlugins.some(plugin=>plugin.length>64||!/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(plugin))||requested.surfaceId!==undefined&&!/^[A-Za-z0-9][A-Za-z0-9._:@/*#-]{0,255}$/u.test(requested.surfaceId))throw Error("Bounded native document coordinates required");
  const origin=`http://127.0.0.1:${run.port}`,headers={authorization:`Bearer ${envelope.capability}`},check=()=>{signal.throwIfAborted();checkResourceLeaseControl(control);},active=AbortSignal.any([control.signal,signal,AbortSignal.timeout(10000)]);
  check();const session=parseDirectorySessionAuthorityJsonV1(await text(await fetch(`${origin}/auth/sessions/me`,{headers,signal:active}),2048,check));
  const route=`${origin}/spaces/${encodeURIComponent(requested.spaceId)}/documents/${encodeURIComponent(requested.documentId)}/open-plan`;
  const response=await fetch(route,{method:"POST",headers:{...headers,"content-type":"application/json"},signal:active,body:JSON.stringify({schema:"semio.hub.document-open-intent/v1",version:1,scope:{spaceId:requested.spaceId,documentId:requested.documentId},...(requested.surfaceId===undefined?{}:{requestedSurfaceId:requested.surfaceId}),clientInstanceId:`native-selection-${randomBytes(8).toString("hex")}`})});
  const plan=parseDocumentOpenPlanV1(JSON.parse(await text(response,65536,check)),Date.now());check();
  const after=parseDirectorySessionAuthorityJsonV1(await text(await fetch(`${origin}/auth/sessions/me`,{headers,signal:active}),2048,check));
  if(after.userId!==session.userId||after.sessionBindingSha256!==session.sessionBindingSha256||after.authorizationGeneration!==session.authorizationGeneration||after.expiresAt!==session.expiresAt||after.sessionKind!==session.sessionKind)throw Error("Native selection session changed");
  check();const selected=selectNativeDocumentV1(origin,envelope,after,plan,requested,Date.now());onSurface?.(plan.surface.surfaceId);return selected;
 });
}

import{parseDirectorySessionAuthorityJsonV1}from"@semio-tech/framework/directory/io/text/session-authority-v1";
import{isLocalSessionTokenV1}from"@semio-tech/framework-os/modules/directory/local-session/broker/schema";

type NativeSelection=Readonly<{origin:string;spaceId:string;documentId:string;appId:string;userId:string}>;
type NativeEnvelope={clientClass:string;sessionId:string;authorizationGeneration:number;expiresAt:number;capability:string};
type NativePorts=Readonly<{issue:()=>Promise<NativeEnvelope>;readSession:(token:string)=>Promise<Readonly<{status:number;body:string}>>;launch:(request:Readonly<{frame:Uint8Array;selection:string;onSpawn?:(pid:number)=>void;onReceipt?:(pid:number,line:string)=>void}>)=>Promise<void>;onSpawn?:(pid:number)=>void;onReceipt?:(pid:number,line:string)=>void}>;
/** 🔐️ Verifies the Native principal and lends one zeroed fd3 frame to the retained presenter. */
export async function launchSignedNativeAuthorV1(selection:NativeSelection,ports:NativePorts):Promise<void>{
 const envelope=await ports.issue();let frame:Buffer|undefined;try{
  if(envelope.clientClass!=="native"||!isLocalSessionTokenV1(envelope.capability)||!/^http:\/\/127\.0\.0\.1:\d+$/u.test(selection.origin))throw Error("Exact Native credential required");
  const response=await ports.readSession(envelope.capability);if(response.status!==200)throw Error("Native session refused");const authority=parseDirectorySessionAuthorityJsonV1(response.body);
  if(authority.sessionKind!=="development-local"||authority.userId!==selection.userId||authority.authorizationGeneration!==envelope.authorizationGeneration||authority.expiresAt<=Date.now()||envelope.expiresAt<=Date.now())throw Error("Exact verified Native principal required");
  const payload=Buffer.from(JSON.stringify({schema:"semio.local.consumer-credential/v1",clientClass:"native",hubOrigin:selection.origin,sessionId:envelope.sessionId,authorizationGeneration:envelope.authorizationGeneration,expiresAtMs:envelope.expiresAt,capability:envelope.capability}),"utf8");try{if(payload.length===0||payload.length>16384)throw Error("Bounded Native credential required");frame=Buffer.alloc(payload.length+4);frame.writeUInt32BE(payload.length);payload.copy(frame,4);}finally{payload.fill(0);}
  const request=JSON.stringify({version:1,origin:selection.origin,userId:authority.userId,sessionBindingSha256:authority.sessionBindingSha256,spaceId:selection.spaceId,documentId:selection.documentId,pluginId:"layout",appId:selection.appId});
  await ports.launch({frame,selection:request,...ports.onSpawn?{onSpawn:ports.onSpawn}:{},...ports.onReceipt?{onReceipt:ports.onReceipt}:{}});
 }finally{if(frame)frame.fill(0);envelope.capability="";}
}

/** 🪢️ Keeps issued Native work in its Hub scope and refuses overlapping or escaped launches. */
export async function withSignedNativeLaunchesV1(run:(onSpawn?:(pid:number)=>void,onReceipt?:(pid:number,line:string)=>void)=>Promise<void>,body:(launch:(onSpawn?:(pid:number)=>void,onReceipt?:(pid:number,line:string)=>void)=>Promise<void>)=>Promise<void>):Promise<void>{let live=true,active:Promise<void>|undefined;const launch=async(onSpawn?:(pid:number)=>void,onReceipt?:(pid:number,line:string)=>void)=>{if(!live||active)throw Error("Sequential live Native issuance required");const task=Promise.resolve().then(()=>run(onSpawn,onReceipt));active=task;try{await task;}finally{if(active===task)active=undefined;}};try{await body(launch);}finally{live=false;if(active)await active;}}

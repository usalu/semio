import {randomBytes} from "node:crypto";
import {parseDirectorySessionAuthorityJsonV1} from "@semio-tech/framework/directory/io/text/session-authority-v1";
import {parseDocumentOpenPlanV1} from "@semio-tech/framework-os/modules/directory/schema/document-open";
import {withDelegatedMcpCredentialV1,withMcpDelegationCleanupV1} from "@semio-tech/framework-os-mcp/stdio/session/published";
import {withLocalHubRunTaskV1,type LocalHubRun} from "../🏃️execution/🟦️.ts";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";

type Selection=Readonly<{origin:string;userId:string;spaceId:string;documentId:string;pluginId:string;appId:string}>;
type Session=ReturnType<typeof parseDirectorySessionAuthorityJsonV1>;
type Plan=ReturnType<typeof parseDocumentOpenPlanV1>;
/** 🛂️ Admits only the exact selected subject, document and writable mounted app. */
export function requireSuiteEditPlanV1(session:Session,plan:Plan,selection:Selection,surfaceId:string,now:number):void{
 if(session.sessionKind!=="development-local"||session.expiresAt<=now||plan.expiresAtUnixMs<=now||session.userId!==selection.userId||plan.scope.spaceId!==selection.spaceId||plan.scope.documentId!==selection.documentId||plan.package.pluginId!==selection.pluginId||plan.surface.appId!==selection.appId||plan.surface.surfaceId!==surfaceId||plan.surface.rendererTarget!=="wgpu"||plan.grant.read!==true||plan.grant.write!==true)throw Error("Exact writable selected document and human subject required");
}
async function bounded(response:Response,expected:number,limit:number):Promise<string>{if(response.status!==expected||!response.body)throw Error(`Hub delegated owner refused status ${response.status}`);const reader=response.body.getReader(),parts:Uint8Array[]=[];let size=0;try{for(;;){const part=await reader.read();if(part.done)break;size+=part.value.byteLength;if(size>limit||parts.length>=256)throw Error("Hub delegated response exceeded bound");parts.push(part.value)}return new TextDecoder("utf-8",{fatal:true}).decode(Buffer.concat(parts))}finally{await reader.cancel().catch(()=>{});reader.releaseLock()}}
/** 🔐️ Holds one genuine Hub delegation through the exact child callback and revokes before returning. */
export function withSuiteDelegatedCredentialV1<T>(run:LocalHubRun,envelope:Record<string,unknown>,selection:Selection,surfaceId:string,invocation:ScriptInvocation,phase:ResourceLeaseControl,body:(path:string,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 return withLocalHubRunTaskV1(run,async()=>{
  const origin=`http://127.0.0.1:${run.port}`;if(origin!==selection.origin||envelope.clientClass!=="mcp"||envelope.sessionKind!=="development-local"||typeof envelope.capability!=="string"||!envelope.capability)throw Error("Exact local MCP human credential required");
  const headers={authorization:`Bearer ${envelope.capability}`},request=(path:string,init:RequestInit={})=>fetch(origin+path,{...init,headers:{...headers,...init.headers},signal:AbortSignal.timeout(10000)});
  const session=()=>request("/auth/sessions/me").then(r=>bounded(r,200,4096)).then(parseDirectorySessionAuthorityJsonV1);
  const before=await session();if(before.authorizationGeneration!==envelope.authorizationGeneration||before.expiresAt!==envelope.expiresAt)throw Error("Exact MCP human session required");const route=`/spaces/${encodeURIComponent(selection.spaceId)}/documents/${encodeURIComponent(selection.documentId)}/open-plan`;
  const plan=parseDocumentOpenPlanV1(JSON.parse(await bounded(await request(route,{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({schema:"semio.hub.document-open-intent/v1",version:1,scope:{spaceId:selection.spaceId,documentId:selection.documentId},requestedSurfaceId:surfaceId,clientInstanceId:`suite-agent-${randomBytes(8).toString("hex")}`})}),200,65536)),Date.now());
  const after=await session();if(before.userId!==after.userId||before.sessionBindingSha256!==after.sessionBindingSha256||before.authorizationGeneration!==after.authorizationGeneration||before.expiresAt!==after.expiresAt)throw Error("MCP human session changed");requireSuiteEditPlanV1(after,plan,selection,surfaceId,Date.now());
  const response=await request("/auth/agent-delegations",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({schema:"semio.hub.auth.agent-delegation-create/v1",spaceId:selection.spaceId,agentLabel:"Secure suite workspace agent",audience:"edit",ttlSecs:1800})});
  const receipt=JSON.parse(await bounded(response,201,8192)) as Record<string,unknown>;const id=receipt.delegationId;
  if(typeof id!=="string"||!id||id.length>256)throw Error("Bounded delegation receipt required");
  return withMcpDelegationCleanupV1(async()=>{if(receipt.schema!=="semio.hub.auth.agent-delegation-receipt/v1"||receipt.spaceId!==selection.spaceId||receipt.audience!=="edit"||receipt.agentLabel!=="Secure suite workspace agent"||!Number.isSafeInteger(receipt.expiresAtMs)||Number(receipt.expiresAtMs)<=Date.now()||Number(receipt.expiresAtMs)>Date.now()+1810000||receipt.agentPrincipalId!==`agent:${id}`||typeof receipt.token!=="string"||!receipt.token||receipt.token.length>4096)throw Error("Exact Hub edit delegation receipt required");return withDelegatedMcpCredentialV1(invocation,phase,{hubOrigin:origin,spaceId:selection.spaceId,token:receipt.token,scopes:"workspace.read,artifact.write"},(path,_request,control)=>body(path,control));},async()=>{const revoked=await request(`/auth/agent-delegations/${encodeURIComponent(id)}/revoke`,{method:"POST"});if(revoked.status!==204)throw Error(`Hub delegation revoke refused status ${revoked.status}`)});
 });
}

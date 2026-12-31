import {validateJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import {versionSatisfies} from "@semio-tech/framework-kernel/plugin-graph";
import {requiredDependencies} from "@semio-tech/framework";
import type {HubPluginSourceV1} from "@semio-tech/framework/plugin-module/hub-source/port";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type WgpuHubDiscoveryScopeV1=Readonly<{pluginIds:readonly string[]}>;
export type WgpuHubIssuedScopeV1 = WgpuHubDiscoveryScopeV1 & Readonly<{revision: string}>;
export type WgpuHubDiscoveryV1=Readonly<{generationId:string;admissionId:string;plugins:readonly Readonly<{pluginId:string;packageId:string;version:string;bundleSha256:string;componentSha256:string;descriptorByteSha256:string;receiptSha256:string;bundleByteLength:number;entry:string;extendsPluginId:string|null;dialectArtifactKinds:readonly string[];tags:readonly string[];dependencies:readonly Readonly<{pluginId:string;version:string}>[]}>[]}>;

/** 🛂️ Retains only an explicit bounded host-issued set of Hub plugin IDs. */
export function admitWgpuHubDiscoveryScopeV1(value:unknown):WgpuHubDiscoveryScopeV1{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Invalid WGPU Hub discovery scope");
 return Object.freeze({pluginIds:Object.freeze([...(value as WgpuHubDiscoveryScopeV1).pluginIds])});
}

/** 📇️ Reads only the explicit scope from a verified same-origin Hub index. */
export function createWgpuHubDiscoveryV1(scope:WgpuHubDiscoveryScopeV1|undefined,source:Pick<HubPluginSourceV1,"catalog"> & Partial<Pick<HubPluginSourceV1,"installProgram">>,readIssuedScope?:(signal:AbortSignal)=>Promise<WgpuHubIssuedScopeV1>){
 if (!scope && !readIssuedScope) throw Error("WGPU Hub discovery authority required");
 let allowed:Set<string>|undefined=scope ? new Set(admitWgpuHubDiscoveryScopeV1(scope).pluginIds) : undefined,active:AbortController|undefined,closed=false,current:WgpuHubDiscoveryV1|undefined,replacing=false,wake:(()=>void)|undefined;
 let readScope=readIssuedScope, currentRevision:string|undefined, currentIdentity:string|undefined;
 const authorityId = crypto.randomUUID().replaceAll("-", "");
 const sameIssuedScope = (scope: WgpuHubIssuedScopeV1, revision: string | undefined, expected: ReadonlySet<string>) => {
  const ids = admitWgpuHubDiscoveryScopeV1({pluginIds: scope.pluginIds}).pluginIds;
  return scope.revision === revision && ids.length === expected.size && ids.every(id => expected.has(id));
 };
 let publication:{token:string;signal:AbortSignal;cancel:()=>void}|undefined;
 const release=(token:string)=>{if(publication?.token!==token)return false;publication.signal.removeEventListener("abort",publication.cancel);publication=undefined;wake?.();return true;};
 const project=(row:NonNullable<Awaited<ReturnType<HubPluginSourceV1["catalog"]>>>["modules"][number])=>Object.freeze({pluginId:row.pluginId,packageId:row.packageId,version:row.version,bundleSha256:row.bundleSha256,componentSha256:row.componentSha256,descriptorByteSha256:row.descriptorByteSha256,receiptSha256:row.receiptSha256,bundleByteLength:row.bundleByteLength,entry:row.entry,extendsPluginId:row.extendsPluginId,dialectArtifactKinds:Object.freeze([...row.dialectArtifactKinds]),tags:Object.freeze([...(row.tags??[])]),dependencies:Object.freeze(requiredDependencies(row).map(edge=>Object.freeze({pluginId:edge.pluginId,version:edge.version ?? "*"})))});
 const check = async (pluginId: string, admissionId: string, signal: AbortSignal) => {
  const issued = current;
  const issuer = readScope;
  const revision = currentRevision;
  const identity = currentIdentity;
  const selected = allowed;
  if (closed || replacing || !issued || !selected || issued.admissionId !== admissionId || !issued.plugins.some(row => row.pluginId === pluginId)) {
   throw Error("WGPU Hub discovery scope withdrawn");
  }
  signal.throwIfAborted();
  const catalog = await source.catalog(signal);
  const scope = issuer ? await issuer(signal) : undefined;
  signal.throwIfAborted();
  if (closed || replacing || current !== issued || !catalog || catalog.generationId !== issued.generationId) throw Error("WGPU Hub discovery generation superseded");
  if (scope && !sameIssuedScope(scope, revision, selected)) throw Error("WGPU Hub discovery scope superseded");
  if (JSON.stringify(catalog.modules.filter(row => selected.has(row.pluginId))) !== identity) throw Error("WGPU Hub discovery identity changed");
  for (const expected of issued.plugins) {
   const found = catalog.modules.find(row => row.pluginId === expected.pluginId);
   if (!found || JSON.stringify(project(found)) !== JSON.stringify(expected)) throw Error("WGPU Hub discovery identity changed");
  }
  const entry = catalog.modules.find(row => row.pluginId === pluginId);
  if (!entry) throw Error("WGPU Hub discovery member missing");
  return {issued, entry};
 };
 return {async read(signal:AbortSignal):Promise<WgpuHubDiscoveryV1>{
  if (closed) throw Error("WGPU Hub discovery closed");
  if (publication || replacing) throw Error("WGPU Hub publication in progress");
  if (!allowed && !readScope) throw Error("WGPU Hub discovery scope withdrawn");
  signal.throwIfAborted();
  const previous = current;
  const previousIds = allowed;
  const previousRevision = currentRevision;
  const previousIdentity = currentIdentity;
  active?.abort();
  current = undefined;
  const owner = new AbortController();
  active = owner;
  const combined = AbortSignal.any([signal, owner.signal]);
  try {
   const issuer = readScope;
   const reissued = issuer ? await issuer(combined) : undefined;
   combined.throwIfAborted();
   const selected = reissued ? new Set(admitWgpuHubDiscoveryScopeV1({pluginIds: reissued.pluginIds}).pluginIds) : allowed;
   if (!selected) throw Error("WGPU Hub discovery scope withdrawn");
   const catalog = await source.catalog(combined);
   combined.throwIfAborted();
   if (!catalog) throw Error("WGPU Hub catalogue unavailable");
   if (issuer && reissued) {
    const currentScope = await issuer(combined);
    combined.throwIfAborted();
    if (!sameIssuedScope(currentScope, reissued.revision, selected)) throw Error("WGPU Hub discovery scope superseded");
   }
   const byId=new Map(catalog.modules.filter(row=>selected.has(row.pluginId)).map(row=>[row.pluginId,row] as const));
   const states=new Map<string,boolean|"visiting">();
   const eligible=(id:string):boolean=>{const prior=states.get(id);if(prior!==undefined)return prior===true;const row=byId.get(id);if(!row||(row.extendsPluginId!==null&&!selected.has(row.extendsPluginId)))return false;states.set(id,"visiting");const ok=requiredDependencies(row).every(edge=>{const target=byId.get(edge.pluginId);return !!target&&versionSatisfies(target.version,edge.version ?? "*")&&eligible(edge.pluginId);});states.set(id,ok);return ok;};
   const plugins=catalog.modules.filter(row=>selected.has(row.pluginId)&&eligible(row.pluginId)).map(project);
   const identity = JSON.stringify(catalog.modules.filter(row => selected.has(row.pluginId)));
   combined.throwIfAborted();
   const sameIds = previousIds !== undefined && previousIds.size === selected.size && [...selected].every(id => previousIds.has(id));
   if (previous && sameIds && previous.generationId === catalog.generationId && previousRevision === reissued?.revision && previousIdentity === identity && JSON.stringify(previous.plugins) === JSON.stringify(plugins)) {
    current = previous;
    return previous;
   }
   const result = Object.freeze({generationId: catalog.generationId, admissionId: crypto.randomUUID().replaceAll("-", ""), plugins: Object.freeze(plugins)});
   if (validateJsonSchemaSubset({$ref:"#/$defs/Snapshot"}, result, schema).length || new TextEncoder().encode(JSON.stringify(result)).byteLength > schema.$defs.Policy.const.maximumSnapshotBytes) throw Error("Invalid WGPU Hub discovery snapshot");
   allowed = selected;
   currentRevision = reissued?.revision;
   currentIdentity = identity;
   current = result;
   return result;
  }finally{if(active===owner)active=undefined;}
 },async check(pluginId:string,admissionId:string,signal:AbortSignal):Promise<void>{await check(pluginId,admissionId,signal);},
 async acquire(pluginId:string,admissionId:string,signal:AbortSignal){const owner=await check(pluginId,admissionId,signal);if(!source.installProgram)throw Error("WGPU Hub install unavailable");const program=await source.installProgram(owner.issued.generationId,owner.entry,null,{signal});signal.throwIfAborted();if(current!==owner.issued||program.pluginId!==pluginId||program.generationId!==owner.issued.generationId||program.bundleSha256!==owner.entry.bundleSha256)throw Error("WGPU Hub discovery acquisition superseded");await check(pluginId,admissionId,signal);return {...program,authorityId};},
 async grant(pluginIds:readonly string[],admissionId:string,signal:AbortSignal){const ids=admitWgpuHubDiscoveryScopeV1({pluginIds}).pluginIds;if(publication||replacing)throw Error("WGPU Hub publication in progress");const owner=await check(ids[0]!,admissionId,signal);signal.throwIfAborted();if(publication||replacing||closed||current!==owner.issued||ids.some(id=>!owner.issued.plugins.some(row=>row.pluginId===id)))throw Error("WGPU Hub discovery generation superseded");const token=crypto.randomUUID().replaceAll("-","");const cancel=()=>{release(token);};publication={token,signal,cancel};signal.addEventListener("abort",cancel,{once:true});return {token,expiresAt:Date.now()+schema.$defs.Policy.const.grantMilliseconds,authorityId,graph:owner.issued.plugins.map(row=>({pluginId:row.pluginId,dependencies:row.dependencies.map(edge=>edge.pluginId)}))};},
 async replaceScope(value:WgpuHubDiscoveryScopeV1|null,signal:AbortSignal){
  if(validateJsonSchemaSubset({$ref:"#/$defs/ScopeReplacement"},value,schema).length)throw Error("Invalid WGPU Hub discovery scope replacement");
  const next=value===null?undefined:new Set(admitWgpuHubDiscoveryScopeV1(value).pluginIds);
  signal.throwIfAborted();if(closed||replacing)throw Error("WGPU Hub discovery scope unavailable");replacing=true;active?.abort();
  try{if(publication)await new Promise<void>((resolve,reject)=>{const done=()=>{wake=undefined;signal.removeEventListener("abort",cancel);resolve();};const cancel=()=>{wake=undefined;signal.removeEventListener("abort",cancel);reject(signal.reason);};wake=done;signal.addEventListener("abort",cancel,{once:true});if(signal.aborted)cancel();});signal.throwIfAborted();if(closed)throw Error("WGPU Hub discovery closed");allowed=next;readScope=undefined;current=undefined;currentIdentity=undefined;}
  finally{replacing=false;}
 },
 release(token:string){return release(token);},
 close(){closed=true;current=undefined;active?.abort();active=undefined;wake?.();},
 retired(){if(publication)release(publication.token);}};
}

/** 🚪️ Routes only scoped discovery and acquisition requests through the owning mount. */
export async function routeWgpuHubDiscoveryV1(request:Readonly<{op?:string;pluginId?:string;pluginIds?:readonly string[];admissionId?:string;token?:string}>,discovery:ReturnType<typeof createWgpuHubDiscoveryV1>|undefined,signal:AbortSignal):Promise<string|null>{
 if(request.op!=="plugin-generation-scoped-discover"&&request.op!=="plugin-generation-scoped-check"&&request.op!=="plugin-generation-scoped-acquire"&&request.op!=="plugin-generation-scoped-grant"&&request.op!=="plugin-generation-scoped-release")return null;
 if(!discovery)throw Error("plugin-generation.scope-unavailable");
 if(validateJsonSchemaSubset({$ref:"#/$defs/ScopedRequest"},request,schema).length)throw Error("plugin-generation.invalid-scope");
 if(request.op==="plugin-generation-scoped-discover")return JSON.stringify(await discovery.read(signal));
 if(request.op==="plugin-generation-scoped-release")return JSON.stringify({released:discovery.release(request.token!)});
 if(typeof request.admissionId!=="string"||!/^[a-f0-9]{32}$/u.test(request.admissionId))throw Error("plugin-generation.invalid-scope");
 if(request.op==="plugin-generation-scoped-grant")return JSON.stringify(await discovery.grant(request.pluginIds!,request.admissionId,signal));
 if(typeof request.pluginId!=="string")throw Error("plugin-generation.invalid-scope");
 if(request.op==="plugin-generation-scoped-check"){await discovery.check(request.pluginId,request.admissionId,signal);return JSON.stringify({available:true});}
 const acquired = {available:true,...await discovery.acquire(request.pluginId,request.admissionId,signal),admissionId:request.admissionId};
 if(validateJsonSchemaSubset({$ref:"#/$defs/ScopedAcquisition"},acquired,schema).length)throw Error("plugin-generation.invalid-acquisition");
 return JSON.stringify(acquired);
}

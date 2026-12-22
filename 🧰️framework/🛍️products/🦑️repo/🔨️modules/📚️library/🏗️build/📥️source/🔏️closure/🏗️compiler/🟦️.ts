import{checkResourceLeaseControl,type ResourceLeaseControl}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{resolve,join}from"node:path";
import{captureNxAuthorizerSourcesV1,type NxAuthorizerCatalogueCollectorV1,membershipChangeV1,nxAuthorizerCapturedByteLengthV1,nxAuthorizerCapturedBytesV1,nxAuthorizerCapturedImportsV1}from"../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import{concurrentEditV1,retryOnConcurrentEditV1}from"../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import{attachBuildSourceClosureContentsV1,buildSourceClosureTextV1,type BuildSourceClosureV1}from"../🟦️.ts";
import{requireIssuedScriptInvocationV1,requireIssuedResourceControlInvocationV1,advanceScriptInvocation,type ScriptInvocation}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import{profileMarkV1,profilePhaseV1,profileProgressV1}from"../../../⏱️profile/🟨️.mjs";
export type{NxAuthorizerCatalogueCollectorV1};
/** 🗂️ A closure without the bytes of its files: what the native materializer receives and answers with a manifest. */
export type SourceInventoryV1 = Omit<BuildSourceClosureV1,"files"> & Readonly<{files: readonly Omit<BuildSourceClosureV1["files"][number],"size">[]}>;

type SourceCaptureV1 = Readonly<{inventory: SourceInventoryV1;captured:Awaited<ReturnType<typeof captureNxAuthorizerSourcesV1>>}>;

async function capture(workspace:string,entry:string,original:ScriptInvocation,control:ResourceLeaseControl,environment?:Readonly<Record<string,string|undefined>>,catalogueData:false|NxAuthorizerCatalogueCollectorV1=false):Promise<SourceCaptureV1>{
 requireIssuedScriptInvocationV1(original);
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 await advanceScriptInvocation(original,"build:source-admission","running");
 const root=resolve(workspace),memoModule=environment===undefined?undefined:await import("../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧊️memo/🟦️.ts");
 const memo=memoModule?.readNxAuthorizerMemoSwitchV1(environment)?{file:memoModule.nxAuthorizerMemoFileV1(memoModule.nxAuthorizerMemoBaseV1(environment),root,entry,true,catalogueData!==false),served:(served:"memo"|"capture")=>profileMarkV1("source.served",served)}:undefined;
 requireIssuedResourceControlInvocationV1(control,original);
 const captured=await profilePhaseV1("source.capture",()=>retryOnConcurrentEditV1("build",async()=>{
  try { return await captureNxAuthorizerSourcesV1(root,entry,control.signal,{installed:true,catalogueData,report:profileProgressV1,...(memo?{memo}:{})}); }
  catch(error){control.signal.throwIfAborted();if(!membershipChangeV1(error))throw error;throw concurrentEditV1("vanished",(error as {path?:string}).path??entry,String((error as Error)?.message??error));}
 },{signal:control.signal,...(environment?{environment}:{})}));
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 const imports=profilePhaseV1("source.inventory.imports",()=>nxAuthorizerCapturedImportsV1(root,captured));
 const policy=schema.definitions.Policy.const,files:SourceInventoryV1["files"][number][]=[];
 let total=0;
 for(const row of captured.manifest.sources){
  requireIssuedScriptInvocationV1(original);requireIssuedResourceControlInvocationV1(control,original);checkResourceLeaseControl(control);
  const length=nxAuthorizerCapturedByteLengthV1(captured,row.path);
  if(length===undefined||join(root,row.path).length>256||length>policy.maximumFileBytes)throw Error("Bounded admitted compiler image required");
  total+=length;
  if(total>policy.maximumSourceBytes||files.length>=policy.maximumFiles)throw Error("Bounded admitted compiler closure required");
  files.push(Object.freeze({...row,imports:Object.freeze({...imports.get(row.path)!})}));
  if(files.length%policy.progressFiles===0)await advanceScriptInvocation(original,"build:source-admission","running");
 }
 return {inventory:Object.freeze({version:1,root,entry,files:Object.freeze(files)}),captured};
}

/** 🗂️ Retains the exact admitted inventory and import facts without attaching encoded source bodies. */
export async function captureCompilerBuildSourceInventoryV1(workspace:string,entry:string,original:ScriptInvocation,control:ResourceLeaseControl,environment?:Readonly<Record<string,string|undefined>>,catalogueData:false|NxAuthorizerCatalogueCollectorV1=false):Promise<SourceInventoryV1>{
 return (await capture(workspace,entry,original,control,environment,catalogueData)).inventory;
}

/** 🏗️ Admits actual compiler imports and schema-owned resources without interpreting dormant command DATA as code. */
export async function captureCompilerBuildSourceClosureV1(workspace:string,entry:string,original:ScriptInvocation,control:ResourceLeaseControl,environment?:Readonly<Record<string,string|undefined>>,catalogueData:false|NxAuthorizerCatalogueCollectorV1=false):Promise<BuildSourceClosureV1>{
 const {inventory,captured}=await capture(workspace,entry,original,control,environment,catalogueData),bytes=nxAuthorizerCapturedBytesV1(captured),contents=new Map<string,Uint8Array>();
 const files=inventory.files.map(({path,sha256,imports})=>{
  requireIssuedResourceControlInvocationV1(control,original);
  checkResourceLeaseControl(control);
  const value=bytes.get(path)!;contents.set(sha256,value);
  return Object.freeze({path,sha256,size:value.byteLength,imports});
 });
 const snapshot=attachBuildSourceClosureContentsV1(Object.freeze({...inventory,files:Object.freeze(files)}),contents);
 if(Buffer.byteLength(buildSourceClosureTextV1(snapshot).text)>schema.definitions.Policy.const.maximumSnapshotBytes)throw Error("Bounded admitted compiler snapshot required");
 requireIssuedScriptInvocationV1(original);requireIssuedResourceControlInvocationV1(control,original);checkResourceLeaseControl(control);
 return snapshot;
}

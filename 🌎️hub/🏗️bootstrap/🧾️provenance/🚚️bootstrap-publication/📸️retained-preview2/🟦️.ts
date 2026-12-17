import {decodeBoundedArchiveV1} from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🗃️archive/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";
import {createHash} from "node:crypto";
import {lstatSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";
import {withLocalHubHostTaskV1,withRetainedLocalHubSourceV1,type LocalHubHostV1} from "../../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import {readCheckoutSnapshotRowsV1} from "../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {runtimeParseJsoncV1} from "../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {TranspilerV1} from "../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🔬️source/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {sourceCutProductsRootV1} from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import {fleetFetchContextV1,pinnedFetchV1,pinFromIntegrityV1} from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {withRepositoryCacheStoreV1} from "@semio-tech/repo-lib/storage";
import {readNativeCallerAuthorityV1,withArtifactScratchV1,withArtifactDestinationTaskV1,withRepositoryArtifactDestinationV1,stageRepositoryArtifacts,withRepositoryArtifactV1,withRepositoryArtifactTaskV1} from "@semio-tech/repo-lib/artifacts";
import {scriptInvocationEnvironment} from "@semio-tech/process/routing";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=JSON.parse(JSON.stringify(schema.definitions.Policy.const)) as typeof schema.definitions.Policy.const,receiptSchema=JSON.parse(JSON.stringify(schema.definitions.Receipt)) as typeof schema.definitions.Receipt;
type Locked=Readonly<{version:string;integrity:string}>;
function lockedPreview2V1(lock:unknown,manifest:unknown):Locked{
 const image=lock as {workspaces?:Record<string,{devDependencies?:Record<string,unknown>}>;packages?:Record<string,unknown>},authored=manifest as {devDependencies?:Record<string,unknown>},row=image?.packages?.[policy.package];
 if(authored?.devDependencies?.[policy.package]!==policy.packageVersion||image?.workspaces?.[""]?.devDependencies?.[policy.package]!==policy.packageVersion||!Array.isArray(row)||row.length!==4||row[0]!==policy.package+"@"+policy.packageVersion||row[1]!==""||JSON.stringify(row[2])!==JSON.stringify({dependencies:policy.dependencies})||typeof row[3]!=="string"||!/^sha512-[A-Za-z0-9+/]{86}==$/u.test(row[3]))throw Error("Exact locked Preview2 package required");
 return Object.freeze({version:policy.packageVersion,integrity:row[3]});
}
/** 📦️ Admits only the cut-locked archive and its exact finite browser payload. */
export async function decodeRetainedPreview2ArchiveV1(lock:unknown,manifest:unknown,bytes:Uint8Array,control:ResourceLeaseControl):Promise<Readonly<{integrity:string;files:readonly Readonly<{name:string;bytes:Uint8Array}>[]}>>{
 checkResourceLeaseControl(control);const locked=lockedPreview2V1(lock,manifest),archive=await decodeBoundedArchiveV1(bytes,{version:1,format:"tar.gz",prefix:"package",policy:policy.archive},control);if(archive.integrity!==locked.integrity)throw Error("Locked Preview2 archive integrity differs");
 const packageEntry=archive.entries.find(row=>row.kind==="file"&&row.path==="package.json");if(!packageEntry||packageEntry.bytes.byteLength>policy.maximumSourceBytes)throw Error("Finite Preview2 package manifest required");const document=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(packageEntry.bytes)) as {name?:unknown;version?:unknown};if(document.name!==policy.package||document.version!==locked.version)throw Error("Exact Preview2 archive package identity required");
 const prefix=policy.sourceDirectory+"/",files=archive.entries.filter(row=>row.kind==="file"&&row.path.startsWith(prefix)&&!row.path.slice(prefix.length).includes("/")&&row.path.endsWith(".js")).map(row=>Object.freeze({name:row.path.slice(prefix.length),bytes:row.bytes})).sort((a,b)=>a.name<b.name?-1:a.name>b.name?1:0);
 if(JSON.stringify(files.map(row=>row.name))!==JSON.stringify(policy.files)||files.some(row=>!row.bytes.byteLength))throw Error("Exact Preview2 browser payload required");return Object.freeze({integrity:archive.integrity,files:Object.freeze(files)});
}

const sha256=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
type Sources=Readonly<Record<keyof typeof policy.sourceFiles,Readonly<{bytes:Uint8Array;sha256:string}>>>;
async function retainedPreview2SourcesV1(root:string,control:ResourceLeaseControl):Promise<Sources>{
 checkResourceLeaseControl(control);const rows=await readCheckoutSnapshotRowsV1(root),selected={} as Record<keyof typeof policy.sourceFiles,Readonly<{bytes:Uint8Array;sha256:string}>>;checkResourceLeaseControl(control);
 for(const [name,path] of Object.entries(policy.sourceFiles) as [keyof typeof policy.sourceFiles,string][]){checkResourceLeaseControl(control);const file=join(root,path),facts=lstatSync(file);if(!facts.isFile()||facts.isSymbolicLink()||facts.nlink!==1||facts.size<1||facts.size>policy.maximumSourceBytes)throw Error("Finite retained Preview2 source required");const bytes=readFileSync(file),digest=sha256(bytes);if(rows.get(path)!==digest)throw Error("Retained Preview2 source differs from snapshot receipt");selected[name]=Object.freeze({bytes,sha256:digest});}
 const utf8=new TextDecoder("utf-8",{fatal:true});assertRetainedPreview2DependenciesV1(utf8.decode(selected.patch.bytes),utf8.decode(selected.wasi.bytes),utf8.decode(selected.formats.bytes));return Object.freeze(selected);
}
/** 🔒️ Admits exactly the captured patch's finite static dependency closure. */
export function assertRetainedPreview2DependenciesV1(patchText:string,wasiText:string,formatsText:string):void{
 const scan=new TranspilerV1({loader:"ts"}),patch=scan.scanImports(patchText).map(row=>[row.kind,row.path]);
 const expected=[["import-statement","node:fs"],["import-statement","node:path"],["import-statement","../../🌐️wasi/🟦️.ts"],["import-statement","node:util"],["import-statement","../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/📖️formats/🟦️.ts"]];
 if(JSON.stringify(patch)!==JSON.stringify(expected)||/\b(?:import|require)\s*\(/u.test(patchText))throw Error("Closed retained Preview2 patch module dependencies required: patch");
 for(const [name,text] of [["wasi",wasiText],["formats",formatsText]] as const)if(scan.scanImports(text).length||/\b(?:import|require)\s*\(/u.test(text))throw Error("Closed retained Preview2 patch module dependencies required: "+name);
}
function parseRetainedPreview2SourcesV1(sources:Sources){
 const utf8=new TextDecoder("utf-8",{fatal:true}),lock=runtimeParseJsoncV1(utf8.decode(sources.lock.bytes)),manifest=JSON.parse(utf8.decode(sources.manifest.bytes));
 return {lock,manifest,locked:lockedPreview2V1(lock,manifest)};
}

/** 🔑️ Validates locked Preview2 source prerequisites before compiling a retained Hub. */
export async function assertRetainedHubPreview2SourceV1(root:string,control:ResourceLeaseControl):Promise<void>{
 parseRetainedPreview2SourcesV1(await retainedPreview2SourcesV1(root,control));
}

async function fetchLockedPreview2V1(workspace:string,environment:Readonly<Record<string,string|undefined>>,integrity:string,control:ResourceLeaseControl):Promise<Uint8Array>{
 const url="https://registry.npmjs.org/@bytecodealliance/preview2-shim/-/preview2-shim-"+policy.packageVersion+".tgz",pin=pinFromIntegrityV1(url,integrity);if(!pin)throw Error("Pinned Preview2 package integrity required");checkResourceLeaseControl(control);
 const remaining=control.remainingMilliseconds(),signal=remaining===null?control.signal:AbortSignal.any([control.signal,AbortSignal.timeout(Math.max(1,Math.floor(remaining)))]),response=await pinnedFetchV1(fleetFetchContextV1(environment,workspace),pin,{signal,redirect:"error"});checkResourceLeaseControl(control);if(!response.ok||!response.body){await response.body?.cancel().catch(()=>{});throw Error("Pinned Preview2 package download refused");}
 const advertised=response.headers.get("content-length");if(advertised!==null&&(!/^\d+$/u.test(advertised)||BigInt(advertised)>BigInt(policy.archive.maximumCompressedBytes))){await response.body.cancel().catch(()=>{});throw Error("Preview2 archive exceeds compressed limit");}
 const reader=response.body.getReader(),chunks:Uint8Array[]=[];let total=0;try{for(;;){checkResourceLeaseControl(control);const next=await reader.read();checkResourceLeaseControl(control);if(next.done)break;total+=next.value.byteLength;if(total>policy.archive.maximumCompressedBytes)throw Error("Preview2 archive exceeds compressed limit");chunks.push(next.value);await control.publish({resource:"preview2:archive:"+total,mode:"shared",elapsedMs:0});await control.yieldContinuation();}if(advertised!==null&&total!==Number(advertised))throw Error("Preview2 archive length changed");}finally{await reader.cancel().catch(()=>{});reader.releaseLock();}return Buffer.concat(chunks,total);
}

export type RetainedPreview2ShimV1=Readonly<{root:string;files:readonly string[];receipt:Readonly<{version:1;sourceDigest:string;lockSha256:string;manifestSha256:string;archiveIntegrity:string;patchSha256:string;wasiSha256:string;formatsSha256:string;outputs:readonly Readonly<{name:string;sha256:string;bytes:number}>[]}>;control:ResourceLeaseControl;recheck():Promise<void>}>;
/** 🧩️ Publishes and borrows only archive-authenticated Preview2 bytes under the retained Hub source. */
export function withRetainedHubPreview2ShimV1<T>(host:LocalHubHostV1,control:ResourceLeaseControl,body:(shim:RetainedPreview2ShimV1)=>Promise<T>):Promise<T>{
 if(typeof body!=="function")throw Error("Actual retained Preview2 consumer required");
 return withRetainedLocalHubSourceV1(host,control,source=>withLocalHubHostTaskV1(host,control,async context=>{
  const {workspace,invocation}=context,authority=readNativeCallerAuthorityV1(invocation.capabilities);if(authority.original.buildMode!=="release"||authority.network.offline)throw Error("Original online release Preview2 caller required");
  const initial=await retainedPreview2SourcesV1(source.root,context.control),{lock,manifest,locked}=parseRetainedPreview2SourcesV1(initial),environment=scriptInvocationEnvironment(invocation,process.env),bytes=await fetchLockedPreview2V1(workspace,environment,locked.integrity,context.control),archive=await decodeRetainedPreview2ArchiveV1(lock,manifest,bytes,context.control);
  const recheckSources=async(phase:ResourceLeaseControl)=>{const current=await retainedPreview2SourcesV1(source.root,phase);for(const name of Object.keys(policy.sourceFiles) as (keyof Sources)[])if(current[name].sha256!==initial[name].sha256)throw Error("Retained Preview2 recipe changed");};
  return withRepositoryCacheStoreV1(workspace,"products",invocation,context.control,(store,storePhase)=>withArtifactScratchV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:storePhase,request:{version:1,mode:"release",owner:"browser/support/preview2-retained"}},scratch=>withArtifactDestinationTaskV1(scratch,invocation,async sink=>{
   const input=join(sink.directory,"input"),browser=join(input,"node_modules","@bytecodealliance","preview2-shim","dist","browser"),recipe=join(sink.directory,"recipe"),patch=join(recipe,"a","b","c","d","e","f","🟦️.ts"),wasi=join(recipe,"a","b","c","d","🌐️wasi","🟦️.ts"),formats=join(recipe,"🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/📖️formats/🟦️.ts"),output=join(sink.directory,"output");mkdirSync(browser,{recursive:true});for(const path of [patch,wasi,formats])mkdirSync(dirname(path),{recursive:true});
   for(const file of archive.files){checkResourceLeaseControl(sink.control);writeFileSync(join(browser,file.name),file.bytes,{flag:"wx"});}for(const [path,bytes] of [[patch,initial.patch.bytes],[wasi,initial.wasi.bytes],[formats,initial.formats.bytes]] as const)writeFileSync(path,bytes,{flag:"wx"});
   const module=await import(pathToFileURL(patch).href);checkResourceLeaseControl(sink.control);if(typeof module.ensurePreview2ShimVendorAt!=="function")throw Error("Actual retained Preview2 patch producer required");module.ensurePreview2ShimVendorAt(output,input);checkResourceLeaseControl(sink.control);await recheckSources(sink.control);
   const outputs=policy.files.map(name=>{const path=join(output,name),facts=lstatSync(path);if(!facts.isFile()||facts.isSymbolicLink()||facts.nlink!==1||facts.size<1||facts.size>policy.archive.maximumFileBytes)throw Error("Finite Preview2 output required");const content=readFileSync(path);return Object.freeze({name,sha256:sha256(content),bytes:content.byteLength});});
   const receipt=Object.freeze({version:1 as const,sourceDigest:source.digest,lockSha256:initial.lock.sha256,manifestSha256:initial.manifest.sha256,archiveIntegrity:archive.integrity,patchSha256:initial.patch.sha256,wasiSha256:initial.wasi.sha256,formatsSha256:initial.formats.sha256,outputs:Object.freeze(outputs)});if(validateJsonSchemaSubset(receiptSchema,receipt).length)throw Error("Closed retained Preview2 receipt required");
   const receiptText=JSON.stringify(receipt)+"\n",receiptPath=join(sink.directory,"receipt.json"),archivePath=join(sink.directory,"archive.tgz");writeFileSync(receiptPath,receiptText,{flag:"wx"});writeFileSync(archivePath,bytes,{flag:"wx"});const files=new Map<string,string>([["receipt.json",receiptPath],["archive.tgz",archivePath],...outputs.map(row=>[row.name,join(output,row.name)] as const)]),root=join(sourceCutProductsRootV1(store.root,{version:1,sourceDigest:source.digest}),"p2",sha256(Buffer.from(receiptText))),request={version:1 as const,path:root,owner:policy.owner,maximumBytes:policy.archive.maximumInflatedBytes+policy.archive.maximumCompressedBytes,maximumFiles:outputs.length+3};
   await recheckSources(sink.control);await withRepositoryArtifactDestinationV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:sink.control,directory:root},destination=>stageRepositoryArtifacts(destination,policy.owner,files,{immutable:true}));
   return withRepositoryArtifactV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:sink.control,request},reader=>withRepositoryArtifactTaskV1(reader,invocation,async artifact=>{
    const recheck=async()=>{await artifact.recheck();await recheckSources(artifact.control);if(readFileSync(join(artifact.path,"receipt.json"),"utf8")!==receiptText)throw Error("Retained Preview2 receipt changed");const retainedArchive=readFileSync(join(artifact.path,"archive.tgz"));if(retainedArchive.byteLength>policy.archive.maximumCompressedBytes||"sha512-"+createHash("sha512").update(retainedArchive).digest("base64")!==receipt.archiveIntegrity)throw Error("Retained Preview2 archive differs from receipt");for(const row of receipt.outputs){const content=readFileSync(join(artifact.path,row.name));if(content.byteLength!==row.bytes||sha256(content)!==row.sha256)throw Error("Retained Preview2 output differs from receipt");}};
    if(JSON.stringify([...artifact.files].sort())!==JSON.stringify(["receipt.json","archive.tgz",...policy.files].sort()))throw Error("Exact retained Preview2 artifact roster required");await recheck();const result=await body(Object.freeze({root:artifact.path,files:Object.freeze([...policy.files]),receipt,control:artifact.control,recheck}));await recheck();return result;
   }));
  })));
 }));
}

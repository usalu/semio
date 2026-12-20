import {createHash} from "node:crypto";
import {lstat,opendir,realpath} from "node:fs/promises";
import {isAbsolute,join,relative,resolve,sep} from "node:path";
import {readNativeCatalogV1} from "../../../../🔌️plugin/📇️registry/📥️runtime/🟦️.ts";
import {parseDeployedRegistryEntryV1} from "../../../../🔌️plugin/📇️registry/🔎️discovery/🧬️schema/🟦️.ts";
import {TAXONOMY} from "../../../../🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import {catalogObservedReceiptCurrentV1} from "../../../../🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts";
import {parseCatalogPublicationV1,publicationIncludesPackageV1} from "../../../../🔌️plugin/📇️registry/📣️publication/🟦️.ts";
import {registryCatalogInputView} from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import {mcpComponentProjectV1} from "../🚀️child/🟦️.ts";
import {readPhysicalFileV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {withExistingCheckoutSnapshotV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {McpCatalogStaleV1} from "../⏳️catalog-stage/🟦️.ts";

type Missing=Readonly<{pluginId:string;cratePath:string}>;
type Snapshot=Readonly<{root:string;catalogRoot:string;digest:string}>;
export type ObservedMcpPublisherV1=Snapshot&Readonly<{pluginId:string;cratePath:string;packageName:string;packageId:string;role:"plugin"|"extension"}>;
const names=["📣️publication.json","🦀️catalog.json","🔌️plugins.json","🧾️receipt.json"] as const;
async function read(path:string,signal:AbortSignal):Promise<Uint8Array>{
 signal.throwIfAborted();const before=await lstat(path,{bigint:true});if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size>8388608n)throw Error("Bounded regular catalog publication file required");
 try{const {bytes}=await readPhysicalFileV1(path,{maxBytes:8388608,maxWork:133,chunkBytes:65536,cancelled:()=>signal.aborted,remainingMs:()=>Number.MAX_SAFE_INTEGER,onProgress:()=>{}});const after=await lstat(path,{bigint:true});signal.throwIfAborted();if(!after.isFile()||after.isSymbolicLink()||after.nlink!==1n||[after.dev,after.ino,after.size,after.mtimeNs,after.ctimeNs].some((value,index)=>value!==[before.dev,before.ino,before.size,before.mtimeNs,before.ctimeNs][index]))throw Error("Catalog publication changed while reading");return bytes;}catch(error){signal.throwIfAborted();throw error;}
}
async function roster(root:string,signal:AbortSignal):Promise<string[]>{
 const paths:string[]=[];let count=0;
 const visit=async(directory:string,prefix:string):Promise<void>=>{signal.throwIfAborted();const before=await lstat(directory,{bigint:true});if(!before.isDirectory()||before.isSymbolicLink())throw Error("Physical catalog directory required");const entries:import("node:fs").Dirent[]=[],handle=await opendir(directory);try{for(;;){signal.throwIfAborted();const entry=await handle.read();if(!entry)break;if(++count>4096)throw Error("Bounded catalog output roster required");entries.push(entry);}}finally{await handle.close();}entries.sort((a,b)=>a.name<b.name?-1:a.name>b.name?1:0);for(const entry of entries){signal.throwIfAborted();const name=prefix+entry.name;if(entry.isDirectory())await visit(join(directory,entry.name),name+"/");else if(entry.isFile())paths.push(name);else throw Error("Regular catalog output required");}const after=await lstat(directory,{bigint:true});if(!after.isDirectory()||[after.dev,after.ino,after.mtimeNs,after.ctimeNs].some((value,index)=>value!==[before.dev,before.ino,before.mtimeNs,before.ctimeNs][index]))throw Error("Catalog output roster changed");};
 await visit(root,"");return paths;
}
async function observeMcpCatalog<T>(workspace:string,catalogRoot:string|undefined,signal:AbortSignal,inspect:(snapshot:Snapshot,texts:readonly string[],publication:ReturnType<typeof parseCatalogPublicationV1>)=>Promise<T>):Promise<T>{
 signal.throwIfAborted();if(!catalogRoot)throw Error("Selected catalog publisher required");
 const root=await realpath(workspace),catalog=await realpath(catalogRoot);if(root!==resolve(workspace)||catalog!==resolve(catalogRoot))throw Error("Canonical selected catalog path required");
 const paths=await roster(catalog,signal),outputs:{path:string;bytes:Uint8Array}[]=[];let size=0;for(const path of paths){const bytes=await read(join(catalog,path),signal);size+=bytes.length;if(size>67108864)throw Error("Bounded catalog output bytes required");outputs.push({path,bytes});}const byPath=new Map(outputs.map(row=>[row.path,row.bytes])),decoder=new TextDecoder("utf-8",{fatal:true});const texts=names.map(name=>{const bytes=byPath.get(name);if(!bytes)throw Error("Complete selected catalog required");return decoder.decode(bytes);}),digest=createHash("sha256").update(texts.map((text,index)=>names[index]+"\0"+text).join("\0")).digest("hex");
 const publication=parseCatalogPublicationV1(JSON.parse(texts[0]!));if(resolve(root,publication.outputRoot)!==catalog)throw Error("Selected catalog publisher output changed");
 const result=await inspect(Object.freeze({root,catalogRoot:catalog,digest}),texts,publication);
 signal.throwIfAborted();if(!catalogObservedReceiptCurrentV1(root,texts[3]!,outputs.filter(row=>row.path!==names[3]),registryCatalogInputView(root,TAXONOMY)))throw new McpCatalogStaleV1();signal.throwIfAborted();const after=await Promise.all(names.map(name=>read(join(catalog,name),signal)));if(after.some((bytes,index)=>!Buffer.from(bytes).equals(byPath.get(names[index]!)!))||JSON.stringify(await roster(catalog,signal))!==JSON.stringify(paths))throw Error("Selected catalog changed during receipt validation");
 return result;
}

/** 🧊️ Verifies the configured catalog publication inside an issued, physically retained checkout. */
export async function verifyMcpSnapshotCatalogV1(workspace:string,sourceRoot:string,catalogRoot:string,signal:AbortSignal):Promise<Readonly<{sourceDigest:string;catalogRoot:string}>>{
 return withExistingCheckoutSnapshotV1(workspace,sourceRoot,signal,cut=>observeMcpCatalog(cut.root,catalogRoot,signal,async snapshot=>Object.freeze({sourceDigest:cut.digest,catalogRoot:snapshot.catalogRoot})));
}

/** 🔏️ Observes the selected current publisher and validates its exact missing component row. */
export async function inspectMcpPublisherV1(workspace:string,catalogRoot:string|undefined,missing:Missing,signal:AbortSignal,expected?:Snapshot):Promise<ObservedMcpPublisherV1>{
 return observeMcpCatalog(workspace,catalogRoot,signal,async(snapshot,texts,publication)=>{
 const {root}=snapshot;
 const native=readNativeCatalogV1(JSON.parse(texts[1]!)),parsed:unknown=JSON.parse(texts[2]!);if(!Array.isArray(parsed)||parsed.length>100000)throw Error("Bounded published plugin registry required");
 const rows=parsed.map(parseDeployedRegistryEntryV1),ids=new Set<string>();for(const row of rows){if(ids.has(row.pluginId))throw Error("Ambiguous published plugin identity");ids.add(row.pluginId)}
 const matches=native.plugins.filter(row=>row.pluginId===missing.pluginId),publishers=rows.filter(row=>row.pluginId===missing.pluginId);if(matches.length!==1||publishers.length!==1||native.plugins.filter(row=>row.cratePath===missing.cratePath).length!==1||rows.filter(row=>row.cratePath===missing.cratePath).length!==1||matches[0]!.cratePath!==missing.cratePath||publishers[0]!.cratePath!==missing.cratePath||publishers[0]!.wasmOut!==matches[0]!.wasmOut||publishers[0]!.role!==matches[0]!.role)throw Error("Missing component differs from selected catalog publisher");
 const crate=missing.cratePath;if(isAbsolute(crate)||crate.includes("\\")||crate.split("/").some(part=>!part||part==="."||part==="..")||!publicationIncludesPackageV1(publication,crate+"/Cargo.toml"))throw Error("Catalog publisher does not own component package");
 const manifest=resolve(root,crate,"Cargo.toml"),local=relative(root,manifest);if(!local||local===".."||local.startsWith(".."+sep)||await realpath(manifest)!==manifest)throw Error("Canonical publisher Cargo manifest required");
 const packageName=publishers[0]!.packageName;
 if(mcpComponentProjectV1(root,crate)!==packageName)throw Error("Cargo package differs from selected publisher");
 if(expected&&(expected.root!==root||expected.catalogRoot!==snapshot.catalogRoot||expected.digest!==snapshot.digest))throw Error("Selected catalog generation changed");
 return Object.freeze({...snapshot,pluginId:missing.pluginId,cratePath:crate,packageName,packageId:publishers[0]!.packageId,role:publishers[0]!.role});
 });
}

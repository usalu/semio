const viaV1=new Map<string,string>(),viaChainV1=(via:ReadonlyMap<string,string>,from:string):string=>{const out=[from];for(let at=via.get(from);at!==undefined&&out.length<14;at=via.get(at))out.push(at);return out.join(" <- ");};
import{nxAuthorizerWorkspaceCandidateV1,nxAuthorizerWorkspaceIndexV1,nxAuthorizerWorkspaceManifestsV1,resolveNxAuthorizerWorkspaceV1,type NxAuthorizerResolutionV1}from"./📦️workspace/🟦️.ts";
import authorizerSchema from "./🧬️schema/🔣️.json" with { type: "json" };
import tornContract from "./🩹️torn-import/🔣️.json" with { type: "json" };
import {tornActiveV1,tornHolesV1,tornMissV1,tornStateV1,type TornHoleV1,type TornStateV1} from "./🩹️torn-import/🟦️.ts";
import kernelSchema from "../../../../🏗️build/⌨️command/🧭️selection/🧬️schema/🔣️.json" with { type: "json" };
import {closureEntrySitesV1,closureLiteralSitesV1,closureRefusalV1,closurePackageNameV1,closureSpecifierKindV1,closureTargetSchemesV1,closureAbsentVersionV1} from "./🧭️sites/🟦️.ts";
import fs,{constants,readFileSync}from"node:fs";
import{runInThisContext}from"node:vm";
import{SOURCE_CLOSURE_TSX_COMPILER_V1,sourceClosureNodeAdmitCompilerV1,sourceClosureNodeCompilerMarkerV1,sourceClosureNodeJsxTextV1,sourceClosureNodeReadCompilerImageV1}from"../../../../🏗️build/📥️source/🔏️closure/🟢️node/🟨️jsx.mjs";
import{runtimeKeyV1}from"../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import{currentNxAuthorizerReadSessionV1,nxAuthorizerKindOfV1}from"./🔒️read-session/🟦️.ts";
import {createHash} from "node:crypto";
import {lstat,mkdir,open,opendir,readFile,realpath,rename,rm,writeFile} from "node:fs/promises";
import{nxAuthorizerMemoDirectoriesV1,nxAuthorizerMemoImplementationV1,readNxAuthorizerMemoV1,replayNxAuthorizerMemoPartialV1,replayNxAuthorizerMemoV1,writeNxAuthorizerMemoV1,type NxAuthorizerObservationV1}from"./🧊️memo/🟦️.ts";
import {dirname,extname,isAbsolute,join,posix,relative,resolve,sep} from "node:path";
import { runtimeResolveV1 } from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts";
import {refuseBootstrapV1} from "../../📖️texts/🟦️.ts";
import {concurrentEditV1,retryOnConcurrentEditV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {buildSourceCapacityV1,buildSourceSnapshotRowBytesV1} from "../../../../🏗️build/📥️source/🔏️closure/📏️capacity/🟦️.ts";
import {SnapshotFaultErrorV1,snapshotFaultOfV1} from "../../../../🏗️build/📸️snapshot/🧯️fault/🟦️.ts";
import closureSchema from "../../../../🏗️build/📥️source/🔏️closure/🧬️schema/🔣️.json" with { type: "json" };

/** 🧬️ Exact runtime source names and bytes compiled into one release toolkit. */
export interface NxAuthorizerSourceManifestV1 {readonly version:1;readonly mode:"release";readonly entry:string;readonly resolutions:readonly NxAuthorizerResolutionV1[];readonly sources:readonly {readonly path:string;readonly sha256:string}[];}
/** 🧊️ Frozen compiler inputs stay behind repository-owned values. */
export interface NxAuthorizerSourcesV1 {readonly manifest:NxAuthorizerSourceManifestV1;readonly digest:string;}
/** 📌️ The exact pinned tool intrinsics shared by runtime source capture and compilation. */
export const nxAuthorizerExternalModulesV1=Object.freeze(["nx/src/tasks-runner/create-task-graph","nx/src/hasher/task-hasher","nx/src/utils/workspace-context","nx/src/daemon/client/client","nx/src/native","nx/src/utils/consume-messages-from-socket","nx/src/daemon/socket-utils","nx/src/daemon/client/daemon-environment"]);
import graphMaterials from "../../../../🏗️build/🕸️graph/🔐️authority/📋️sources/🔣️.json" with{type:"json"};
import { refuseCachingV1 } from "../../../📖️texts/🟦️.ts";

type CapturedJsxCompilerV1=Readonly<{marker:string;get:()=>ReturnType<typeof sourceClosureNodeAdmitCompilerV1>}>;
type DerivedImportsV1=Readonly<{installed:Readonly<Record<string,string>>;roots:ReadonlyMap<string,readonly string[]>;dataOnly?:ReadonlySet<string>;jsx?:CapturedJsxCompilerV1}>;
const capturedBytes=new WeakMap<NxAuthorizerSourcesV1,ReadonlyMap<string,Uint8Array>>(),capturedHeld=new WeakMap<NxAuthorizerSourcesV1,ReadonlyMap<string,Uint8Array>>(),capturedHoles=new WeakMap<NxAuthorizerSourcesV1,readonly TornHoleV1[]>(),capturedInstalled=new WeakMap<NxAuthorizerSourcesV1,DerivedImportsV1>(),catalogueCaptures=new WeakMap<NxAuthorizerSourcesV1,NxAuthorizerCatalogueCollectorV1>(),capturedImports=new WeakMap<NxAuthorizerSourcesV1,ReadonlyMap<string,Readonly<Record<string,string>>>>(),capturedStructures=new WeakMap<NxAuthorizerSourcesV1,Readonly<{directories:readonly Readonly<{path:string;dev:string;ino:string}>[];observations:readonly NxAuthorizerObservationV1[]}>>();
/** 📚️ Collects the catalogue data files a capture adds beyond the import closure through the port that reads them. Injected by the caller that asks for it, so the capture itself reaches no graph inference.
 * @see ../../../../🏗️build/🕸️graph/📥️inference/♻️revision/📋️roster/📌️capture/📥️source/🟨️.mjs the collector of the build graph */
export type NxAuthorizerCatalogueCollectorV1=(root:string,port:Readonly<{exists:(path:string)=>Promise<boolean>;read:(path:string)=>Promise<Uint8Array>}>)=>Promise<void>;
/** 🛠️ Selects what a capture derives beyond the compiler toolkit: installed third-party packages and computed-site roots for command closures. */
export interface NxAuthorizerCaptureOptionsV1{readonly installed?:boolean;readonly workspaceSources?:boolean;readonly catalogueData?:false|NxAuthorizerCatalogueCollectorV1;readonly roots?:ReadonlyMap<string,readonly string[]>;readonly memo?:Readonly<{file:string;served?:(served:"memo"|"capture")=>void}>;readonly proven?:(path:string)=>Uint8Array|undefined;readonly report?:(text:string)=>void;readonly probe?:(kind:"read"|"entry",path:string,attempt:number)=>void|Promise<void>}
function requireCapturedBytesV1(source:NxAuthorizerSourcesV1):ReadonlyMap<string,Uint8Array>{
 const bytes=capturedBytes.get(source);
 if(!bytes)throw Error("Original captured authorizer bytes required");
 return bytes;
}
/** 🧷️ Returns an independent copy of the exact byte census. */
export function nxAuthorizerCapturedBytesV1(source:NxAuthorizerSourcesV1):ReadonlyMap<string,Uint8Array>{return new Map([...requireCapturedBytesV1(source)].map(([path,value])=>[path,new Uint8Array(value)]));}
/** 📏️ Reads a source's admitted length without duplicating its captured body. */
export function nxAuthorizerCapturedByteLengthV1(source:NxAuthorizerSourcesV1,path:string):number|undefined{return requireCapturedBytesV1(source).get(path)?.byteLength;}
/** 🔐️ Verifies the captured entrypoint and worker roles without lending the original bodies. */
export function requireNxAuthorizerCapturedEntrypointsV1(source:NxAuthorizerSourcesV1,environment:Readonly<Record<string,string|undefined>>):void{
 const bytes=requireCapturedBytesV1(source);requireNxAuthorizerEntrySitesDeclaredV1(bytes,environment);requireNxAuthorizerWorkerRolesDispatchedV1(bytes,environment);
}
/** 🧬️ One admitted original body as a view of its backing bytes (nothing is copied or encoded). */
export function nxAuthorizerCapturedImageV1(source:NxAuthorizerSourcesV1,path:string):Buffer{
 const bytes=requireCapturedBytesV1(source).get(path);if(!bytes)throw Error("Original captured authorizer body required");
 return Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength);
}
/** 📦️ Installed third-party tool packages that stay outside the captured closure and load natively from the pinned installation. */
export const nxAuthorizerInstalledPackagesV1=Object.freeze(["typescript","vite","vitest/config"]);
const runtimeDataCompanionPathsV1=new Set(authorizerSchema.$defs.RuntimeDataCompanions.const.flatMap(row=>row.paths));
const external=new Set([...nxAuthorizerExternalModulesV1,...nxAuthorizerInstalledPackagesV1]),maximumSourceFiles=authorizerSchema.properties.sources.maxItems,computedRoots=new Map<string,readonly string[]>(authorizerSchema.$defs.ComputedImportSites.const.filter(row=>row.roots.length).map(row=>[row.owner,Object.freeze([...row.roots])] as const)),runtimeDataCompanions=new Map<string,readonly string[]>([...new Set([...authorizerSchema.$defs.RuntimeDataCompanions.const.map(row=>row.owner),...computedRoots.keys()])].map(owner=>[owner,Object.freeze([...authorizerSchema.$defs.RuntimeDataCompanions.const.filter(row=>row.owner===owner).flatMap(row=>row.paths),...(computedRoots.get(owner)??[])])] as const));
/** 🚫️ The owners whose computed-site roots a capture of one entry leaves out (`ComputedRootExclusions`), by entry. */
const excludedRootOwners=new Map<string,ReadonlySet<string>>(authorizerSchema.$defs.ComputedRootExclusions.const.map(row=>row.entry).filter((entry,at,all)=>all.indexOf(entry)===at).map(entry=>[entry,new Set(authorizerSchema.$defs.ComputedRootExclusions.const.filter(row=>row.entry===entry).map(row=>row.owner))] as const));
/** 🧭️ The computed-site roots a capture of `entry` derives: all of `ComputedImportSites` but the owners the entry excludes. */
const computedRootsOfV1=(entry:string):ReadonlyMap<string,readonly string[]>=>{const left=excludedRootOwners.get(entry);return left===undefined?computedRoots:new Map([...computedRoots].filter(([owner])=>!left.has(owner)));};
/** 🧷️ The data companions of one file in the capture of `entry`: the declared ones and the roots its computed sites may load, unless the entry excludes them. */
const companionsOfV1=(entry:string,owner:string):readonly string[]=>excludedRootOwners.get(entry)?.has(owner)===true?authorizerSchema.$defs.RuntimeDataCompanions.const.filter(row=>row.owner===owner).flatMap(row=>row.paths):runtimeDataCompanions.get(owner)??[];
const sealedEntries = new Set([
  posix.join(graphMaterials.workspaceLibraryPath, "🏗️build/🏛️sealed/🚪️entry/🟦️.ts"),
  ...Object.values(kernelSchema.properties.kernels.const).map(path => posix.join(graphMaterials.workspaceLibraryPath, "🏗️build/⌨️command", path)),
]);
const hash=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");
const compare=(left:string,right:string)=>Buffer.compare(Buffer.from(left),Buffer.from(right));
const sourceText=(bytes:Uint8Array)=>Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength).toString("utf8");
/** 🧱️ The workspace path of the roster that declares the graph implementation files; the only graph fact this module holds before a capture, because every other one is read from the captured bytes of the roster.
 * @see ../../../../🏗️build/🕸️graph/🔐️authority/📋️sources/🔣️.json */
export const nxAuthorizerGraphRosterPathV1=graphMaterials.workspaceLibraryPath+"/🏗️build/🕸️graph/🔐️authority/📋️sources/🔣️.json";
/** 🧾️ Reads the graph authority and the implementation files a captured roster declares, so the closure follows the captured bytes and never a roster this process loaded before the file changed. */
export function nxAuthorizerGraphCompanionsV1(bytes:Uint8Array):Readonly<{authority:string;companions:readonly string[]}>{
 const roster:unknown=JSON.parse(sourceText(bytes)),names=(value:unknown):readonly string[]=>{if(!Array.isArray(value)||value.some(name=>typeof name!=="string"))throw Error("Closed graph roster names required");return value as string[];};
 if(roster===null||typeof roster!=="object")throw Error("Graph roster object required");const row=roster as Record<string,unknown>;if(typeof row.workspaceLibraryPath!=="string"||typeof row.graphAuthority!=="string")throw Error("Graph roster library and authority required");
 return Object.freeze({authority:row.workspaceLibraryPath+"/"+row.graphAuthority,companions:Object.freeze([...names(row.graphSelf),...names(row.graphAdditional)].map(name=>row.workspaceLibraryPath+"/"+name))});
}
/** 🚪️ Refuses captured files that name a process or thread entry by a computed path (`new URL(x, import.meta.url)`, `join(import.meta.dir, x)`) unless `ComputedEntrySites` declares the owner with exactly that many sites: the capture follows every literal entry site, so a computed one is the only way a child could run code the sealed snapshot does not hold. The refusal names every file in English and German and never skips one.
 * @see ./🧭️sites/🟦️.ts `closureEntrySitesV1` */
export function requireNxAuthorizerEntrySitesDeclaredV1(files:ReadonlyMap<string,Uint8Array>,environment:Readonly<Record<string,string|undefined>>=process.env):void{
 const declared=new Map<string,number>(authorizerSchema.$defs.ComputedEntrySites.const.map(row=>[row.owner,row.count] as const)),found:string[]=[];
 for(const[path,bytes]of files){
  if(!/\.[cm]?[jt]sx?$/u.test(path)||/\.d\.[cm]?ts$/u.test(path))continue;
  const computed=closureEntrySitesV1(path,sourceText(bytes)).filter(site=>site.specifier===null);
  if(computed.length>0&&declared.get(path)!==computed.length)found.push(path+":"+computed[0]!.line+" ("+computed.length+" site"+(computed.length===1?"":"s")+", "+(declared.get(path)??0)+" declared)");
 }
 if(found.length>0)throw closureRefusalV1("entry-site",{importer:found.slice(0,8).join(", ")+(found.length>8?" and "+(found.length-8)+" more":""),detail:String(found.length)+" file(s)"},environment);
}
const jsxSourceV1=(path:string):boolean=>/\.[jt]sx$/u.test(path);

/** 🪡️ Reads the locked compiler image once and admits those exact bytes when the capture transforms JSX. */
function captureJsxCompilerV1(root:string):CapturedJsxCompilerV1{
 const image=sourceClosureNodeReadCompilerImageV1(root,fs,join,closureSchema.definitions.JsxCompiler.const);
 const marker=sourceClosureNodeCompilerMarkerV1(JSON.parse(image.manifest).version,image.bytes);
 let compiler:ReturnType<typeof sourceClosureNodeAdmitCompilerV1>|undefined;
 return {marker,get:()=>compiler??=sourceClosureNodeAdmitCompilerV1({...image,marker},{createHash,runInThisContext,getBuiltinModule:process.getBuiltinModule.bind(process),dirname})};
}

/** 🔎️ Reads the literal sites a capture follows: scanner imports and relative createRequire calls, plus, when third-party packages are derived, every literal require, resolve and package site. */
function derivedImportRowsV1(path:string,source:string,installed:boolean,jsx?:CapturedJsxCompilerV1):readonly {path:string;lenient:boolean;dynamic:boolean}[]{
 const emitted=jsx?sourceClosureNodeJsxTextV1(path,source,jsx.get()):source;
 const rows=new Map(closureLiteralSitesV1(path,emitted).filter(row=>installed||row.scanned||row.kind==="create-require"&&row.specifier.startsWith(".")).map(row=>[row.specifier,{path:row.specifier,lenient:row.lenient,dynamic:row.kind==="dynamic"}]));
 for(const site of closureEntrySitesV1(path,source))if(site.specifier!==null&&!rows.has(site.specifier)&&!sealedEntries.has(posix.join(posix.dirname(path),site.specifier)))rows.set(site.specifier,{path:site.specifier,lenient:true,dynamic:true});
 return [...rows.values()];
}

const siteStoreV1=authorizerSchema.$defs.SiteRowStorePolicy.const;
type SiteRowV1=Readonly<{path:string;lenient:boolean;dynamic:boolean}>;
const siteRows=new Map<string,readonly SiteRowV1[]>(),siteStats={hits:0,misses:0},siteState:{loaded:string|undefined;dirty:boolean;implementation:string|undefined}={loaded:undefined,dirty:false,implementation:undefined};
const siteRowOkV1=(row:unknown):row is SiteRowV1=>typeof row==="object"&&row!==null&&Object.keys(row).sort().join(",")==="dynamic,lenient,path"&&typeof (row as SiteRowV1).path==="string"&&typeof (row as SiteRowV1).lenient==="boolean"&&typeof (row as SiteRowV1).dynamic==="boolean";
/** 🧬️ Names the code that decides the import sites of a file (the site reader, the module-reference scanner, the row derivation below and the runtime), so a store is never read by code other than the code that wrote it. */
function siteImplementationV1():string{
 if(siteState.implementation===undefined){
  const digest=createHash("sha256").update(runtimeKeyV1()+"\0"+derivedImportRowsV1.toString()+"\0");
  digest.update(JSON.stringify(closureSchema.definitions.JsxCompiler.const)+"\0");
  digest.update("../../../../🏗️build/📥️source/🔏️closure/🟢️node/🟨️jsx.mjs\0").update(readFileSync(new URL("../../../../🏗️build/📥️source/🔏️closure/🟢️node/🟨️jsx.mjs",import.meta.url)));
  digest.update("./🧭️sites/🟦️.ts\0").update(readFileSync(new URL("./🧭️sites/🟦️.ts",import.meta.url)));
  digest.update("./🧭️sites/🧬️schema/🔣️.json\0").update(readFileSync(new URL("./🧭️sites/🧬️schema/🔣️.json",import.meta.url)));
  digest.update("../../../../🏗️build/🧮️task-model/🔎️module-references/🟦️.ts\0").update(readFileSync(new URL("../../../../🏗️build/🧮️task-model/🔎️module-references/🟦️.ts",import.meta.url)));
  siteState.implementation=digest.digest("hex");
 }
 return siteState.implementation;
}
/** 🔢️ How many import sites a capture read back from the store and how many it derived since the last reset. */
export const nxAuthorizerSiteRowsStatsV1=():Readonly<{hits:number;misses:number}>=>({...siteStats});
/** 🧹️ Forgets the rows held in this process and the counters, as a new process starts. */
export function resetNxAuthorizerSiteRowsV1():void{siteRows.clear();siteStats.hits=0;siteStats.misses=0;siteState.loaded=undefined;siteState.dirty=false;}
/** 🗂️ Loads the site row store of a workspace once per process; a missing, torn, oversized or foreign store is no store. Each row is only ever used under the key `sha256(bytes) path installed`, so a row is proven by the bytes in hand, never trusted by name. */
async function loadSiteRowsV1(file:string):Promise<void>{
 if(siteState.loaded===file)return;
 siteState.loaded=file;
 try{
  const facts=await lstat(file);if(!facts.isFile()||facts.size>siteStoreV1.maximumBytes)return;
  const value=JSON.parse(await readFile(file,"utf8")) as{version?:unknown;implementation?:unknown;rows?:unknown};
  if(value.version!==1||value.implementation!==siteImplementationV1()||!Array.isArray(value.rows))return;
  for(const row of value.rows as unknown[]){if(!Array.isArray(row)||row.length!==2||typeof row[0]!=="string"||!/^[0-9a-f]{64}\x00/u.test(row[0])||!Array.isArray(row[1])||!row[1].every(siteRowOkV1))continue;if(!siteRows.has(row[0]))siteRows.set(row[0],row[1] as readonly SiteRowV1[]);}
 }catch{}
}
/** 💾️ Stores the rows of this process beside those another process stored meanwhile, atomically and bounded (oldest rows first out); a failure costs the next process only the derivation. */
async function saveSiteRowsV1(file:string):Promise<void>{
 if(!siteState.dirty)return;
 siteState.dirty=false;
 const merged=new Map<string,readonly SiteRowV1[]>();
 try{const value=JSON.parse(await readFile(file,"utf8")) as{version?:unknown;implementation?:unknown;rows?:unknown};if(value.version===1&&value.implementation===siteImplementationV1()&&Array.isArray(value.rows))for(const row of value.rows as unknown[])if(Array.isArray(row)&&row.length===2&&typeof row[0]==="string"&&Array.isArray(row[1])&&row[1].every(siteRowOkV1))merged.set(row[0],row[1] as readonly SiteRowV1[]);}catch{}
 for(const[key,rows] of siteRows){merged.delete(key);merged.set(key,rows);}
 const kept=[...merged].slice(-siteStoreV1.maximumEntries),temporary=file+"."+process.pid+"."+Date.now()+".tmp";
 try{
  const text=JSON.stringify({version:1,implementation:siteImplementationV1(),rows:kept});
  if(Buffer.byteLength(text)>siteStoreV1.maximumBytes)return;
  await mkdir(dirname(file),{recursive:true,mode:0o700});await writeFile(temporary,text,{mode:0o600});await rename(temporary,file);
 }catch{try{await rm(temporary,{force:true});}catch{}}
}
/** 🔎️ The import sites of one file, derived once per content: the key is the sha-256 of the bytes in hand, the path and the mode, so the row of another content is never served. */
function scannedImportRowsV1(path:string,source:string,installed:boolean,jsx?:CapturedJsxCompilerV1):readonly SiteRowV1[]{
 const key=createHash("sha256").update(source).digest("hex")+"\0"+path+"\0"+(installed?"1":"0")+"\0"+(jsx?.marker??""),held=siteRows.get(key);
 if(held!==undefined){siteStats.hits++;return held;}
 siteStats.misses++;const rows=derivedImportRowsV1(path,source,installed,jsx);siteRows.set(key,rows);siteState.dirty=true;return rows;
}
function sourcePath(root:string,path:string):string{
 if(!path||isAbsolute(path)||/[:\\\0]/u.test(path)||path.split("/").some(part=>!part||part==="."||part===".."))throw Error("Closed authorizer relative source path required: "+JSON.stringify(String(path).slice(0,256)));
 const absolute=join(root,path);if(absolute.length>256||[...absolute].length>256)throw Error("Authorizer materialized source path exceeds 256 characters");return absolute;
}
/** 🧭️ Remembers the identity of every directory one capture reads below, so the ancestors of a thousand files and of every listed entry are looked at once and once more when the capture ends instead of twice per file and several times per entry (93,000 `lstat` calls for 1,400 files become about 7,000). */
export interface NxAuthorizerAncestryV1{readonly known:Map<string,Promise<Readonly<{device:bigint;inode:bigint}>>>;readonly absent:Set<string>}
/** 📒️ Opens the empty ancestry ledger of one capture. */
export function createNxAuthorizerAncestryV1():NxAuthorizerAncestryV1{return{known:new Map(),absent:new Set()};}
async function directoryIdentityV1(path:string):Promise<Readonly<{device:bigint;inode:bigint}>>{
 const status=await lstat(path,{bigint:true});if(!status.isDirectory()||status.isSymbolicLink())throw refuseBootstrapV1("refused","tools.authorizer-directory-linked",{path});
 return Object.freeze({device:status.dev,inode:status.ino});
}
function admitDirectoryV1(ledger:NxAuthorizerAncestryV1,path:string):Promise<Readonly<{device:bigint;inode:bigint}>>{
 let known=ledger.known.get(path);if(!known){const session=currentNxAuthorizerReadSessionV1();known=session?.directories.get(path);if(!known){known=directoryIdentityV1(path);session?.directories.set(path,known);if(session)known.catch(()=>{if(session.directories.get(path)===known)session.directories.delete(path);});}ledger.known.set(path,known);}
 return known;
}
/** 🔁️ Looks once more at every directory the capture relied on and refuses when any of them is no longer the directory it first was. */
export async function verifyNxAuthorizerAncestryV1(ledger:NxAuthorizerAncestryV1,signal:AbortSignal):Promise<void>{
 const rows=[...ledger.known];
 for(let offset=0;offset<rows.length;offset+=32){signal.throwIfAborted();await Promise.all(rows.slice(offset,offset+32).map(async([path,identity])=>{let first;try{first=await identity;}catch{return;}const now=await directoryIdentityV1(path).catch(()=>undefined);if(!now||now.device!==first.device||now.inode!==first.inode)throw refuseBootstrapV1("stale","tools.authorizer-ancestry-changed");}));}
 signal.throwIfAborted();
}
/** 🔒️ Reads actual regular source bytes without following substituted ancestry; with a ledger the ancestors are admitted once per capture and checked again when the capture ends. */
export async function readNxAuthorizerSourceV1(root:string,path:string,signal:AbortSignal,ledger?:NxAuthorizerAncestryV1,maximumBytes:number=closureSchema.definitions.Policy.const.maximumFileBytes):Promise<Uint8Array>{
 signal.throwIfAborted();const session=currentNxAuthorizerReadSessionV1();if(session===undefined)return await readLiveNxAuthorizerSourceV1(root,path,signal,ledger,maximumBytes);
 const ancestry=ledger??createNxAuthorizerAncestryV1(),key=sourcePath(root,path);let parent=root;await admitDirectoryV1(ancestry,parent);for(const part of path.split("/").slice(0,-1)){parent=join(parent,part);await admitDirectoryV1(ancestry,parent);}
 const finish=async(bytes:Uint8Array)=>{signal.throwIfAborted();if(bytes.byteLength>maximumBytes)throw Error("Authorizer requires bounded original regular source: "+path);if(!ledger)await verifyNxAuthorizerAncestryV1(ancestry,signal);return bytes;};
 const held=session.files.get(key);if(held!==undefined)return await finish(await held);
 const reading=readLiveNxAuthorizerSourceV1(root,path,signal,ancestry,maximumBytes);
 if(maximumBytes<closureSchema.definitions.Policy.const.maximumFileBytes){
  const bytes=await reading,chosen=session.files.get(key);
  if(chosen===undefined){session.charge(bytes.byteLength);session.files.set(key,reading);return await finish(bytes);}
  return await finish(await chosen);
 }
 const charged=reading.then(bytes=>{session.charge(bytes.byteLength);return bytes;});session.files.set(key,charged);
 try{return await finish(await charged);}catch(error){if(session.files.get(key)===charged)session.files.delete(key);throw error;}
}
async function readLiveNxAuthorizerSourceV1(root:string,path:string,signal:AbortSignal,ledger:NxAuthorizerAncestryV1|undefined,maximumBytes:number):Promise<Uint8Array>{
 signal.throwIfAborted();const absolute=sourcePath(root,path),parents=[root];let current=root;
 for(const part of path.split("/").slice(0,-1)){current=join(current,part);parents.push(current);}
 const ancestry=await Promise.all(parents.map(async path=>{if(ledger){await admitDirectoryV1(ledger,path);return undefined;}const status=await lstat(path,{bigint:true});if(!status.isDirectory()||status.isSymbolicLink())throw Error("Authorizer source requires no-follow directories");return {path,device:status.dev,inode:status.ino};}));
 const before=await lstat(absolute,{bigint:true});signal.throwIfAborted();if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size>BigInt(maximumBytes))throw Error("Authorizer requires bounded original regular source: "+path);const fd=await open(absolute,constants.O_RDONLY|(constants.O_NOFOLLOW??0));let failed=false,failure:unknown,bytes:Uint8Array|undefined;
 try{signal.throwIfAborted();const original=await fd.stat({bigint:true});signal.throwIfAborted();const stamp=(row:typeof original)=>[row.dev,row.ino,row.size,row.nlink,row.mtimeNs,row.ctimeNs].join(":");if(!original.isFile()||stamp(original)!==stamp(before))throw Error("Original authorizer descriptor required");const buffer=Buffer.alloc(Number(original.size));for(let offset=0;offset<buffer.length;){const row=await fd.read(buffer,offset,buffer.length-offset,offset);signal.throwIfAborted();if(!row.bytesRead)throw Error("Short authorizer Source read");offset+=row.bytesRead;}const tail=await fd.read(Buffer.alloc(1),0,1,buffer.length);signal.throwIfAborted();const after=await fd.stat({bigint:true});signal.throwIfAborted();const named=await lstat(absolute,{bigint:true});signal.throwIfAborted();if(tail.bytesRead||!named.isFile()||named.isSymbolicLink()||stamp(original)!==stamp(after)||stamp(original)!==stamp(named))throw Error("Authorizer source changed during capture");for(const row of ancestry){if(!row)continue;const status=await lstat(row.path,{bigint:true});signal.throwIfAborted();if(!status.isDirectory()||status.isSymbolicLink()||status.dev!==row.device||status.ino!==row.inode)throw refuseBootstrapV1("stale","tools.authorizer-ancestry-changed");}bytes=buffer;}catch(error){failed=true;failure=error;}try{await fd.close();}catch(error){if(!failed){failed=true;failure=error;}else try{console.error("[authorizer] Source descriptor close failed after primary",error);}catch{}}if(failed)throw failure;signal.throwIfAborted();return bytes!;
}
interface RuntimeDataDiscoveryV1{readonly directories:Set<string>;readonly results:Set<string>;readonly observed?:NxAuthorizerObservationV1[];readonly ancestry?:NxAuthorizerAncestryV1;readonly probe?:(kind:"entry",path:string)=>void|Promise<void>;entries:number;bytes:number}
const discoveryPolicy=authorizerSchema.$defs.RuntimeDataDiscoveryPolicy.const;
function discoveryStampV1(value:Awaited<ReturnType<typeof lstat>>):string{return["dev","ino","mode","nlink","size","mtimeNs","ctimeNs"].map(key=>String(value[key as keyof typeof value])).join(":");}
async function discoveryAncestorsV1(root:string,path:string,signal:AbortSignal,ledger?:NxAuthorizerAncestryV1):Promise<readonly{path:string;stamp:string;device:bigint;inode:bigint}[]>{
 sourcePath(root,path);const rows=[],parts=path.split("/");let target=root;for(let index=-1;index<parts.length;index++){signal.throwIfAborted();if(index>=0)target=join(target,parts[index]!);if(target.length>256)throw Error("Bounded authorizer DATA ancestry required");if(ledger&&index<parts.length-1){await admitDirectoryV1(ledger,target);signal.throwIfAborted();continue;}const facts=await lstat(target,{bigint:true});signal.throwIfAborted();if(!facts.isDirectory()||facts.isSymbolicLink())throw Error("No-follow authorizer DATA directory required");rows.push({path:target,stamp:discoveryStampV1(facts),device:facts.dev,inode:facts.ino});}return rows;
}
async function discoveryDirectoryHoldsV1(rows:readonly{path:string;stamp:string;device:bigint;inode:bigint}[],signal:AbortSignal):Promise<void>{for(let index=0;index<rows.length;index++){const row=rows[index]!;signal.throwIfAborted();const facts=await lstat(row.path,{bigint:true});signal.throwIfAborted();if(!facts.isDirectory()||facts.isSymbolicLink()||facts.dev!==row.device||facts.ino!==row.inode||index===rows.length-1&&discoveryStampV1(facts)!==row.stamp)throw Error("Authorizer DATA directory changed");}}
/** 🔣️ Discovers bounded module-owned JSON DATA without granting executable import authority. */
async function runtimeDataDiscoveryV1(root:string,path:string,source:string,signal:AbortSignal,state:RuntimeDataDiscoveryV1):Promise<string[]>{
 sourcePath(root,path);signal.throwIfAborted();if(!/\.[cm]?[jt]sx?$/u.test(path))return[];const rows=new Set<string>(),directory=dirname(path)==="."?"":dirname(path)+"/",add=(path:string,facts:Readonly<{isFile():boolean;isSymbolicLink():boolean;size:bigint|number}>)=>{if(!facts.isFile()||facts.isSymbolicLink()||facts.size<0||facts.size>4_194_304n)throw Error("Bounded ordinary authorizer JSON DATA required");if(!state.results.has(path)){if(state.results.size>=discoveryPolicy.maximumResults||state.bytes+Number(facts.size)>discoveryPolicy.maximumDeclaredBytes)throw Error("Authorizer DATA result capacity exceeded");state.results.add(path);state.bytes+=Number(facts.size);}rows.add(path);},pending=[{path:directory+"🧬️schema",depth:0}];
 while(pending.length){signal.throwIfAborted();const current=pending.pop()!;sourcePath(root,current.path);if(current.depth>discoveryPolicy.maximumDepth)throw Error("Authorizer DATA directory depth exceeded");if(state.directories.has(current.path))continue;if(state.ancestry?.absent.has(current.path))continue;
  const session=currentNxAuthorizerReadSessionV1(),sessionKey=sourcePath(root,current.path),held=session?.listings.get(sessionKey);
  if(held!==undefined||session?.kinds.get(sessionKey)==="absent"){
   if(held===undefined||held.absent===true){state.ancestry?.absent.add(current.path);state.observed?.push({kind:"absent",path:current.path});continue;}
   if(state.directories.size>=discoveryPolicy.maximumDirectories)throw Error("Authorizer DATA directory capacity exceeded");
   state.directories.add(current.path);const kept:(readonly[string,"d"|"f"])[]=[];
   for(const row of held.rows){if(state.entries>=discoveryPolicy.maximumEntries)throw Error("Authorizer DATA entry capacity exceeded");state.entries++;const child=current.path+"/"+row.name;sourcePath(root,child);kept.push([row.name,row.directory?"d":"f"]);if(row.directory){if(pending.length+state.directories.size>=discoveryPolicy.maximumDirectories)throw Error("Authorizer DATA directory capacity exceeded");pending.push({path:child,depth:current.depth+1});}else if(extname(child)===".json")add(child,{isFile:()=>true,isSymbolicLink:()=>false,size:row.size});}
   state.observed?.push({kind:"directory",path:current.path,entries:kept.sort((a,b)=>compare(a[0],b[0]))});continue;
  }
  let ancestry;try{ancestry=await discoveryAncestorsV1(root,current.path,signal,state.ancestry);}catch(error){signal.throwIfAborted();if((error as NodeJS.ErrnoException).code==="ENOENT"){if(session!==undefined&&!session.listings.has(sessionKey))session.listings.set(sessionKey,{absent:true});state.ancestry?.absent.add(current.path);state.observed?.push({kind:"absent",path:current.path});continue;}throw error;}if(state.directories.size>=discoveryPolicy.maximumDirectories)throw Error("Authorizer DATA directory capacity exceeded");state.directories.add(current.path);signal.throwIfAborted();const stream=await opendir(sourcePath(root,current.path),{bufferSize:1}),seen:(readonly[string,"d"|"f"])[]=[],listed:{name:string;directory:boolean;size:bigint}[]=[];let failed=false,primary:unknown;
  try{signal.throwIfAborted();await discoveryDirectoryHoldsV1(ancestry,signal);for(;;){signal.throwIfAborted();const entry=await stream.read();signal.throwIfAborted();await discoveryDirectoryHoldsV1(ancestry,signal);if(!entry)break;if(state.entries>=discoveryPolicy.maximumEntries)throw Error("Authorizer DATA entry capacity exceeded");state.entries++;const child=current.path+"/"+entry.name;sourcePath(root,child);await discoveryDirectoryHoldsV1(ancestry,signal);await state.probe?.("entry",child);const facts=await lstat(sourcePath(root,child),{bigint:true});signal.throwIfAborted();await discoveryDirectoryHoldsV1(ancestry,signal);if(facts.isSymbolicLink())throw Error("No-follow authorizer DATA entry required");seen.push([entry.name,facts.isDirectory()?"d":"f"]);listed.push({name:entry.name,directory:facts.isDirectory(),size:facts.size});if(facts.isDirectory()){if(pending.length+state.directories.size>=discoveryPolicy.maximumDirectories)throw Error("Authorizer DATA directory capacity exceeded");pending.push({path:child,depth:current.depth+1});}else if(facts.isFile()){if(extname(child)===".json")add(child,facts);}else throw refuseCachingV1("invalid","bootstrap.ordinary-authorizer-data-entry-required");}await discoveryDirectoryHoldsV1(ancestry,signal);}catch(error){failed=true;primary=error;}try{await stream.close();signal.throwIfAborted();}catch(error){if(!failed){failed=true;primary=error;}}if(failed)throw primary;await discoveryDirectoryHoldsV1(ancestry,signal);signal.throwIfAborted();if(session!==undefined&&!session.listings.has(sessionKey))session.listings.set(sessionKey,{rows:listed});state.observed?.push({kind:"directory",path:current.path,entries:seen.sort((a,b)=>compare(a[0],b[0]))});
 }
 for(const match of source.matchAll(/(["'\x60])(\.{1,2}\/[^"'\x60\\\r\n$]+\.json)\1/gu)){signal.throwIfAborted();const child=relative(root,resolve(root,directory,match[2]!)).replaceAll("\\","/");if(child.split("/").some(part=>part===".."||part==="node_modules"||part===".cache"))continue;sourcePath(root,child);const sessionJson=currentNxAuthorizerReadSessionV1(),sessionJsonKey=sourcePath(root,child);if(sessionJson?.kinds.get(sessionJsonKey)==="absent"){state.observed?.push({kind:"absent",path:child});continue;}let ancestry;try{const parent=dirname(child);ancestry=parent==="."?[]:await discoveryAncestorsV1(root,parent,signal,state.ancestry);}catch(error){signal.throwIfAborted();if((error as NodeJS.ErrnoException).code==="ENOENT"){if(sessionJson!==undefined&&!sessionJson.kinds.has(sessionJsonKey))sessionJson.kinds.set(sessionJsonKey,"absent");state.observed?.push({kind:"absent",path:child});continue;}throw error;}if(dirname(child)==="."){signal.throwIfAborted();const facts=await lstat(root,{bigint:true});signal.throwIfAborted();if(!facts.isDirectory()||facts.isSymbolicLink())throw refuseCachingV1("invalid","bootstrap.no-follow-authorizer-data-root-required");ancestry=[{path:root,stamp:discoveryStampV1(facts),device:facts.dev,inode:facts.ino}];}let facts;try{signal.throwIfAborted();facts=await lstat(sourcePath(root,child),{bigint:true});signal.throwIfAborted();}catch(error){signal.throwIfAborted();if((error as NodeJS.ErrnoException).code==="ENOENT"){if(sessionJson!==undefined&&!sessionJson.kinds.has(sessionJsonKey))sessionJson.kinds.set(sessionJsonKey,"absent");state.observed?.push({kind:"absent",path:child});continue;}throw error;}await discoveryDirectoryHoldsV1(ancestry,signal);add(child,facts);}
 return[...rows].sort(compare);
}
/** 🪢️ Recognizes an installed package within the checkout or through a package mount attached to the importing scope. */
async function installedDirectoryV1(root:string,from:string,candidate:string,actual:string,name:string,signal:AbortSignal):Promise<string|undefined>{
 const parts=actual.split(sep),at=parts.lastIndexOf("node_modules"),names=name.split("/"),end=at+1+names.length;
 if(at<0||parts.length<=end||parts.slice(at+1,end).join("/")!==name)return undefined;
 const directory=parts.slice(0,end).join(sep);
 if(!isAbsolute(candidate)&&!candidate.startsWith("../")&&candidate!=="..")return directory;
 const origin=resolve(root,from),inside=relative(root,origin);
 if(isAbsolute(inside)||inside.split(sep)[0]==="..")return undefined;
 for(let scope=origin;;scope=dirname(scope)){
  signal.throwIfAborted();
  try{if(await realpath(join(scope,"node_modules",...names))===directory)return directory;}
  catch(error){if(!["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
  if(scope===root)return undefined;
 }
}
/** 🎉️ Pins one installed third-party package by name and installed version, the declared dependency image a command closure resolves natively. */
/** 🔁️ Whether a failed package resolution is a passing condition of the host (descriptors, memory, I/O, a busy file), not proof that the package is absent: such a failure must stop the capture, never be memoised as an absent package that the drift guard later refuses. */
export function nxAuthorizerTransientResolutionV1(error:unknown):boolean{
 for(let value=error,depth=0;value!==null&&typeof value==="object"&&depth<4;value=(value as{cause?:unknown}).cause,depth++)if(["EMFILE","ENFILE","EAGAIN","EBUSY","EINTR","EIO","ENOMEM","ETIMEDOUT"].includes(String((value as{code?:unknown}).code)))return true;
 return false;
}
async function installedMarkV1(root:string,from:string,candidate:string,actual:string,specifier:string,versions:Map<string,string>,signal:AbortSignal):Promise<string|undefined>{
 const name=closurePackageNameV1(specifier),directory=await installedDirectoryV1(root,from,candidate,actual,name,signal);
 if(directory===undefined)return undefined;
 let version=versions.get(directory);if(version===undefined){const manifest=join(directory,"package.json"),facts=await lstat(manifest);signal.throwIfAborted();if(!facts.isFile()||facts.size>1_048_576)throw refuseCachingV1("invalid","bootstrap.bounded-installed-package-manifest-required",{directory:String(directory)});const value:unknown=JSON.parse(Buffer.from(await readFile(manifest)).toString("utf8"));signal.throwIfAborted();version=value!==null&&typeof value==="object"&&typeof (value as {version?:unknown}).version==="string"?(value as {version:string}).version:"unversioned";versions.set(directory,version);}
 return closureTargetSchemesV1.installed+name+"@"+version;
}
/** 💾️ Remembers a finished capture together with the filesystem facts it depended on, so that the next process proves it instead of repeating it; a memo that cannot be written costs only that next capture. */
    async function rememberCapturedV1(root:string,entry:string,installed:boolean,file:string,result:NxAuthorizerSourcesV1,marks:ReadonlyMap<string,string>,observations:readonly NxAuthorizerObservationV1[],shapes:ReadonlyMap<string,string>):Promise<void>{
     const directories=capturedStructures.get(result)?.directories;
     if(!directories)return;
     const imports=nxAuthorizerImportProjectionV1(root,requireCapturedBytesV1(result),result.manifest.resolutions,capturedInstalled.get(result));
     capturedImports.set(result,imports);
     await writeNxAuthorizerMemoV1(file,{version:1,installed,implementation:nxAuthorizerMemoImplementationV1(),root,entry,directories,observations,manifest:result.manifest,marks:Object.fromEntries([...marks].sort(([left],[right])=>compare(left,right))),imports:Object.fromEntries(imports),shapes:Object.fromEntries([...shapes].sort(([left],[right])=>compare(left,right)))});
    }
    /** 🧬️ The import shape of one file: everything its bytes contribute to the closure (the literal import sites and the relative JSON paths it names), so a file whose bytes changed but whose shape did not leaves every other fact of the capture as it was. */
    function fileShapeV1(path:string,bytes:Uint8Array,installed:boolean,jsx?:CapturedJsxCompilerV1):string{
     if(path===nxAuthorizerGraphRosterPathV1)return hash(JSON.stringify(["graph-roster",nxAuthorizerGraphCompanionsV1(bytes)]));
     if(extname(path)===".json"||runtimeDataCompanionPathsV1.has(path))return hash("data");
     const source=sourceText(bytes).replace(/^#![^\r\n]*/u,"");
     return hash(JSON.stringify([scannedImportRowsV1(path,source,installed,jsx),[...source.matchAll(/(["'\x60])(\.{1,2}\/[^"'\x60\\\r\n$]+\.json)\1/gu)].map(row=>row[2])]));
    }
    /** 📦️ Proves every package resolution a memo recorded against the present installation. */
    async function packagesHoldV1(root:string,memo:{marks:Readonly<Record<string,string>>;observations:readonly NxAuthorizerObservationV1[]},signal:AbortSignal,installed:boolean,jsx:()=>CapturedJsxCompilerV1):Promise<boolean>{
     const compiler=installed?memo.marks[SOURCE_CLOSURE_TSX_COMPILER_V1]:undefined;
     if(compiler!==undefined)try{if(jsx().marker!==compiler)return false;}catch{signal.throwIfAborted();return false;}
     const versions=new Map<string,string>();
     for(const row of memo.observations){
      if(row.kind!=="package")continue;
      let candidate:string|null=null,mark:string|null=null;
      try{
       const located=await runtimeResolveV1(row.specifier,join(root,row.from));signal.throwIfAborted();
       const actual=await realpath(located),physicalRoot=await realpath(root);signal.throwIfAborted();
       candidate=relative(physicalRoot,actual).replaceAll("\\","/");
       if(installed)mark=await installedMarkV1(root,row.from,candidate,actual,row.specifier,versions,signal)??null;
      }catch(error){signal.throwIfAborted();if(row.candidate===null)continue;return false;}
      if(row.candidate===null||candidate!==row.candidate||mark!==row.mark)return false;
     }
     return true;
    }
    /** 🏁️ Turns a proven memo and its file bytes into the capture it remembers. */
    function servedFromMemoV1(memo:Awaited<ReturnType<typeof readNxAuthorizerMemoV1>>&{},contents:ReadonlyMap<string,Uint8Array>,installed:boolean):NxAuthorizerSourcesV1{
     const manifest:NxAuthorizerSourceManifestV1=Object.freeze({version:1,mode:"release",entry:memo.manifest.entry,resolutions:Object.freeze(memo.manifest.resolutions.map(row=>Object.freeze({specifier:row.specifier,path:row.path}))),sources:Object.freeze(memo.manifest.sources.map(row=>Object.freeze({path:row.path,sha256:row.sha256})))});
     const result=Object.freeze({manifest,digest:hash(JSON.stringify(manifest)+"\n"+(memo.marks[SOURCE_CLOSURE_TSX_COMPILER_V1]??""))});
     capturedBytes.set(result,contents);
     capturedStructures.set(result,Object.freeze({directories:Object.freeze([...memo.directories]),observations:Object.freeze([...memo.observations])}));
     if(installed)capturedInstalled.set(result,Object.freeze({installed:Object.freeze({...memo.marks}),roots:computedRootsOfV1(memo.manifest.entry)}));
     capturedImports.set(result,new Map(Object.entries(memo.imports).map(([path,map])=>[path,Object.freeze({...map})] as const)));
     capturedStructures.set(result,Object.freeze({directories:memo.directories,observations:memo.observations}));
     return result;
    }
    /** ♻️ Serves a capture from its memo when the present tree proves every fact the memo rests on: file digests, ancestor identities, remembered absences and listings and each package resolution; otherwise nothing. */
    async function replayCapturedV1(workspace:string,entry:string,signal:AbortSignal,installed:boolean,file:string,jsx:()=>CapturedJsxCompilerV1):Promise<NxAuthorizerSourcesV1|undefined>{
     const root=resolve(workspace),memo=await readNxAuthorizerMemoV1(file);
     if(!memo||memo.entry!==entry||memo.root!==root||memo.installed!==installed)return undefined;
     const contents=await replayNxAuthorizerMemoV1(root,memo,signal);
     if(!contents||!await packagesHoldV1(root,memo,signal,installed,jsx))return undefined;
     return servedFromMemoV1(memo,contents,installed);
    }
    /** 🩹️ Serves a capture whose memo still holds except for the bytes of a few files, when each of those files keeps its import shape: only they are re-read and re-scanned, the memo is rewritten with their new digests, and a file whose shape moved (or vanished) sends the caller to a full walk. */
    async function replayCapturedPartialV1(workspace:string,entry:string,signal:AbortSignal,installed:boolean,file:string,jsx:()=>CapturedJsxCompilerV1,report?:(text:string)=>void):Promise<NxAuthorizerSourcesV1|undefined>{
     const root=resolve(workspace),memo=await readNxAuthorizerMemoV1(file);
     if(!memo||memo.entry!==entry||memo.root!==root||memo.installed!==installed)return undefined;
     const partial=await replayNxAuthorizerMemoPartialV1(root,memo,signal);
     if(!partial||!partial.changed.length||partial.changed.length>authorizerSchema.$defs.SourceReadAhead.const.maximumChangedFiles){if(partial)report?.("memo cannot be repaired: "+partial.changed.length+" changed file(s)");return undefined;}
     if(!await packagesHoldV1(root,memo,signal,installed,jsx)){report?.("memo cannot be repaired: a package resolution moved");return undefined;}
     const contents=new Map(partial.contents),digests=new Map<string,string>();let retained=0;for(const bytes of contents.values())retained+=bytes.byteLength;
     for(const path of partial.changed){
      let bytes:Uint8Array;try{const policy=closureSchema.definitions.Policy.const;bytes=await readNxAuthorizerSourceV1(root,path,signal,undefined,Math.min(policy.maximumFileBytes,policy.maximumSourceBytes-retained));}catch(error){signal.throwIfAborted();report?.("memo cannot be repaired: "+path+" cannot be read");return undefined;}
      let shape:string;try{shape=fileShapeV1(path,bytes,installed,installed&&jsxSourceV1(path)?jsx():undefined);}catch{report?.("memo cannot be repaired: "+path+" does not parse");return undefined;}if(shape!==(memo.shapes?.[path]??hash("data"))||memo.shapes?.[path]===undefined&&!(extname(path)===".json"||runtimeDataCompanionPathsV1.has(path))){report?.("memo cannot be repaired: the imports of "+path+" changed");return undefined;}
      contents.set(path,bytes);digests.set(path,hash(bytes));retained+=bytes.byteLength;
     }
     const updated={...memo,manifest:{...memo.manifest,sources:memo.manifest.sources.map(row=>digests.has(row.path)?{path:row.path,sha256:digests.get(row.path)!}:row)}};
     report?.("memo held except "+partial.changed.length+" changed file(s) with unchanged imports, re-read only those");
     await writeNxAuthorizerMemoV1(file,updated);
     return servedFromMemoV1(updated,contents,installed);
    }
    /** 📊️ Reports metadata only; this value cannot authorize a compiler image or loader. */
export interface NxAuthorizerCensusV1{readonly kind:"source-census";readonly version:1;readonly entry:string;readonly files:number;readonly sourceBytes:number;readonly snapshotBytes:number;readonly sources:readonly {readonly path:string;readonly bytes:number;readonly origin:string;readonly importer:string|null}[]}
/** 📏️ Bounds diagnostic work independently from admission. */
export function nxAuthorizerCensusCapacityV1(files:number,sourceBytes:number):boolean{const policy=authorizerSchema.$defs.SourceCensusPolicy.const;return Number.isSafeInteger(files)&&files>=0&&files<=policy.maximumFiles&&Number.isSafeInteger(sourceBytes)&&sourceBytes>=0&&sourceBytes<=policy.maximumSourceBytes;}
/** 🗣️ Words one refused source closure in both languages: the bound that stopped it, the import chain that reached the file and what to change; the English sentence keeps the wording the logs are searched for. */
export function nxAuthorizerCapacityTextV1(row:Readonly<{files:number;bytes:number;path:string;chain:readonly string[]}>):string{const policy=closureSchema.definitions.Policy.const,texts=authorizerSchema.$defs.SourceCapacityTexts.const,fields:Record<string,string|number>={files:row.files,maximumFiles:policy.maximumFiles,bytes:row.bytes,maximumBytes:policy.maximumSourceBytes,path:row.path,chain:row.chain.join(" <- ")},fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_all,name:string)=>String(fields[name]));return fill(texts.en)+" | "+fill(texts.de);}
/** 📏️ Measures a bounded source closure without issuing capture authority. */
export async function censusNxAuthorizerSourcesV1(workspace:string,entry:string,signal:AbortSignal,options:Readonly<{installed?:boolean;progress?:(files:number,phase:"capture"|"projection")=>void}>={}):Promise<NxAuthorizerCensusV1>{return await traverseNxAuthorizerSourcesV1(workspace,entry,signal,options.installed===undefined?{}:{installed:options.installed},options.progress??(()=>{})) as NxAuthorizerCensusV1;}
/** 📥️ Captures the exact authorizer image within the admission policy. */
export async function captureNxAuthorizerSourcesV1(workspace:string,entry:string,signal:AbortSignal,options:NxAuthorizerCaptureOptionsV1={}):Promise<NxAuthorizerSourcesV1>{return await traverseNxAuthorizerSourcesV1(workspace,entry,signal,options) as NxAuthorizerSourcesV1;}
const membershipRetryV1=authorizerSchema.$defs.SourceMembershipRetry.const;
/** 🌊️ Whether a failure is the live tree moving under a capture (a path vanished, was replaced or changed between listing and reading) rather than a fact about the sources. */
export function membershipChangeV1(error:unknown):boolean{if(typeof error!=="object"||error===null)return false;const row=error as{code?:unknown;key?:unknown;message?:unknown};return row.code==="ENOENT"||row.code==="ENOTDIR"||row.key==="tools.authorizer-ancestry-changed"||row.message==="Authorizer source changed during capture"||row.message==="Authorizer DATA directory changed"||(typeof row.message==="string"&&row.message.includes("original-authorizer-descriptor-required"));}
async function traverseNxAuthorizerSourcesV1(workspace:string,entry:string,signal:AbortSignal,options:NxAuthorizerCaptureOptionsV1,progress?:((files:number,phase:"capture"|"projection")=>void)):Promise<NxAuthorizerSourcesV1|NxAuthorizerCensusV1>{
 let attempted=0;
 const siteFile=options.memo===undefined?undefined:join(dirname(options.memo.file),siteStoreV1.file);
 if(siteFile!==undefined)await loadSiteRowsV1(siteFile);
 try{return await retryOnConcurrentEditV1("read",async attempt=>{attempted=attempt;try{const torn=options.proven===undefined?undefined:tornStateV1();for(let round=0;;round++){try{return await walkNxAuthorizerSourcesV1(workspace,entry,signal,options,progress,attempt,torn);}catch(error){const restart=(error as {tornRestart?:{path:string;cause:unknown}}|null)?.tornRestart;if(restart===undefined)throw error;if(round+1>=tornContract.rounds)throw restart.cause;options.report?.("torn import of "+restart.path+", walking the tool closure again around it / zerrissener Import von "+restart.path+", der Werkzeugabschluss wird darum herum erneut durchlaufen");}}}catch(error){signal.throwIfAborted();if(!membershipChangeV1(error))throw error;const fault=snapshotFaultOfV1(process.env,(error as {path?:string}).path??entry);if(fault!==undefined)throw new SnapshotFaultErrorV1(fault);throw Object.assign(concurrentEditV1("vanished",(error as {path?:string}).path??entry,String((error as Error)?.message??error)),{membership:error});}},{signal,retryable:()=>attempted<membershipRetryV1.attempts,onRetry:event=>options.report?.("sources moved while they were read, walking the tool closure again ("+event.attempt+" of "+membershipRetryV1.attempts+") / Quellen änderten sich beim Lesen, der Werkzeugabschluss wird erneut durchlaufen ("+event.attempt+" von "+membershipRetryV1.attempts+")")});}
 catch(error){const held=error as {membership?:unknown;cause?:{membership?:unknown}};throw held.membership??held.cause?.membership??error;}
 finally{if(siteFile!==undefined){options.report?.(siteStoreV1.report.replaceAll("{hits}",String(siteStats.hits)).replaceAll("{misses}",String(siteStats.misses)));await saveSiteRowsV1(siteFile);}}
}
async function walkNxAuthorizerSourcesV1(workspace:string,entry:string,signal:AbortSignal,options:NxAuthorizerCaptureOptionsV1,progress:((files:number,phase:"capture"|"projection")=>void)|undefined,attempt:number,torn?:TornStateV1):Promise<NxAuthorizerSourcesV1|NxAuthorizerCensusV1>{
 const root=resolve(workspace),installed=options.installed===true;
 let compiler:CapturedJsxCompilerV1|undefined;
 const jsx=()=>compiler??=captureJsxCompilerV1(root);
 if(options.workspaceSources&&options.memo)throw refuseCachingV1("invalid","bootstrap.workspace-source-admission-cannot-use-an-ordinary");
 const remembered=options.memo!==undefined&&options.roots===undefined&&!tornActiveV1(torn)?await replayCapturedV1(workspace,entry,signal,installed,options.memo.file,jsx):undefined;
 const incremental=remembered===undefined&&!options.catalogueData&&options.memo!==undefined&&options.roots===undefined&&!tornActiveV1(torn)?await replayCapturedPartialV1(workspace,entry,signal,installed,options.memo.file,jsx,options.report):undefined;
 if(remembered??incremental){const result=(remembered??incremental)!;if(options.catalogueData)catalogueCaptures.set(result,options.catalogueData);options.memo!.served?.("memo");return result;}
 if(options.memo!==undefined&&options.roots===undefined)options.report?.("memo absent or stale, walking the tool closure");
 const held=new Map<string,Uint8Array>(),holes:TornHoleV1[]=[],shapes=new Map<string,string>(),roots=options.roots??computedRootsOfV1(entry),files=new Map<string,string>(),contents=new Map<string,Uint8Array>(),pending=[entry],resolutions=new Map<string,string>(),marks=new Map<string,string>(),versions=new Map<string,string>(),observed:NxAuthorizerObservationV1[]=[],ancestry=createNxAuthorizerAncestryV1(),discovery:RuntimeDataDiscoveryV1={directories:new Set(),results:new Set(),observed,ancestry,...options.probe?{probe:(kind:"entry",path:string)=>options.probe!(kind,path,attempt)}:{},entries:0,bytes:0};let total=0;
 const origins=new Map<string,{kind:string;importer:string|null;specifier?:string}>([[entry,{kind:"entry",importer:null}]]),incoming=new Map<string,{from:string;dynamic:boolean}[]>(),misses:{path:string;specifier:string;dynamic:boolean;error:Error}[]=[];
 const rememberOrigin=(target:string,origin:{kind:string;importer:string|null;specifier?:string})=>{if(!origins.has(target))origins.set(target,origin);};
 const edge=(child:string,from:string,dynamic:boolean)=>{const rows=incoming.get(child);if(rows)rows.push({from,dynamic});else incoming.set(child,[{from,dynamic}]);};
 const window=authorizerSchema.$defs.SourceReadAhead.const.concurrency,reading=new Map<string,Promise<Uint8Array>>(),slots={free:window,queue:[] as (()=>void)[]},ahead=(path:string):Promise<Uint8Array>=>{let row=reading.get(path);if(!row){row=(async()=>{if(slots.free<=0)await new Promise<void>(go=>slots.queue.push(go));else slots.free--;try{if(torn?.excluded.has(path))throw Object.assign(Error("ENOENT: "+path+" is left out of the closure"),{code:"ENOENT",path});await options.probe?.("read",path,attempt);return await readNxAuthorizerSourceV1(root,path,signal,ancestry);}finally{const next=slots.queue.shift();if(next)next();else slots.free++;}})();row.catch(()=>undefined);reading.set(path,row);}return row;};
 const prefetch=(path:string)=>{if(reading.size<window&&!files.has(path))ahead(path);};
 const capture=async(path:string)=>{if(contents.has(path))return contents.get(path)!;let bytes:Uint8Array;try{bytes=await ahead(path);reading.delete(path);}catch(error){const detail=error as NodeJS.ErrnoException;reading.delete(path);if(torn!==undefined&&options.proven!==undefined&&(detail?.code==="ENOENT"||detail?.code==="ENOTDIR")){const importer=origins.get(path)?.importer??null,decision=tornMissV1(torn,{path,importer},target=>options.proven!(target)!==undefined);if(decision==="proven"){holes.push(Object.freeze({path,importer,reason:"proven-bytes-for-absent-file"as const}));bytes=new Uint8Array(options.proven(path)!);files.set(path,hash(bytes));contents.set(path,bytes);total+=bytes.byteLength;return bytes;}if(decision==="restart")throw Object.assign(Error("torn import restart"),{tornRestart:{path,cause:error}});}if(typeof error==="object"&&error!==null){const descriptors=Object.getOwnPropertyDescriptors(error);delete descriptors.cause;delete descriptors.lineage;const failure=Object.create(Object.getPrototypeOf(error),descriptors);Object.defineProperties(failure,{cause:{value:error},lineage:{value:Object.freeze({root,entry,installed,operation:"required-source-read",request:path,origin:origins.get(path)??null,code:detail?.code??null,failedPath:detail?.path??null})}});throw failure;}throw error;}signal.throwIfAborted();files.set(path,hash(bytes));contents.set(path,bytes);total+=bytes.byteLength;if(files.size%authorizerSchema.$defs.SourceReadAhead.const.reportFiles===0)options.report?.("walked "+files.size+" files, now "+path);if(progress&&!nxAuthorizerCensusCapacityV1(files.size,total))throw refuseCachingV1("invalid","bootstrap.authorizer-source-census-capacity-exceeded");if(progress&&files.size%authorizerSchema.$defs.SourceCensusPolicy.const.progressFiles===0){progress(files.size,"capture");signal.throwIfAborted();}if(!progress&&!buildSourceCapacityV1(files.size,total)){const policy=authorizerSchema.$defs.SourceCapacityDiagnostic.properties,chain:string[]=[];for(let at:string|undefined=path;at!==undefined&&!chain.includes(at)&&chain.length<policy.chain.maxItems;at=origins.get(at)?.importer??undefined)chain.push(at);const largest=[...contents].map(([path,bytes])=>Object.freeze({path,bytes:bytes.byteLength})).sort((left,right)=>right.bytes-left.bytes||compare(left.path,right.path)).slice(0,policy.largest.maxItems);const failure=Object.assign(Error(nxAuthorizerCapacityTextV1({files:files.size,bytes:total,path,chain})),{diagnostic:Object.freeze({version:1,path,origin:origins.get(path)?.kind??"unknown",chain:Object.freeze(chain),files:files.size,bytes:total,largest:Object.freeze(largest)})});Object.defineProperty(failure,"sourceCensus",{value:Object.freeze([...contents].slice(0,maximumSourceFiles+1).map(([path,bytes])=>Object.freeze({path,bytes:bytes.byteLength,origin:origins.get(path)?.kind??"unknown",importer:origins.get(path)?.importer??null}))),enumerable:false});throw failure;}return bytes;};
 let workspaceIndex:ReturnType<typeof nxAuthorizerWorkspaceIndexV1>|undefined;
 const workspaceSource=async(specifier:string,force=false):Promise<string|undefined>=>{if(!options.workspaceSources&&!force)return undefined;if(!workspaceIndex){const bytes=await capture("package.json");for(const manifest of nxAuthorizerWorkspaceManifestsV1(bytes)){rememberOrigin(manifest,{kind:"workspace-manifest",importer:null});await capture(manifest);}workspaceIndex=nxAuthorizerWorkspaceIndexV1(contents);}const name=closurePackageNameV1(specifier);return workspaceIndex.has(name)?resolveNxAuthorizerWorkspaceV1(workspaceIndex,specifier):undefined;};
 const drain=async()=>{
 while(pending.length){signal.throwIfAborted();const path=pending.pop()!;if(files.has(path))continue;let bytes=await capture(path);signal.throwIfAborted();
  const ownerCompiler=installed&&jsxSourceV1(path)?jsx():undefined;
  if(ownerCompiler)marks.set(SOURCE_CLOSURE_TSX_COMPILER_V1,ownerCompiler.marker);
  if(torn?.forced.has(path)&&options.proven?.(path)!==undefined){held.set(path,bytes);bytes=new Uint8Array(options.proven(path)!);contents.set(path,bytes);files.set(path,hash(bytes));}
  else if(options.proven!==undefined&&extname(path)!==".json"&&!runtimeDataCompanionPathsV1.has(path)&&path!==nxAuthorizerGraphRosterPathV1){try{scannedImportRowsV1(path,sourceText(bytes).replace(/^#![^\r\n]*/u,""),installed,ownerCompiler);}catch(error){const earlier=options.proven(path);if(earlier===undefined||typeof error!=="object"||error===null||!("sourceLoader"in error))throw error;held.set(path,bytes);bytes=new Uint8Array(earlier);contents.set(path,bytes);files.set(path,hash(bytes));}}
  shapes.set(path,fileShapeV1(path,bytes,installed,ownerCompiler));
  for(const companion of [...companionsOfV1(entry,path),...(options.roots?.get(path)??[])]){sourcePath(root,companion);rememberOrigin(companion,{kind:"declared-companion",importer:path});pending.push(companion);prefetch(companion);}
  if(extname(path)===".json"){JSON.parse(sourceText(bytes));continue;}
  if(runtimeDataCompanionPathsV1.has(path))continue;
  const source=sourceText(bytes).replace(/^#![^\r\n]*/u,"");
  for(const companion of await runtimeDataDiscoveryV1(root,path,source,signal,discovery)){rememberOrigin(companion,{kind:"discovered-data",importer:path});pending.push(companion);prefetch(companion);}
  for(const row of scannedImportRowsV1(path,source,installed,ownerCompiler)){
   const specifier=row.path,kind=closureSpecifierKindV1(specifier);
   if(kind==="builtin"||installed&&(kind==="absolute"||kind==="scheme")||!installed&&external.has(specifier))continue;
   let child:string;
   if(kind==="relative"){child=relative(root,resolve(dirname(join(root,path)),specifier)).replaceAll("\\","/");if(row.lenient){const present=await nxAuthorizerKindOfV1(sourcePath(root,child),async()=>{try{const facts=await lstat(sourcePath(root,child));return facts.isDirectory()?"directory":facts.isFile()?"file":"other";}catch(error){signal.throwIfAborted();return"absent";}});signal.throwIfAborted();if(present==="absent"){observed.push({kind:"absent",path:child});continue;}}}
   else{const earlier=resolutions.get(specifier);if(earlier!==undefined)child=earlier;else if(marks.has(specifier))continue;else{
    const owned=await workspaceSource(specifier);if(owned!==undefined){child=owned;resolutions.set(specifier,child);sourcePath(root,child);if(!viaV1.has(child))viaV1.set(child,path);rememberOrigin(child,{kind:"import",importer:path,specifier});edge(child,path,row.dynamic);pending.push(child);prefetch(child);continue;}
    try{rememberOrigin("package.json",{kind:"workspace-manifest",importer:path,specifier});const rootBytes=await capture("package.json"),located=await runtimeResolveV1(specifier,dirname(join(root,path)));signal.throwIfAborted();const actual=await realpath(located),physicalRoot=await realpath(root);signal.throwIfAborted();const candidate=relative(physicalRoot,actual).replaceAll("\\","/");
     const mark=installed?await installedMarkV1(root,dirname(path),candidate,actual,specifier,versions,signal):undefined;
     if(mark!==undefined){marks.set(specifier,mark);observed.push({kind:"package",specifier,from:dirname(path),candidate,mark});continue;}
     sourcePath(root,candidate);const manifest=nxAuthorizerWorkspaceCandidateV1(rootBytes,candidate);rememberOrigin(manifest,{kind:"workspace-manifest",importer:path,specifier});await capture(manifest);signal.throwIfAborted();child=resolveNxAuthorizerWorkspaceV1(nxAuthorizerWorkspaceIndexV1(contents),specifier);if(child!==candidate)throw refuseCachingV1("invalid","bootstrap.located-package-differs-from-its-captured-exact");resolutions.set(specifier,child);observed.push({kind:"package",specifier,from:dirname(path),candidate:child,mark:null});
    }catch(error){signal.throwIfAborted();if((error as {tornRestart?:unknown}|null)?.tornRestart!==undefined)throw error;if(row.lenient){observed.push({kind:"package",specifier,from:dirname(path),candidate:null,mark:null});continue;}if(torn!==undefined&&closureSpecifierKindV1(specifier)==="package"){const owned=await workspaceSource(specifier,true).catch(()=>undefined);if(owned!==undefined){holes.push(Object.freeze({path:specifier,importer:path,reason:"workspace-source-for-dangling-link"as const}));child=owned;resolutions.set(specifier,child);sourcePath(root,child);if(!viaV1.has(child))viaV1.set(child,path);rememberOrigin(child,{kind:"import",importer:path,specifier});edge(child,path,row.dynamic);pending.push(child);prefetch(child);continue;}}const refusal=error instanceof Error?new Error(error.message+" (importer chain "+viaChainV1(viaV1,path)+", specifier "+specifier+")",{cause:error}):error;if(nxAuthorizerTransientResolutionV1(error))throw error;if(installed&&refusal instanceof Error&&closureSpecifierKindV1(specifier)==="package"){misses.push({path,specifier,dynamic:row.dynamic,error:refusal});observed.push({kind:"package",specifier,from:dirname(path),candidate:null,mark:null});continue;}throw refusal;}
   }}
   sourcePath(root,child);if(!viaV1.has(child))viaV1.set(child,path);rememberOrigin(child,{kind:"import",importer:path,specifier});edge(child,path,row.dynamic);pending.push(child);prefetch(child);
  }
 }
 };
 await drain();
 const dataOnly=new Set<string>();
 const roster=contents.get(nxAuthorizerGraphRosterPathV1),graph=roster&&nxAuthorizerGraphCompanionsV1(roster),graphAuthority=graph?.authority;
 if(graph&&graphAuthority!==undefined&&files.has(graphAuthority)){
  for(const path of graph.companions){
   signal.throwIfAborted();
   sourcePath(root,path);
   if(files.has(path))continue;
   rememberOrigin(path,{kind:"declared-companion",importer:graphAuthority});
   if(installed){await capture(path);dataOnly.add(path);shapes.set(path,hash("data"));}
   else{pending.push(path);prefetch(path);}
  }
  await drain();
 }
 if(misses.length){
  const eager=new Set<string>(),later=new Map<string,string[]>();
  for(const[child,rows]of incoming)for(const row of rows)if(!row.dynamic)(later.get(row.from)??later.set(row.from,[]).get(row.from)!).push(child);
  const stack=[entry];
  while(stack.length){const path=stack.pop()!;if(eager.has(path))continue;eager.add(path);stack.push(...later.get(path)??[]);}
  const fatal=misses.find(row=>!row.dynamic&&eager.has(row.path));if(fatal)throw fatal.error;
  for(const row of misses)if(!marks.has(row.specifier))marks.set(row.specifier,closureTargetSchemesV1.installed+closurePackageNameV1(row.specifier)+"@"+closureAbsentVersionV1);
 }
 let dataAdmitted=false;
 if(installed&&options.catalogueData){
  const area=new Map<string,Uint8Array>(),missing=new Set<string>();
  const policy=closureSchema.definitions.Policy.const;
  let bytes=0;
  try{
   const read=async(path:string)=>{
    signal.throwIfAborted();
    const seen=contents.get(path)??area.get(path);
    if(seen)return seen;
    const value=await readNxAuthorizerSourceV1(root,path,signal,ancestry);
    bytes+=value.byteLength;
    if(area.size+files.size>=policy.maximumFiles||!buildSourceCapacityV1(area.size+files.size+1,total+bytes))
     throw refuseCachingV1("invalid","bootstrap.catalogue-source-data-exceeds-admitted-extent");
    area.set(path,value);
    return value;
   };
   const exists=async(path:string)=>{
    signal.throwIfAborted();
    if(contents.has(path)||area.has(path))return true;
    if(missing.has(path))return false;
    const target=sourcePath(root,path);
    try{
     const kind=await nxAuthorizerKindOfV1(target,async()=>{try{const facts=await lstat(target);return facts.isFile()?"file":facts.isDirectory()?"directory":"other";}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;return"absent";}});
     if(kind==="file")return true;
     if(kind==="directory")return false;
     if(kind==="absent"){missing.add(path);return false;}
     throw refuseCachingV1("invalid","bootstrap.catalogue-source-candidate-is-not-ordinary");
    }catch(error){
     if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;
     missing.add(path);
     return false;
    }
   };
   await options.catalogueData(root,{exists,read});
   signal.throwIfAborted();
   for(const [path,value]of area){
    dataOnly.add(path);
    origins.set(path,{kind:"catalogue-data",importer:entry});
    files.set(path,hash(value));contents.set(path,value);shapes.set(path,hash("data"));
   }
   for(const path of missing)observed.push({kind:"absent",path});
   total+=bytes;
   dataAdmitted=true;
   options.report?.("admitted " + area.size + " catalogue DATA files (" + bytes + " bytes)");
  }catch{signal.throwIfAborted();}
 }
 await verifyNxAuthorizerAncestryV1(ancestry,signal);
 if(progress){
  progress(files.size,"projection");signal.throwIfAborted();const sorted=[...files].sort(([left],[right])=>compare(left,right)),resolutionRows=[...resolutions].sort(([left],[right])=>compare(left,right)).map(([specifier,path])=>({specifier,path})),derived=installed?{installed:Object.fromEntries([...marks].sort(([left],[right])=>compare(left,right))),roots,dataOnly,jsx:compiler}:undefined,imports=new Map<string,Readonly<Record<string,string>>>(),batch=authorizerSchema.$defs.SourceCensusPolicy.const.progressFiles;
  for(let offset=0;offset<sorted.length;offset+=batch){await new Promise<void>(done=>setTimeout(done,0));signal.throwIfAborted();const selected=new Map(sorted.slice(offset,offset+batch).map(([path])=>[path,contents.get(path)!] as const));for(const[path,map]of nxAuthorizerImportProjectionV1(root,selected,resolutionRows,derived,()=>signal.throwIfAborted(),contents))imports.set(path,map);progress(files.size,"projection");signal.throwIfAborted();}
  let snapshotBytes=Buffer.byteLength(JSON.stringify({version:1,root,entry,files:[]}));
  const sources=sorted.map(([path,sha256],index)=>{signal.throwIfAborted();const bytes=contents.get(path)!;snapshotBytes+=buildSourceSnapshotRowBytesV1({path,sha256,imports:imports.get(path)!},bytes.byteLength)+(index?1:0);const origin=origins.get(path);return Object.freeze({path,bytes:bytes.byteLength,origin:origin?.kind??"unknown",importer:origin?.importer??null});});
  progress(files.size,"projection");signal.throwIfAborted();return Object.freeze({kind:"source-census" as const,version:1 as const,entry,files:files.size,sourceBytes:total,snapshotBytes,sources:Object.freeze(sources)});
 }
 const manifest:NxAuthorizerSourceManifestV1=Object.freeze({version:1,mode:"release",entry,resolutions:Object.freeze([...resolutions].sort(([left],[right])=>compare(left,right)).map(([specifier,path])=>Object.freeze({specifier,path}))),sources:Object.freeze([...files].sort(([left],[right])=>compare(left,right)).map(([path,sha256])=>Object.freeze({path,sha256})))});
 const result=Object.freeze({manifest,digest:hash(JSON.stringify(manifest)+"\n"+(compiler?.marker??""))});capturedBytes.set(result,contents);if(held.size>0)capturedHeld.set(result,held);const holed=Object.freeze([...holes,...(torn?tornHolesV1(torn):[])]);if(holed.length>0)capturedHoles.set(result,holed);if(installed)capturedInstalled.set(result,Object.freeze({installed:Object.freeze(Object.fromEntries([...marks].sort(([left],[right])=>compare(left,right)))),roots,dataOnly,jsx:compiler}));
 if(dataAdmitted)catalogueCaptures.set(result,options.catalogueData as NxAuthorizerCatalogueCollectorV1);
 {const directories=await nxAuthorizerMemoDirectoriesV1(root,manifest.sources.map(row=>row.path));if(directories)capturedStructures.set(result,Object.freeze({directories,observations:Object.freeze([...observed])}));}
 if(held.size===0&&holed.length===0&&options.memo!==undefined&&options.roots===undefined&&(!options.catalogueData||dataAdmitted)){options.memo.served?.("capture");await rememberCapturedV1(root,entry,installed,options.memo.file,result,marks,observed,shapes);}
 return result;
}
/** 🕸️ Resolves only executable compiler imports against the same privately captured byte census; with installed markers it also resolves third-party packages and computed-site roots. */
export function nxAuthorizerImportProjectionV1(workspace:string,bytes:ReadonlyMap<string,Uint8Array>,resolutions:readonly NxAuthorizerResolutionV1[],derived?:DerivedImportsV1,check:()=>void=()=>{},available:ReadonlyMap<string,Uint8Array>=bytes):ReadonlyMap<string,Readonly<Record<string,string>>>{
 const root=resolve(workspace),packages=new Map(resolutions.map(row=>[row.specifier,row.path])),result=new Map<string,Readonly<Record<string,string>>>();
 for(const[path,value]of bytes){check();const imports:Record<string,string>={};if(derived?.dataOnly?.has(path)){result.set(path,Object.freeze(imports));continue;}if(extname(path)!==".json"&&!runtimeDataCompanionPathsV1.has(path)){const text=sourceText(value).replace(/^#![^\r\n]*/u,"");
  const jsx=jsxSourceV1(path)?derived?.jsx:undefined;if(jsx)imports[SOURCE_CLOSURE_TSX_COMPILER_V1]=jsx.marker;
   for(const row of scannedImportRowsV1(path,text,derived!==undefined,jsx)){check();const specifier=row.path,kind=closureSpecifierKindV1(specifier);if(kind==="builtin"||derived!==undefined&&(kind==="absolute"||kind==="scheme")||derived===undefined&&external.has(specifier))continue;const target=kind==="relative"?relative(root,resolve(dirname(join(root,path)),specifier)).replaceAll("\\","/"):packages.get(specifier)??derived?.installed[specifier];if(!target||!target.startsWith(closureTargetSchemesV1.installed)&&!available.has(target)){if(row.lenient&&derived!==undefined)continue;throw refuseCachingV1("invalid","bootstrap.complete-immutable-compiler-import-required",{specifier:String(specifier)});}if(!target.startsWith(closureTargetSchemesV1.installed))sourcePath(root,target);imports[specifier]=target;}
  if(derived!==undefined)for(const target of derived.roots.get(path)??[])if(available.has(target)){sourcePath(root,target);imports[closureTargetSchemesV1.root+target]=target;}}
  result.set(path,Object.freeze(imports));}
 return result;}
/** 🕳️ The torn spots of the live tree the capture went around (a missing import target read from its proven bytes, an importer held at its proven bytes or left out, a dangling package link answered by the workspace source); empty when the tree was intact. */
export function nxAuthorizerCapturedHolesV1(source:NxAuthorizerSourcesV1):readonly TornHoleV1[]{return capturedHoles.get(source)??[];}
/** 🏞️ The directory identities and filesystem observations proven for this capture; absent when its source ancestry could not be captured.
 * @see ./🧊️memo/🟦️.ts the memo that serves the ordinary capture */
export function nxAuthorizerCapturedStructureV1(source:NxAuthorizerSourcesV1):Readonly<{directories:readonly Readonly<{path:string;dev:string;ino:string}>[];observations:readonly NxAuthorizerObservationV1[]}>|undefined{return capturedStructures.get(source);}

/** 🛟️ The live bytes of the files whose syntax error the capture replaced by their last proven bytes (see `proven`); empty when none was replaced. */
export function nxAuthorizerCapturedHeldV1(source:NxAuthorizerSourcesV1):ReadonlyMap<string,Uint8Array>{return capturedHeld.get(source)??new Map();}
/** 🔗️ Reads import edges only from an actual privately issued compiler capture. */
export function nxAuthorizerCapturedImportsV1(workspace:string,source:NxAuthorizerSourcesV1):ReadonlyMap<string,Readonly<Record<string,string>>>{return capturedImports.get(source)??nxAuthorizerImportProjectionV1(workspace,requireCapturedBytesV1(source),source.manifest.resolutions,capturedInstalled.get(source));}
/** 🔎️ Re-enumerates the actual runtime closure and names the first source whose bytes or membership moved since `original` was captured (the entry when only a failed walk shows it); `undefined` when the closure still holds. */
export async function nxAuthorizerSourcesMovedV1(root:string,original:NxAuthorizerSourcesV1,signal:AbortSignal):Promise<string|undefined>{
 try{
  const live=await captureNxAuthorizerSourcesV1(root,original.manifest.entry,signal,{installed:capturedInstalled.has(original),roots:capturedInstalled.get(original)?.roots,catalogueData:catalogueCaptures.get(original)??false});
  if(live.digest===original.digest)return undefined;
  const before=new Map(original.manifest.sources.map(row=>[row.path,row.sha256])),after=new Map(live.manifest.sources.map(row=>[row.path,row.sha256]));
  for(const[path,sha256]of after)if(before.get(path)!==sha256)return path;
  for(const path of before.keys())if(!after.has(path))return path;
  return original.manifest.entry;
 }catch(error){signal.throwIfAborted();return (error as {path?:string})?.path??original.manifest.entry;}
}
/** ✅️ Re-enumerates the actual runtime closure before publishing compiled authorizers. */
export async function nxAuthorizerSourcesHoldV1(root:string,original:NxAuthorizerSourcesV1,signal:AbortSignal):Promise<boolean>{return await nxAuthorizerSourcesMovedV1(root,original,signal)===undefined;}

const ENTRY_DISPATCH_V1="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/📥️entry/🟦️.ts",ROLE_SITE_V1=/export const ([A-Z][A-Z0-9_]*_ROLE_V1)\s*=\s*"(--semio-role=[a-z-]+)"/gu;
/** 🚪️ Refuses a capture whose closure declares a worker role (an exported `*_ROLE_V1` constant `--semio-role=…`) that the captured command entry does not dispatch: a snapshot could then start a worker of that role that only runs the verb kernel, so the parent would wait for an answer that never comes. A capture without the command entry declares no entry sites and passes.
 * @see ../../../../🏗️build/⌨️command/📥️entry/🟦️.ts the dispatch, ./🧪️tests/🚪️entry-sites/🟦️.ts */
export function requireNxAuthorizerWorkerRolesDispatchedV1(bytes:ReadonlyMap<string,Uint8Array>,environment:Readonly<Record<string,string|undefined>>=process.env):void{
 const entry=bytes.get(ENTRY_DISPATCH_V1);if(entry===undefined)return;
 const dispatch=new TextDecoder().decode(entry),missing:string[]=[];
 for(const[path,value] of bytes){if(!/\.(m?[jt]s)$/u.test(path)||path===ENTRY_DISPATCH_V1)continue;for(const[,name,role] of new TextDecoder().decode(value).matchAll(ROLE_SITE_V1))if(!dispatch.includes(name!))missing.push(`${role} (${path})`);}
 if(!missing.length)return;
 const english=`The captured build implementation declares worker roles its command entry does not dispatch: ${missing.join(", ")}. Dispatch each role in ${ENTRY_DISPATCH_V1}.`,german=`Die erfasste Build-Implementierung deklariert Arbeiterrollen, die ihr Befehlseinstieg nicht verteilt: ${missing.join(", ")}. Jede Rolle in ${ENTRY_DISPATCH_V1} verteilen.`;
 throw Error(environment.SEMIO_LANGUAGE==="de"?`${german}\n${english}`:`${english}\n${german}`);
}

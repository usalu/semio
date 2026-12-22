import{decodeCapturedMetadataV1}from"../../📥️inputs/🔏️revision/📦️metadata/🟨️.mjs";
import{refuseBuildV1}from"../../📖️texts/🟦️.ts";
import{createHash}from"node:crypto";
import{capturedSourceImportDiagnosticV1}from"./🧾️diagnostics/🟦️.ts";
import{closureRefusalMessagesV1,closureRefusalTextV1,closureTargetSchemesV1}from"../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts";
import{constants,readFileSync}from"node:fs";
import{open,lstat}from"node:fs/promises";
import{isBuiltin}from"node:module";
import{dirname,extname,isAbsolute,join,relative,resolve,sep}from"node:path";
import schema from"./🧬️schema/🔣️.json" with { type: "json" };
import{ContentStoreV1,leaseContentsV1,manifestTextV1,pinContentsV1}from"../../🏛️sealed/🌳️state/🟦️.ts";
import{advanceScriptInvocation,checkScriptInvocation,requireIssuedScriptInvocationV1,type ScriptInvocation}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{withMovedClosureReadmittedV1}from"./🛂️readmission/🟦️.ts";
import{findWorkspaceRoot}from"../../../../../../../🔨️modules/🏃️process/🧭️routing/🏠️workspace/🟦️.ts";

/** 🧊️ Bounded original module images and module-owned schemas for immutable execution. */
export interface BuildSourceClosureV1{readonly version:1;readonly root:string;readonly entry:string;readonly files:readonly{readonly path:string;readonly sha256:string;readonly size:number;readonly imports:Readonly<Record<string,string>>}[]}
const closureContentsV1=new WeakMap<BuildSourceClosureV1,ReadonlyMap<string,Uint8Array>>();
/** 🗃️ The bytes a captured closure holds, by sha256: the manifest names a file by its content, the bytes travel beside it (in memory here, in the content store once published).
 * @see ../../🏛️sealed/🌳️state/🟦️.ts */
export const buildSourceClosureContentsV1=(value:BuildSourceClosureV1):ReadonlyMap<string,Uint8Array>|undefined=>closureContentsV1.get(value);
/** 🗃️ Attaches the bytes to a closure so that it can be published. */
export const attachBuildSourceClosureContentsV1=(value:BuildSourceClosureV1,contents:ReadonlyMap<string,Uint8Array>):BuildSourceClosureV1=>{closureContentsV1.set(value,contents);return value;};
const installedTargetPattern=/^installed:(?:@[a-z0-9._-]+\/)?[a-z0-9._-]+@[^\s]{1,64}$/u,installedTargetV1=(target:string)=>target.startsWith(closureTargetSchemesV1.installed)&&installedTargetPattern.test(target);
const policy=schema.definitions.Policy.const,hash=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex"),names=(a:string,b:string)=>Buffer.compare(Buffer.from(a),Buffer.from(b));
function pathIn(root:string,path:string):string{if(!path||isAbsolute(path)||/[:\\\0]/u.test(path)||path.split("/").some(part=>!part||part==="."||part===".."))throw Error("Closed implementation Source path required");const target=join(root,path);if(target.length>256)throw Error("Implementation Source path exceeds 256 characters");return target;}

/** 📍️ Projects an implementation entry and its declared companions into the checkout that supplied the entry. */
export function repositorySourceEntryV1(workspace:string,source:string,companions:readonly string[]=[]):Readonly<{root:string;entry:string;companions:readonly string[]}>{
 const relativeSource=(root:string,path:string)=>{const entry=relative(root,path).split(sep).join("/");return !entry||isAbsolute(entry)||entry===".."||entry.startsWith("../")?undefined:entry;};
 let root=resolve(workspace),entry=relativeSource(root,source);
 if(entry===undefined){
  try{root=findWorkspaceRoot(dirname(source));}catch{throw Error("Declared repository Source entry required");}
  entry=relativeSource(root,source);
  if(entry===undefined)throw Error("Declared repository Source entry required");
 }
 pathIn(root,entry);
 const paths=companions.map(source=>{
  const path=relativeSource(root,source);
  if(path===undefined)throw Error("Source companion is outside the entry checkout");
  pathIn(root,path);
  return path;
 });
 return Object.freeze({root,entry,companions:Object.freeze(paths)});
}

/** 📖️ A captured child reads only its parent's admitted images; a parent re-reads a torn physical file a bounded number of times. */
const selectionRowsV1=new WeakMap<object,ReadonlyMap<string,{path:string;sha256:string}>>();
async function sourceBytes(root:string,path:string,original:ScriptInvocation,selection:unknown=admittedSourcesV1):Promise<Buffer>{
 const admitted=selection as {root:string;sources:readonly{path:string;sha256:string}[]}|undefined,rows=admitted===undefined||admitted===null?undefined:selectionRowsV1.get(admitted)??(selectionRowsV1.set(admitted,new Map(admitted.sources.map(candidate=>[candidate.path,candidate]))),selectionRowsV1.get(admitted)),row=admitted?.root===root?rows?.get(path):undefined;
 if(row){checkScriptInvocation(original);const bytes=Buffer.from(readFileSync(pathIn(root,path))),observedSha256=hash(bytes);if(observedSha256!==row.sha256)throw refuseBuildV1("stale","closure.source-differs",{path,expectedSha256:row.sha256,observedSha256});return bytes;}
 for(let attempt=1;;attempt++){try{return await sourceBytesOnceV1(root,path,original);}catch(error){checkScriptInvocation(original);if(attempt>=3||!/changed during capture|descriptor|shortened/u.test(String((error as Error).message)))throw error;}}
}
async function sourceBytesOnceV1(root:string,path:string,original:ScriptInvocation):Promise<Buffer>{
 checkScriptInvocation(original);const target=pathIn(root,path),parents=[];for(let current=dirname(target);;current=dirname(current)){const facts=await lstat(current,{bigint:true});checkScriptInvocation(original);if(!facts.isDirectory()||facts.isSymbolicLink())throw Error("Implementation Source requires no-follow ancestry");parents.push({path:current,dev:facts.dev,ino:facts.ino});if(current===root)break;if(dirname(current)===current)throw Error("Implementation Source escaped its root");}
 const file=await open(target,constants.O_RDONLY|(constants.O_NOFOLLOW??0));let failed=false;
 try{checkScriptInvocation(original);const before=await file.stat({bigint:true});checkScriptInvocation(original);if(!before.isFile()||before.size>BigInt(policy.maximumFileBytes))throw Error("Bounded regular implementation Source required");const bytes=Buffer.alloc(Number(before.size));for(let offset=0;offset<bytes.length;){checkScriptInvocation(original);const row=await file.read(bytes,offset,Math.min(policy.readChunkBytes,bytes.length-offset),offset);checkScriptInvocation(original);if(!row.bytesRead)throw Error("Implementation Source shortened");offset+=row.bytesRead;}const extra=await file.read(Buffer.alloc(1),0,1,bytes.length),after=await file.stat({bigint:true}),named=await lstat(target,{bigint:true});checkScriptInvocation(original);if(extra.bytesRead||named.isSymbolicLink()||["dev","ino","size","mtimeNs","ctimeNs"].some(key=>before[key as keyof typeof before]!==after[key as keyof typeof after]||before[key as keyof typeof before]!==named[key as keyof typeof named]))throw Error("Implementation Source changed during capture");for(const row of parents){const current=await lstat(row.path,{bigint:true});checkScriptInvocation(original);if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==row.dev||current.ino!==row.ino)throw Error("Implementation Source ancestry changed");}return bytes;}catch(error){failed=true;throw error;}finally{try{await file.close();checkScriptInvocation(original);}catch(error){if(!failed)throw error;}}
}

declare global{interface ImportMeta{readonly semioCapturedPhysicalSources?:unknown;readonly semioCapturedSourceResolutions?:unknown}}
const admittedSourcesV1:unknown=decodeCapturedMetadataV1(import.meta.semioCapturedPhysicalSources),readmittedSnapshotsV1=new WeakSet<BuildSourceClosureV1>();
/** 🔐️ Compares physical bytes with the Source selection held by this captured command. */
export function requireAdmittedBuildSourceBytesV1(root:string,path:string,bytes:Uint8Array,original:ScriptInvocation):void{
 requireIssuedScriptInvocationV1(original);if(validateJsonSchemaSubset(schema.definitions.AdmittedSources,admittedSourcesV1,schema).length)throw Error("Actual admitted parent Source selection required");const admitted=admittedSourcesV1 as{version:1;root:string;sources:readonly{path:string;sha256:string}[]},name=relative(root,path).split("\\").join("/");pathIn(root,name);const rows=admitted.sources.filter(row=>row.path===name);if(admitted.root!==root||rows.length!==1||rows[0]!.sha256!==hash(bytes))throw Error("Physical Source differs from admitted implementation: "+name);requireIssuedScriptInvocationV1(original);
}
function requireSourceSelectionDataV1(snapshot:BuildSourceClosureV1,selection:unknown):void{
 if(validateJsonSchemaSubset(schema,snapshot).length||validateJsonSchemaSubset(schema.definitions.AdmittedSources,selection,schema).length)throw Error("Actual admitted parent Source selection required");const value=selection as{version:1;root:string;sources:readonly{path:string;sha256:string}[]};if(!isAbsolute(value.root)||resolve(value.root)!==value.root||snapshot.root!==value.root)throw Error("Same admitted Source root required");const selected=new Map<string,string>();let previous="";for(const row of value.sources){pathIn(value.root,row.path);if(previous&&names(previous,row.path)>=0)throw Error("Canonical admitted Source order required");selected.set(row.path,row.sha256);previous=row.path;}for(const row of snapshot.files)if(selected.get(row.path)!==row.sha256)throw Error("Captured Source differs from admitted parent implementation");
}

/** 🔏️ Binds all executable child images to the actual evaluated parent selection under its Original. */
export function requireAdmittedBuildSourceClosureV1(snapshot:BuildSourceClosureV1,original:ScriptInvocation):void{requireIssuedScriptInvocationV1(original);if(!readmittedSnapshotsV1.has(snapshot))requireSourceSelectionDataV1(snapshot,admittedSourcesV1);requireIssuedScriptInvocationV1(original);}

type SourceResolutionV1={readonly path:string;readonly sha256:string;readonly imports:Readonly<Record<string,string>>};
const admittedResolutionsV1:unknown=decodeCapturedMetadataV1(import.meta.semioCapturedSourceResolutions);
function sourceResolutionMapV1(root:string,selection:unknown,admitted:unknown):ReadonlyMap<string,SourceResolutionV1>{
 if(validateJsonSchemaSubset(schema.definitions.AdmittedResolutions,selection,schema).length||validateJsonSchemaSubset(schema.definitions.AdmittedSources,admitted,schema).length)throw Error("Actual admitted Source resolution map required");const value=selection as{version:1;root:string;files:readonly SourceResolutionV1[]},physical=admitted as{version:1;root:string;sources:readonly{path:string;sha256:string}[]};if(!isAbsolute(root)||resolve(root)!==root||value.root!==root||physical.root!==root||value.files.length!==physical.sources.length)throw Error("Same complete admitted Source resolution root required");const result=new Map<string,SourceResolutionV1>();let previous="";for(let index=0;index<value.files.length;index++){const row=value.files[index]!,expected=physical.sources[index]!;pathIn(root,row.path);if(previous&&names(previous,row.path)>=0||row.path!==expected.path||row.sha256!==expected.sha256)throw Error("Canonical admitted Source resolutions required");result.set(row.path,row);previous=row.path;}for(const row of result.values())for(const[specifier,target]of Object.entries(row.imports)){if(!specifier)throw Error("Complete admitted Source resolution target required");if(installedTargetV1(target))continue;if(!result.has(target))throw Error("Complete admitted Source resolution target required");pathIn(root,target);}return result;
}
function resolveSourceImportV1(files:ReadonlyMap<string,SourceResolutionV1>,declaring:string,specifier:string):string{const row=files.get(declaring);if(!row||!Object.hasOwn(row.imports,specifier)||!installedTargetV1(row.imports[specifier]!)&&!files.has(row.imports[specifier]!))throw refuseBuildV1("invalid","source.admitted-implementation-declaring-image-and-import-requi");return row.imports[specifier]!;}

/** 🔨️ How far a capture follows what its files mention: `closure` follows every import the parent resolved and every quoted file literal, which is everything a parent may run; `static` follows only the static imports of each file, the JSON files its text names and the module-owned schemas, plus the declared lazy roots and the declared leaves, files a loaded module reads as bytes and whose own imports are not followed, so that a child which loads anything else is refused at that import. */
export type BuildSourceScopeV1=Readonly<{kind:"closure"}>|Readonly<{kind:"static";roots:readonly string[];leaves:readonly string[]}>;

/** 📦️ Names the specifiers a module imports statically: `import … from`, `import "…"` and `export … from`, but neither type-only forms nor calls such as `import()` or `require()`. */
export function staticImportSpecifiersV1(text:string):ReadonlySet<string>{
 return new Set([...text.matchAll(/(?:^|[;{}\n])[ \t]*(?:import(?![ \t]+type[ \t{*])(?:[^"';]*?[ \t}*]from)?|export(?![ \t]+type[ \t{*])[ \t]*(?:\*(?:[ \t]+as[ \t]+[\w$]+)?|\{[^}"';]*\})[ \t]*from)[ \t]*(["'])([^"'\n]+)\1/gu)].map(match=>match[2]!));
}

/** 🌳️ Whether a path lies inside the one subtree of the declared test tree directory that the running test declared as its own source tree (`SEMIO_TEST_SOURCE_TREE`, a relative path below `.test-scratch/`); every other path of that directory stays refused like `.cache`. */
export function declaredTestTreeV1(path:string,environment:Readonly<Record<string,string|undefined>>=process.env):boolean{const tree=environment.SEMIO_TEST_SOURCE_TREE;return tree!==undefined&&/^\.test-scratch\/[^/]+(\/[^/]+)*$/u.test(tree)&&!tree.split("/").includes("..")&&(path===tree||path.startsWith(tree+"/"));}
/** 📥️ Captures child images only through their actual admitted parent's exact declaring-file import map. */
export function captureBuildSourceClosureV1(workspace:string,entry:string,original:ScriptInvocation,scope:BuildSourceScopeV1={kind:"closure"},options:Readonly<{workspaceSources?:boolean}>={}):Promise<BuildSourceClosureV1>{return withMovedClosureReadmittedV1({workspace,entry,scope,workspaceSources:options.workspaceSources===true,signal:original.control.signal,baked:{sources:admittedSourcesV1,resolutions:admittedResolutionsV1},run:(selectedSources,selectedResolutions,fresh)=>captureAdmittedBuildSourceClosureV1(workspace,entry,original,scope,selectedSources,selectedResolutions,fresh,options.workspaceSources===true)});}
/** 🔒️ Captures through one admitted selection: the one the parent process admitted at its start, or, after a peer moved the closure, the one this task took from the current disk for itself. */
async function captureAdmittedBuildSourceClosureV1(workspace:string,entry:string,original:ScriptInvocation,scope:BuildSourceScopeV1,selectedSources:unknown,selectedResolutions:unknown,fresh:boolean,workspaceSources:boolean):Promise<BuildSourceClosureV1>{
 requireIssuedScriptInvocationV1(original);checkScriptInvocation(original);const began=performance.now(),root=resolve(workspace),admitted=sourceResolutionMapV1(root,selectedResolutions,selectedSources),pending=[entry,...(scope.kind==="static"?scope.roots:[])],files=new Map<string,Buffer>(),resolutions=new Map<string,Readonly<Record<string,string>>>(),schemas=new Map<string,string[]>();let total=0;
 if(workspaceSources)for(const row of admitted.values())if(row.path==="package.json"||row.path.endsWith("/package.json"))pending.push(row.path);
 for(const row of admitted.values()){const parts=row.path.split("/"),index=parts.indexOf("🧬️schema");if(index>=0&&extname(row.path)===".json"){const parent=parts.slice(0,index).join("/"),group=schemas.get(parent)??[];group.push(row.path);schemas.set(parent,group);}}
 while(pending.length){checkScriptInvocation(original);const path=pending.pop()!;if(files.has(path))continue;const selected=admitted.get(path);if(!selected)throw refuseBuildV1("refused","closure.source-not-admitted",{path:String(path)});pathIn(root,path);if(path.split("/").some(part=>part==="node_modules"||part===".cache"||part===".r"||part===".test-scratch"&&!declaredTestTreeV1(path)))throw refuseBuildV1("failed","source.external-implementation-runtime-dependency-refused",{path:String(path)});const bytes=await sourceBytes(root,path,original,selectedSources);requireIssuedScriptInvocationV1(original);const observedSha256=hash(bytes);if(observedSha256!==selected.sha256)throw refuseBuildV1("stale","closure.source-differs",{path,expectedSha256:selected.sha256,observedSha256});files.set(path,bytes);resolutions.set(path,selected.imports);total+=bytes.length;if(files.size>policy.maximumFiles||total>policy.maximumSourceBytes)throw refuseBuildV1("refused","closure.capacity-exceeded",{path:String(JSON.stringify({files:files.size,bytes:total,path,maximumFiles:policy.maximumFiles,maximumSourceBytes:policy.maximumSourceBytes}))});if(extname(path)===".json"){JSON.parse(bytes.toString("utf8"));continue;}
  const followed=scope.kind==="static"?staticImportSpecifiersV1(bytes.toString("utf8")):undefined;for(const target of schemas.get(dirname(path)==="."?"":dirname(path))??[])pending.push(target);for(const specifier of Object.keys(selected.imports)){if(followed&&!followed.has(specifier))continue;const target=resolveSourceImportV1(admitted,path,specifier);if(!installedTargetV1(target))pending.push(target);}for(const match of bytes.toString("utf8").matchAll(/(["'])(\.{1,2}\/[^"'\\\r\n]+\.(?:[cm]?[jt]sx?|json))\1/gu)){checkScriptInvocation(original);const specifier=match[2]!;if(/\.d\.[cm]?ts$/u.test(specifier)||followed&&!specifier.endsWith(".json"))continue;const candidate=relative(root,resolve(root,dirname(path),specifier)).replaceAll("\\","/");if(admitted.has(candidate))pending.push(candidate);}if(pending.length+files.size>policy.maximumFiles*2)throw refuseBuildV1("invalid","source.implementation-source-asset-capacity-exceeded");
  if(files.size%policy.progressFiles===0){await advanceScriptInvocation(original,"build:implementation-source","running");await original.control.publish({owner:original.policy.owner,command:"build:implementation-source",stage:"running",activity:{resource:"source:implementation-closure:"+files.size,mode:"shared",elapsedMs:Math.round(performance.now()-began)}});await original.control.yieldContinuation();checkScriptInvocation(original);}
 }
 if(scope.kind==="static")for(const path of scope.leaves){checkScriptInvocation(original);if(files.has(path))continue;const selected=admitted.get(path);if(!selected)throw refuseBuildV1("refused","closure.source-not-admitted",{path:String(path)});pathIn(root,path);const bytes=await sourceBytes(root,path,original,selectedSources);requireIssuedScriptInvocationV1(original);const observedSha256=hash(bytes);if(observedSha256!==selected.sha256)throw refuseBuildV1("stale","closure.source-differs",{path,expectedSha256:selected.sha256,observedSha256});files.set(path,bytes);resolutions.set(path,selected.imports);total+=bytes.length;if(files.size>policy.maximumFiles||total>policy.maximumSourceBytes)throw refuseBuildV1("refused","closure.capacity-exceeded",{path:String(path)});}
 const contents=new Map<string,Uint8Array>(),value:BuildSourceClosureV1=Object.freeze({version:1,root,entry,files:Object.freeze([...files].sort(([a],[b])=>names(a,b)).map(([path,bytes])=>{const sha256=hash(bytes);contents.set(sha256,bytes);return Object.freeze({path,sha256,size:bytes.length,imports:Object.freeze(Object.fromEntries(Object.entries(resolutions.get(path)!).filter(([,target])=>installedTargetV1(target)||files.has(target))))})}))});attachBuildSourceClosureContentsV1(value,contents);if(validateJsonSchemaSubset(schema,value).length||Buffer.byteLength(JSON.stringify(value))>policy.maximumSnapshotBytes)throw refuseBuildV1("invalid","source.closed-implementation-source-snapshot-required");if(fresh){requireIssuedScriptInvocationV1(original);requireSourceSelectionDataV1(value,selectedSources);requireIssuedScriptInvocationV1(original);readmittedSnapshotsV1.add(value);}else requireAdmittedBuildSourceClosureV1(value,original);checkScriptInvocation(original);return value;
}

const sealedClosureTextsV1=new WeakMap<BuildSourceClosureV1,Readonly<{text:string;sha256:string}>>();
/** 📜️ The canonical manifest text of one snapshot and its sha256, validated once: a deeply frozen snapshot (every capture freezes its rows) keeps them, so the bound check, the identity and the publication of one capture share one string. The text names every file by content and holds no file bytes.
 * @see ../../🏛️sealed/🌳️state/🧬️schema/🔣️.json */
export function buildSourceClosureTextV1(value:BuildSourceClosureV1):Readonly<{text:string;sha256:string}>{const kept=sealedClosureTextsV1.get(value);if(kept)return kept;if(validateJsonSchemaSubset(schema,value).length)throw refuseBuildV1("invalid","source.closed-implementation-source-snapshot-required");const text=manifestTextV1(value),sealed=Object.freeze({text,sha256:hash(text)});if(Object.isFrozen(value)&&Object.isFrozen(value.files)&&value.files.every(row=>Object.isFrozen(row)&&Object.isFrozen(row.imports)))sealedClosureTextsV1.set(value,sealed);return sealed;}

/** 📥️ Stores the bytes of a captured closure in the content store below `directory` (each content once, read-only) and leases them for this process, so the loader of the command that runs from the manifest finds them and the collection does not take them; returns the release of the lease.
 * @see ../../🏛️sealed/🌳️state/🟦️.ts */
export function publishBuildSourceClosureV1(value:BuildSourceClosureV1,directory:string,now:number=Date.now()):()=>void{
 const contents=closureContentsV1.get(value);if(!contents)throw refuseBuildV1("invalid","source.closed-implementation-source-snapshot-required");
 const store=new ContentStoreV1(directory);
 for(const row of value.files){const bytes=contents.get(row.sha256);if(!bytes)throw refuseBuildV1("invalid","source.closed-implementation-source-snapshot-required");store.put(row.sha256,bytes);}
 return leaseContentsV1(store,value.files.map(row=>row.sha256),now);
}
/** 📌️ Stores the bytes of a captured closure and pins them under a name, for a consumer that runs from the manifest later and for as long as that name keeps this version (a build tool's published implementation); the next pin of the same name releases the previous version. */
export function pinBuildSourceClosureV1(value:BuildSourceClosureV1,directory:string,name:string,now:number=Date.now()):void{
 const contents=closureContentsV1.get(value);if(!contents)throw refuseBuildV1("invalid","source.closed-implementation-source-snapshot-required");
 const store=new ContentStoreV1(directory);
 for(const row of value.files){const bytes=contents.get(row.sha256);if(!bytes)throw refuseBuildV1("invalid","source.closed-implementation-source-snapshot-required");store.put(row.sha256,bytes);}
 pinContentsV1(store,name,value.files.map(row=>row.sha256),now);
}
/** 🎫️ Leases the contents a native materializer stored for a manifest. */
export const leaseBuildSourceContentsV1=(directory:string,shas:readonly string[],now:number=Date.now()):()=>void=>leaseContentsV1(new ContentStoreV1(directory),shas,now);

/** 🏗️ Hashes the exact serialized executable images rather than mutable disk aliases. */
export function buildSourceClosureIdentityV1(value:BuildSourceClosureV1):string{return buildSourceClosureTextV1(value).sha256;}

import { sourceClosureLoaderV1 } from "./🍞️bun/🟦️.ts";

/** 🚰️ The stream loader, built by its own leaf and re-exported for the clients of the closure.
 * @see ./🍞️bun/🚰️stream/🟦️.ts */
export{buildSourceClosureStreamLoaderV1}from"./🍞️bun/🚰️stream/🟦️.ts";

/** 🔥️ Verifies the pinned door before warming its declared captured images in the receiving process. */
export const buildSourceClosureWarmLoaderV1=sourceClosureLoaderV1(true,undefined,4,{manifest:"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🔣️.json",retention:"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔀️partition/📌️retention/🟦️.ts",maximumModules:64});

/** 📥️ Uses the closed Native helper stdin for the same authenticated immutable loader. */
export const buildSourceClosureStdinLoaderV1=sourceClosureLoaderV1(true,undefined,0);

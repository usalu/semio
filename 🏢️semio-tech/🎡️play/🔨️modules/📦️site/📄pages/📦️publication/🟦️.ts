import { playPagesArtifactCohortV1, repositoryLeaseDirectoryV1, withRepositoryCacheStoreV1 } from "@semio-tech/repo-lib/storage";
import { withRepositoryArtifactGroupV1, withRepositoryArtifactGroupTaskV1, withArtifactScratchV1, withArtifactDestinationTaskV1, withRepositoryArtifactV1, withRepositoryArtifactTaskV1, type RepositoryArtifactRequestV1, withRepositoryArtifactDestinationV1, stageRepositoryArtifacts, readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import {playRuntimeAssetSources} from "../../../🧩️runtime/📦️assets/🟦️.ts";
import {readPlayPageCohortV1,requirePlayPageCohortDigestV1,requirePlayPageCohortMemberV1} from "./📋️contract/🟦️.ts";
import { viteStorageLayoutV1 } from "@semio-tech/repo-lib/dev";
import {frameworkOsViteArtifactInputsV1} from "@semio-tech/framework-os-dev/builder/vite/artifacts";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import {scriptCompilerAdmissionControlV1} from "@semio-tech/process/compiler-capacity";
import {withResourceLeases,checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";
import {validateJsonSchemaSubset} from "@semio-tech/schema-validator-rs/index";
import { artifactsStorageSchema as publicationSchema } from "@semio-tech/repo-lib/artifacts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {bindPlayRuntimeAssetsV1,publishPlayPages,type PlayPublishedPage} from "../🟦️.ts";
import {open,lstat,opendir,mkdir,writeFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {join,dirname,relative,isAbsolute,resolve} from "node:path";

const protocol=schema.definitions.Protocol.const,policy=publicationSchema.definitions.Protocol.const;
type Mode="prototype"|"release";
type FileRow=Readonly<{path:string;bytes:number;sha256:string}>;
type Page=Readonly<{version:1;mode:Mode;family:string;files:readonly FileRow[]}>;
type Cohort=Readonly<{version:1;mode:Mode;pages:readonly Readonly<{family:string;manifestSha256:string}>[]}>;
const digest=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
const cohortLayout=(productsRoot:string,mode:Mode)=>playPagesArtifactCohortV1({version:1,productsRoot,mode,platform:process.platform==="win32"?"windows":"posix"});
const canonical=(name:string):boolean=>!!name&&name.length<=policy.maximumPathUnits&&!/[\\:\u0000-\u001f]/u.test(name)&&!name.split("/").some(part=>!part||part==="."||part==="..");

/** 📂️ Describes a fixed cohort location without granting publication or reader custody. */
export function playPagesRootV1(productsRoot:string,mode:Mode):string{
 return cohortLayout(productsRoot,mode).root;
}

/** 📜️ Reads the exact finite descriptor, preserving the body failure through close. */
async function bytesAt(path:string,maximum:number,control:ResourceLeaseControl):Promise<Uint8Array>{
 checkResourceLeaseControl(control);const before=await lstat(path,{bigint:true});if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size>BigInt(maximum))throw Error("Finite exact Play product file required");const file=await open(path,"r"),keys=["dev","ino","size","mode","mtimeNs","ctimeNs"]as const,same=(facts:typeof before)=>keys.every(key=>facts[key]===before[key]),bytes=Buffer.alloc(Number(before.size));let offset=0,failed=false;
 try{if(!same(await file.stat({bigint:true})))throw Error("Play descriptor changed");while(offset<bytes.length){checkResourceLeaseControl(control);const result=await file.read(bytes,offset,Math.min(65536,bytes.length-offset),offset);if(!result.bytesRead)throw Error("Play descriptor shrank");offset+=result.bytesRead;}if((await file.read(Buffer.alloc(1),0,1,offset)).bytesRead||!same(await file.stat({bigint:true}))||!same(await lstat(path,{bigint:true})))throw Error("Play descriptor changed");return bytes;}catch(error){failed=true;throw error;}finally{try{await file.close();}catch(error){if(!failed)throw error;}}
}

async function filesAt(root:string,control:ResourceLeaseControl):Promise<Map<string,Uint8Array>>{
 const files=new Map<string,Uint8Array>(),pending=[root];let bytes=0,entries=0;
 while(pending.length){const directory=pending.pop();if(!directory)throw Error("Play directory required");const handle=await opendir(directory);for await(const entry of handle){checkResourceLeaseControl(control);if(++entries>policy.maximumFiles*2)throw Error("Play directory inventory exceeded finite capacity");const path=join(directory,entry.name),name=relative(root,path).replaceAll("\\","/");if(!canonical(name)||path.length>256)throw Error("Canonical Play payload path required");const facts=await lstat(path);if(facts.isSymbolicLink())throw Error("Physical Play payload required");if(facts.isDirectory())pending.push(path);else{if(!facts.isFile()||facts.nlink!==1||files.size>=policy.maximumFiles-1)throw Error("Finite Play file inventory required");const content=await bytesAt(path,policy.maximumOutputBytes-bytes,control);bytes+=content.length;files.set(name,content);}}}
 return files;
}

function jsonBytes(value:Page|Cohort,definition:"Page"|"Cohort"):Uint8Array{
 if(validateJsonSchemaSubset(schema.definitions[definition],value).length)throw Error("Closed Play "+definition+" required");const bytes=new TextEncoder().encode(JSON.stringify(value)+"\n");if(bytes.length>policy.maximumManifestBytes)throw Error("Bounded Play manifest required");return bytes;
}
function parseJson<T>(bytes:Uint8Array,definition:"Page"|"Cohort"):T{
 if(bytes.length>policy.maximumManifestBytes)throw Error("Bounded Play manifest required");const value:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));if(validateJsonSchemaSubset(schema.definitions[definition],value).length)throw Error("Closed Play "+definition+" required");return value as T;
}
/** 📥️ The reader grant of one published Play artifact: the whole finite publication limit, never above what the artifact reader admits. */
export const playPagesArtifactRequestV1=(path:string,owner:string,maximumFiles=policy.maximumFiles):RepositoryArtifactRequestV1=>({version:1,path,owner,maximumFiles,maximumBytes:policy.maximumOutputBytes});
function actualMode(workspace:string,invocation:ScriptInvocation):Mode{const authority=readNativeCallerAuthorityV1(invocation.capabilities),mode=authority.original.buildMode;if(resolve(workspace)!==authority.repositoryRoot||process.env.SEMIO_BUILD_MODE!==mode)throw Error("Exact Play Original workspace and mode required");return mode;}

/** 📦️ Assembles under funded scratch and commits all content-bound families under one writer. */
export async function publishPlayPageCohortV1(workspace:string,invocation:ScriptInvocation,apex:string):Promise<string>{
 const mode=actualMode(workspace,invocation),phase=scriptCompilerAdmissionControlV1(invocation,"vite:play-pages",0);
 return withRepositoryCacheStoreV1(workspace,"products",invocation,phase,(store,storePhase)=>withArtifactScratchV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:storePhase,request:{version:1,mode,owner:protocol.scratchOwner}},token=>withArtifactDestinationTaskV1(token,invocation,sink=>withRepositoryArtifactV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:sink.control,request:playPagesArtifactRequestV1(viteStorageLayoutV1(store.root,mode,"play:site").output,"play:site")},reader=>withRepositoryArtifactTaskV1(reader,invocation,artifact=>withRepositoryArtifactGroupV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:artifact.control,requests:playRuntimeAssetSources(workspace,mode).map(source=>frameworkOsViteArtifactInputsV1(store.root,{version:1,mode,renderer:"react",command:"build",engines:"none"}).find(row=>row.path===source.root&&row.owner===source.owner)??playPagesArtifactRequestV1(source.root,source.owner))},inputGroup=>withRepositoryArtifactGroupTaskV1(inputGroup,invocation,async inputs=>{
  const control=inputs.control;
  const site=join(sink.directory,"site"),pages=join(sink.directory,"pages");await mkdir(site,{recursive:true});let total=0;
  for(const name of artifact.files){if(!canonical(name))throw Error("Canonical bundle member required");const content=await bytesAt(join(artifact.path,name),policy.maximumOutputBytes-total,control);total+=content.length;const path=join(site,name);await mkdir(dirname(path),{recursive:true});await writeFile(path,content);}await artifact.recheck();
  await bindPlayRuntimeAssetsV1(site,workspace,mode,control.signal);await inputs.recheck();checkResourceLeaseControl(control);const published=publishPlayPages(site,pages,apex);
  return commitPlayPagesV1({workspace,invocation,store,sink,control,pages,published,mode});
 })))))));
}

type Store=Parameters<Parameters<typeof withRepositoryCacheStoreV1>[4]>[0];
type Sink=Parameters<Parameters<typeof withArtifactDestinationTaskV1>[2]>[0];

/** 📜️ Stages every assembled family and then the cohort commit marker under one exclusive cohort lease, so readers see all families of one generation or none.
 * @see withPublishedPlayPagesV1 */
export async function commitPlayPagesV1(input:Readonly<{workspace:string;invocation:ScriptInvocation;store:Store;sink:Sink;control:ResourceLeaseControl;pages:string;published:readonly PlayPublishedPage[];mode:Mode}>):Promise<string>{
 const{workspace,invocation,store,sink,control,pages,published,mode}=input,root=playPagesRootV1(store.root,mode);
 return withResourceLeases({directory:repositoryLeaseDirectoryV1(workspace),resources:[{resource:cohortLayout(store.root,mode).resource,mode:"exclusive"}],signal:control.signal,control},async()=>{
  const cohort:Cohort={version:1,mode,pages:[]},rows:{family:string;manifestSha256:string}[]=[];
  for(const page of published){if(!protocol.families.includes(page.name)||rows.some(row=>row.family===page.name))throw Error("Distinct closed Play family required");const files=await filesAt(join(pages,page.name),control),manifest=jsonBytes({version:1,mode,family:page.name,files:[...files].map(([path,bytes])=>({path,bytes:bytes.length,sha256:digest(bytes)})).sort((a,b)=>a.path.localeCompare(b.path))},"Page");if([...files.values()].reduce((sum,row)=>sum+row.length,manifest.length)>policy.maximumOutputBytes)throw Error("Play family exceeds publisher byte capacity");if(files.has(protocol.manifest))throw Error("Reserved Play manifest path");const manifestPath=join(pages,page.name,protocol.manifest);await writeFile(manifestPath,manifest,{flag:"wx"});const physical=new Map([...files.keys()].map(name=>[name,join(pages,page.name,name)]));physical.set(protocol.manifest,manifestPath);await withRepositoryArtifactDestinationV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:control,directory:join(root,page.name)},destination=>stageRepositoryArtifacts(destination,"play:pages:"+page.name,physical));rows.push({family:page.name,manifestSha256:digest(manifest)});}
  if(!rows.some(row=>row.family==="play"))throw Error("Play cohort must contain its app");const manifest=jsonBytes({...cohort,pages:rows},"Cohort"),commitPath=join(sink.directory,protocol.cohort);await writeFile(commitPath,manifest,{flag:"wx"});await withRepositoryArtifactDestinationV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:control,directory:join(root,"cohort")},destination=>stageRepositoryArtifacts(destination,protocol.cohortOwner,new Map([[protocol.cohort,commitPath]])));return requirePlayPageCohortDigestV1(manifest);
 });
}

/** 📚️ The exact family roots of one published cohort, readable while the consumer holds them. */
export type PublishedPlayPagesV1=Readonly<{root:string;families:readonly string[];control:ResourceLeaseControl}>;

/** 👓️ Holds the group and every exact family reader through the whole consumer lifetime; `expected` is the digest of the one cohort the consumer accepts.
 * @see publishPlayPageCohortV1 */
export async function withPublishedPlayPagesV1<T>(workspace:string,invocation:ScriptInvocation,body:(pages:PublishedPlayPagesV1)=>Promise<T>,expected?:string):Promise<T>{
 const mode=actualMode(workspace,invocation),phase=scriptCompilerAdmissionControlV1(invocation,"vite:play-pages-reader",0);if(typeof body!=="function")throw Error("Actual Play Pages consumer required");
 return withRepositoryCacheStoreV1(workspace,"products",invocation,phase,(store,storePhase)=>withResourceLeases({directory:repositoryLeaseDirectoryV1(workspace),resources:[{resource:cohortLayout(store.root,mode).resource,mode:"shared"}],signal:storePhase.signal,control:storePhase},()=>{const root=playPagesRootV1(store.root,mode);return withRepositoryArtifactV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:storePhase,request:playPagesArtifactRequestV1(join(root,"cohort"),protocol.cohortOwner,1)},reader=>withRepositoryArtifactTaskV1(reader,invocation,async artifact=>{
  if(artifact.files.length!==1||artifact.files[0]!==protocol.cohort)throw Error("Exact Play cohort roster required");const held=await bytesAt(join(artifact.path,protocol.cohort),policy.maximumManifestBytes,artifact.control);requirePlayPageCohortDigestV1(held,expected);const cohort=readPlayPageCohortV1(parseJson<Cohort>(held,"Cohort"),mode);if(cohort.mode!==mode||new Set(cohort.pages.map(row=>row.family)).size!==cohort.pages.length||!cohort.pages.some(row=>row.family==="play"))throw Error("Distinct exact-mode Play cohort required");
  const visit=(index:number,control:ResourceLeaseControl):Promise<T>=>{const row=cohort.pages[index];return row?withRepositoryArtifactV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:control,request:playPagesArtifactRequestV1(join(root,row.family),"play:pages:"+row.family)},reader=>withRepositoryArtifactTaskV1(reader,invocation,async page=>{
   const bytes=await bytesAt(join(page.path,protocol.manifest),policy.maximumManifestBytes,page.control);if(digest(bytes)!==row.manifestSha256)throw Error("Mixed Play page cohort refused");const manifest=requirePlayPageCohortMemberV1(cohort,row.family,bytes,mode),names=manifest.files.map(file=>file.path);if(manifest.mode!==mode||manifest.family!==row.family||new Set(names).size!==names.length||names.some(name=>!canonical(name))||JSON.stringify([...names,protocol.manifest].sort())!==JSON.stringify([...page.files].sort()))throw Error("Exact Play family roster required");let remaining=policy.maximumOutputBytes-bytes.length;for(const file of manifest.files){if(file.bytes>remaining)throw Error("Play family exceeds finite grant");const content=await bytesAt(join(page.path,file.path),remaining,page.control);if(content.length!==file.bytes||digest(content)!==file.sha256)throw Error("Play family content witness mismatch");remaining-=content.length;}await page.recheck();return visit(index+1,page.control);
  })):body(Object.freeze({root,families:Object.freeze(cohort.pages.map(row=>row.family)),control}));};return visit(0,artifact.control);
 }));}));
}

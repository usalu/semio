import {closeSync,constants,fstatSync,openSync,opendirSync,readSync,type Stats} from "node:fs";
import {drainV1} from "../../⏯️steps/🟦️.ts";
import {join,posix} from "node:path";
import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};

/** 🧭️ One crate as its manifest declares it: package name, manifest directory, the manifest of the Cargo workspace that owns it, the directories its sources are mounted from outside the manifest directory (`[lib] path`, `[[bin]] path`, `build`), and the crates it depends on by package name (path dependencies resolved by directory, renamed and workspace-inherited ones by their package name). */
export type RustCrateRowV1=Readonly<{name:string;directory:string;workspace:string;roots:readonly string[];needs:readonly string[]}>;
/** 🗂️ What a manifest says before the crates are linked: its package (if any), whether it is a workspace root, its explicit workspace, its target paths and its dependency tables. */
export type RustManifestV1=Readonly<{name?:string;isWorkspace:boolean;workspace?:string;targets:readonly string[];dependencies:readonly Readonly<{key:string;package?:string;path?:string;inherited:boolean}>[];workspaceDependencies:ReadonlyMap<string,string>}>;

const table=(value:unknown):Record<string,any>=>typeof value==="object"&&value!==null&&!Array.isArray(value)?value as Record<string,any>:{};
const rows=(value:unknown):Record<string,any>[]=>Array.isArray(value)?value.map(table):[];
const flat=(path:string):string=>posix.normalize(path.split("\\").join("/"));

/** 📜️ Reads one manifest text under the closed table of this module: `[package]`, `[workspace]`, `[lib]`, `[[bin]]`, `build` and every dependency table (also `target.*`). An unreadable text is a manifest without a package. */
export function rustReadManifestV1(text:string):RustManifestV1{
 let doc:Record<string,any>;
 try{doc=table(runtimeParseTomlV1(text));}catch{return {isWorkspace:false,targets:[],dependencies:[],workspaceDependencies:new Map()};}
 const pkg=table(doc.package),targets:string[]=[],dependencies:{key:string;package?:string;path?:string;inherited:boolean}[]=[];
 const lib=table(doc.lib);if(typeof lib.path==="string")targets.push(lib.path);
 for(const kind of ["bin","test","bench","example"])for(const row of rows(doc[kind]))if(typeof row.path==="string")targets.push(row.path);
 if(typeof pkg.build==="string")targets.push(pkg.build);
 const read=(tables:unknown):void=>{for(const [key,value] of Object.entries(table(tables))){const row=table(value);dependencies.push({key,...typeof row.package==="string"?{package:row.package}:{},...typeof row.path==="string"?{path:row.path}:{},inherited:row.workspace===true});}};
 for(const name of policy.dependencyTables)read(doc[name]);
 for(const target of Object.values(table(doc.target)))for(const name of policy.dependencyTables)read(table(target)[name]);
 const shared=new Map<string,string>();
 for(const [key,value] of Object.entries(table(table(doc.workspace).dependencies)))shared.set(key,typeof table(value).package==="string"?table(value).package:key);
 return {...typeof pkg.name==="string"?{name:pkg.name}:{},isWorkspace:doc.workspace!==undefined,...typeof pkg.workspace==="string"?{workspace:pkg.workspace}:{},targets,dependencies,workspaceDependencies:shared};
}

type RustLimitsV1=Readonly<{roots:readonly string[];excludedSegments:readonly string[];manifestName:string;limits?:Readonly<typeof policy.limits>}>;
const absent=(error:unknown):boolean=>["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??"");
const stamp=(stat:Stats):string=>`${stat.dev}:${stat.ino}:${stat.size}:${stat.mtimeMs}:${stat.ctimeMs}`;
const reader=(root:string,limits:RustLimitsV1)=>{
 const bound=limits.limits??policy.limits,read=new Map<string,RustManifestV1|null>();
 const buffer=Buffer.allocUnsafe(bound.maximumFileBytes+1),mounts=new Map<string,{stamp:string;targets:readonly string[]}>();
 let readBytes=0,manifestBytes=0,cacheBytes=0;
 const source=<T>(file:string,observe:(stat:Stats,text:()=>string)=>T,manifest=false):T|undefined=>{
  let fd;
  try{fd=openSync(join(root,file),constants.O_RDONLY|(constants.O_NONBLOCK??0));}
  catch(error){if(absent(error))return undefined;throw error;}
  try{
   const stat=fstatSync(fd);
   if(!stat.isFile())return undefined;
   return observe(stat,()=>{
    if(stat.size>bound.maximumFileBytes)throw Error("rust-graph-file-bytes");
    readBytes+=stat.size;
    if(readBytes>bound.maximumReadBytes)throw Error("rust-graph-read-bytes:"+file);
    if(manifest){
     manifestBytes+=stat.size;
     if(manifestBytes>bound.maximumManifestBytes)throw Error("rust-graph-manifest-bytes");
    }
    let size=0;
    while(size<=stat.size){
     const count=readSync(fd,buffer,size,stat.size+1-size,null);
     if(count===0)break;
     size+=count;
    }
    if(size!==stat.size||stamp(fstatSync(fd))!==stamp(stat))throw Error("rust-graph-file-changed:"+file);
    return buffer.toString("utf8",0,size);
   });
  }finally{closeSync(fd);}
 };
 const mountedOf=(file:string):readonly string[]=>{
  const cached=mounts.get(file);
  const targets=source(file,(stat,text)=>{
   const identity=stamp(stat);
   if(cached){
    if(identity!==cached.stamp)throw Error("rust-graph-file-changed:"+file);
    return cached.targets;
   }
   const found=new Set<string>();
   for(const match of text().matchAll(/#\[\s*path\s*=\s*"([^"]+)"\s*\]|\binclude!\(\s*"([^"]+\.rs)"\s*\)/gu)){
    const path=(match[1]??match[2])!;
    if(path===".")continue;
    const target=flat(posix.join(posix.dirname(file),path));
    if(target.length>bound.maximumMountedPathCharacters)throw Error("rust-graph-mounted-path:"+file);
    found.add(target);
    if(found.size>bound.maximumMountedFiles)throw Error("rust-graph-mounted-files:"+file);
   }
   const targets=[...found],bytes=128+(file.length+identity.length)*2+targets.reduce((sum,target)=>sum+32+target.length*2,0);
   if(cacheBytes+bytes<=bound.maximumMountCacheBytes){mounts.set(file,{stamp:identity,targets});cacheBytes+=bytes;}
   return targets;
  });
  if(cached&&targets===undefined)throw Error("rust-graph-file-changed:"+file);
  return targets??[];
 };
 const manifestOf=(directory:string):RustManifestV1|null=>{
  if(read.has(directory))return read.get(directory)!;
  if(read.size>=bound.maximumManifests)throw Error("rust-graph-manifests");
  const value=source(posix.join(directory,limits.manifestName),(_stat,text)=>rustReadManifestV1(text()),true)??null;
  read.set(directory,value);return value;
 };
 const workspaceOf=(directory:string):string=>{
  const explicit=manifestOf(directory)?.workspace;
  if(explicit!==undefined)return posix.join(flat(posix.join(directory,explicit)),limits.manifestName);
  for(let at=directory;;at=posix.dirname(at)){
   const here=at==="."?"":at;
   if(manifestOf(here)?.isWorkspace===true)return here===""?limits.manifestName:posix.join(here,limits.manifestName);
   if(here==="")return posix.join(directory,limits.manifestName);
  }
 };
 return {manifestOf,workspaceOf,mountedOf};
};

/** 🔗️ The directories of the Rust files a crate mounts by `#[path = "..."]` or `include!("....rs")`, followed from its target files and `src/lib.rs` / `src/main.rs` through every mounted file (a bounded number of files, relative to the mounting file): a module of a crate that sits outside its manifest directory has no Cargo.toml above it, yet a change of it changes that crate. */
function rustMountedDirectoriesV1(directory:string,targets:readonly string[],mountedOf:(file:string)=>readonly string[],bound:Readonly<typeof policy.limits>):readonly string[]{
 const queue=new Set<string>(),found=new Set<string>();
 const enqueue=(file:string)=>{
  if(file.length>bound.maximumMountedPathCharacters)throw Error("rust-graph-mounted-path:"+directory);
  queue.add(file);
  if(queue.size>bound.maximumMountedFiles)throw Error("rust-graph-mounted-files:"+directory);
 };
 for(const path of targets)enqueue(flat(posix.join(directory,path)));
 enqueue(posix.join(directory,"src/lib.rs"));
 enqueue(posix.join(directory,"src/main.rs"));
 for(const file of queue)for(const target of mountedOf(file)){
  enqueue(target);
  found.add(posix.dirname(target));
 }
 return [...found];
}

/** 🔎️ The manifests (tree-relative paths, packages and workspaces alike) below the policy roots, or below the folder `from`; folders of the policy exclusions and symbolic links are not entered. `tick` hears how many folders were entered. */
export function rustFindManifestsV1(root:string,limits:RustLimitsV1=policy,from="",tick:(folders:number)=>void=()=>{}):readonly string[]{
 return drainV1(rustFindManifestStepsV1(root,limits,from,tick));
}

/** 🚶️ The walk of {@link rustFindManifestsV1} as steps, one per folder, so a driver may let the event loop run between them. */
export function* rustFindManifestStepsV1(root:string,limits:RustLimitsV1=policy,from="",tick:(folders:number)=>void=()=>{}):Generator<void,readonly string[]>{
 const bound=limits.limits??policy.limits,excluded=new Set(limits.excludedSegments),found:string[]=[];
 let entries=0,folders=0;
 function* walk(directory:string,depth:number):Generator<void,void>{
  if(depth>bound.maximumDepth)throw Error("rust-graph-depth");
  let dir;
  try{dir=opendirSync(join(root,directory));}catch(error){if(absent(error))return;throw error;}
  tick(++folders);
  yield;
  try{
   for(let entry=dir.readSync();entry!==null;entry=dir.readSync()){
    if(++entries>bound.maximumEntries)throw Error("rust-graph-entries");
    if(excluded.has(entry.name))continue;
    if(entry.isDirectory())yield* walk(posix.join(directory,entry.name),depth+1);
    else if(entry.name===limits.manifestName)found.push(posix.join(directory,entry.name));
   }
  }finally{dir.closeSync();}
 }
 if(from==="")for(const name of limits.roots)yield* walk(name,0);
 else yield* walk(from,from.split("/").length);
 return found;
}

/** 🗺️ The crates of the given manifests (by default those `rustFindManifestsV1` finds): every manifest with a `[package]`, linked to its workspace (the explicit `workspace` key, else the nearest ancestor manifest with `[workspace]`, else itself), its mounted source roots and its dependencies. `tick` hears how many crates are linked. */
export function rustReadCratesV1(root:string,limits:RustLimitsV1=policy,manifests:readonly string[]=rustFindManifestsV1(root,limits),tick:(done:number,total:number)=>void=()=>{}):ReadonlyMap<string,RustCrateRowV1>{
 return drainV1(rustReadCrateStepsV1(root,limits,manifests,tick));
}

/** 🚶️ The reading of {@link rustReadCratesV1} as steps, one per manifest and per crate. */
export function* rustReadCrateStepsV1(root:string,limits:RustLimitsV1,manifests:readonly string[],tick:(done:number,total:number)=>void=()=>{}):Generator<void,ReadonlyMap<string,RustCrateRowV1>>{
 const bound=limits.limits??policy.limits,{manifestOf,workspaceOf,mountedOf}=reader(root,limits);
 const found:string[]=[];
 for(const path of manifests){
  const directory=posix.dirname(path)==="."?"":posix.dirname(path);
  if(manifestOf(directory)?.name!==undefined)found.push(directory);
  yield;
 }
 const byDirectory=new Map(found.map(directory=>[directory,manifestOf(directory)!.name!] as const)),crates=new Map<string,RustCrateRowV1>();
 for(const directory of [...found].sort()){
  tick(crates.size,found.length);
  yield;
  const manifest=manifestOf(directory)!,workspace=workspaceOf(directory),home=posix.dirname(workspace),shared=manifestOf(home==="."?"":home)?.workspaceDependencies??new Map<string,string>();
  const roots=[...new Set([...manifest.targets.map(path=>posix.dirname(flat(posix.join(directory,path)))),...rustMountedDirectoriesV1(directory,manifest.targets,mountedOf,bound)].filter(path=>path!==directory&&!path.startsWith(directory+"/")))].sort();
  const needs=new Set<string>();
  for(const row of manifest.dependencies){
   const byPath=row.path===undefined?undefined:byDirectory.get(flat(posix.join(directory,row.path)));
   needs.add(byPath??row.package??(row.inherited?shared.get(row.key):undefined)??row.key);
  }
  crates.set(directory,{name:manifest.name!,directory,workspace,roots,needs:[...needs].sort()});
 }
 return crates;
}

/** 📦️ The crates named by the manifests of a gate (paths relative to `root`) with the one Cargo workspace they share: what a worker needs to build the `cargo` call of a group. A manifest without a package, or manifests of different workspaces, are refused. */
export function rustGroupOfManifestsV1(root:string,manifests:readonly string[],limits:RustLimitsV1=policy):Readonly<{crates:readonly string[];workspace:string}>{
 const {manifestOf,workspaceOf}=reader(root,limits),crates:string[]=[],spaces=new Set<string>();
 for(const path of manifests){
  const directory=posix.dirname(flat(path)),name=manifestOf(directory==="."?"":directory)?.name;
  if(name===undefined||posix.basename(flat(path))!==limits.manifestName)throw Error("rust-manifest-without-package:"+path);
  crates.push(name);spaces.add(workspaceOf(directory==="."?"":directory));
 }
 if(spaces.size!==1)throw Error("rust-manifests-in-"+spaces.size+"-workspaces");
 return {crates,workspace:[...spaces][0]!};
}

/** 🎯️ The crate a path belongs to: the nearest ancestor directory that is the manifest directory of a crate or a source root mounted for one (a manifest wins over a source root in the same directory). */
export function rustOwnerOfPathV1(path:string,owners:ReadonlyMap<string,string>):Readonly<{crate:string;dir:string}>|undefined{
 for(let directory=posix.dirname(path);directory!=="."&&directory!=="/"&&directory!=="";directory=posix.dirname(directory)){
  const crate=owners.get(directory);
  if(crate!==undefined)return {crate,dir:directory};
 }
 return undefined;
}

/** 🧱️ The table of directories to crates: mounted source roots first, then manifest directories, so a manifest directory wins. */
export function rustOwnersV1(crates:ReadonlyMap<string,RustCrateRowV1>):ReadonlyMap<string,string>{
 const owners=new Map<string,string>();
 for(const row of crates.values())for(const root of row.roots)if(!owners.has(root))owners.set(root,row.name);
 for(const row of crates.values())owners.set(row.directory,row.name);
 return owners;
}

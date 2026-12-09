import {createHash} from "node:crypto";
import {fstatSync,lstatSync,readFileSync,readdirSync,readlinkSync,realpathSync} from "node:fs";
import * as hostPath from "node:path";
import {dirname,isAbsolute,join,posix,relative,resolve,sep} from "node:path";
import type {NativeSourceFileReaderV1} from "../../../📥️source/🔬️observation/🟦️.ts";
import {profileMarkV1} from "../../../⏱️profile/🟨️.mjs";
import observation from "../../../📥️source/🔬️observation/🔣️.json" with {type:"json"};
import sourceSchema from "./🧬️schema/🔣️.json" with {type:"json"};
import rustPolicy from "../../../🦀️rust-change/🔣️.json" with {type:"json"};
import {rustCrateOfPathV1,rustGraphV1,rustMountedRootsByCrateV1,type RustGraphV1} from "../../../🦀️rust-change/🟦️.ts";
import {snapshotLinkTargetV1,snapshotRequireManifestV1,type SnapshotReceiptV1} from "../../../📸️snapshot/🟦️.ts";
import {snapshotDigestRowsV1,snapshotDigestValueV1} from "../../../📸️snapshot/🧮️digest/🟦️.ts";
import {snapshotExecutableV1,snapshotFingerprintExecutableV1} from "../../../📸️snapshot/📋️inventory/🪪️fingerprint/🟦️.ts";
import {cargoSelectionV1} from "../🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🧾️ A portable identity over sorted checkout-relative source paths and their SHA-256 content hashes. */
export type CargoSourceIdentityV1=Readonly<{version:1;algorithm:"sha256-path-content-v1";digest:string;files:number}>;
type SourceStatV1=Readonly<{mode:number;isSymbolicLink():boolean;isDirectory():boolean;isFile():boolean}>;
type SourcePortsV1=Readonly<{stat?:(path:string)=>SourceStatV1;read?:(path:string)=>Uint8Array}>;
const roots=["Cargo.toml","Cargo.lock","rust-toolchain","rust-toolchain.toml",".cargo/config.toml",".cargo/config"];

const stageLinkTextV1=(value:string,paths:Pick<typeof hostPath,"sep">):string=>{if(paths.sep!=="\\")return value;const unc="\\\\?\\UNC\\",prefix="\\\\?\\";return(value.startsWith(unc)?"\\\\"+value.slice(unc.length):value.startsWith(prefix)?value.slice(prefix.length):value).replace(/[\\/]+$/u,"");};
/** 🧭️ Accepts only a normalized absolute target in the held root’s managed dependency generation layout. */
export function cargoGeneratedStageTargetV1(root:string,link:string,paths:Pick<typeof hostPath,"resolve"|"isAbsolute"|"relative"|"sep">=hostPath):boolean{const text=stageLinkTextV1(link,paths);return paths.isAbsolute(text)&&paths.resolve(text)===text&&new RegExp(sourceSchema.definitions.StageTarget.pattern,"u").test(paths.relative(root,text).split(paths.sep).join("/"));}
const sameStageTargetV1=(left:string,right:string):boolean=>{const a=stageLinkTextV1(left,hostPath),b=stageLinkTextV1(right,hostPath);return process.platform==="win32"?a.toLowerCase()===b.toLowerCase():a===b;};

type SourceRequestV1=Readonly<{root:string;cwd:string;args:readonly string[];receipt:SnapshotReceiptV1;manifest:number;graph?:RustGraphV1}>&SourcePortsV1;
type SourceObservationV1=Awaited<ReturnType<NativeSourceFileReaderV1>>;

function selectedCargoSourceV1(request:SourceRequestV1){
 const {receipt}=request,root=resolve(request.root),stat=request.stat??lstatSync,read=request.read??readFileSync;
 if(receipt.mode!=="root"||!receipt.consistent||realpathSync(receipt.snapshotRoot)!==realpathSync(root))throw refuseBuildV1("failed","invocation.cargo-source-requires-a-consistent-root-snapshot");
 const before=fstatSync(request.manifest,{bigint:true});if(!before.isFile())throw refuseBuildV1("invalid","invocation.held-source-manifest-is-not-a-file");
 const cut=snapshotRequireManifestV1(request.manifest).entries,keys=Object.keys(cut);
 if(keys.length!==receipt.files||snapshotDigestRowsV1(keys,path=>{
  const row=cut[path];
  if(!Array.isArray(row)||typeof row[0]!=="string"||typeof row[1]!=="string")throw refuseBuildV1("failed","invocation.incomplete-held-source-manifest");
  return snapshotDigestValueV1(row[1],snapshotFingerprintExecutableV1(row[0]));
 }).digest!==receipt.digest)throw refuseBuildV1("invalid","invocation.held-source-manifest-does-not-match-receipt");
 keys.sort();
 const descendants=function*(directory:string){const prefix=directory+"/";let low=0,high=keys.length;while(low<high){const mid=low+Math.floor((high-low)/2);if(keys[mid]!<prefix)low=mid+1;else high=mid;}for(let i=low;i<keys.length&&keys[i]!.startsWith(prefix);i++)yield keys[i]!;};
 const boundary=request.args.indexOf("--");if(boundary<0)throw refuseBuildV1("failed","invocation.cargo-selection-missing");
 const graph=request.graph??rustGraphV1(root),selection=cargoSelectionV1(request.args.slice(boundary+1));
 const seeds=selection.workspace?[...graph.directories.keys()]:[...selection.packages];
 if(!selection.workspace&&seeds.length===0){const owner=rustCrateOfPathV1(relative(root,resolve(request.cwd)).split(sep).join("/"),graph);if(!owner)throw refuseBuildV1("failed","invocation.cargo-package-unresolved");seeds.push(owner.crate);}
 if(seeds.some(name=>!graph.directories.has(name)))throw refuseBuildV1("failed","invocation.cargo-package-unresolved");
 const reach=new Set(seeds.filter(name=>!selection.excluded.includes(name))),pending=[...reach];
 while(pending.length)for(const dep of graph.dependencies.get(pending.pop()!)??[])if(!reach.has(dep)){if(!graph.directories.has(dep))throw refuseBuildV1("failed","invocation.cargo-dependency-unresolved");reach.add(dep);pending.push(dep);}
 if(!reach.size)throw refuseBuildV1("failed","invocation.cargo-selection-empty");
 const paths=new Set<string>(),expected=new Set<string>(),projected=new Set<string>(),excluded=new Set<string>(rustPolicy.excludedSegments);
 const clean=(path:string)=>{const normalized=path.split("\\").join("/");if(!normalized||isAbsolute(path)||normalized.split("/").some(part=>part===".."||part==="."||part===""))throw refuseBuildV1("invalid","invocation.invalid-cargo-source-path");return normalized;};
 const checked=(path:string)=>{
  let full=root,info:SourceStatV1|undefined;
  for(const part of clean(path).split("/")){
   full=join(full,part);info=stat(full);
   if(info.isSymbolicLink())throw refuseBuildV1("failed","invocation.linked-cargo-source",{detail:JSON.stringify(relative(root,full).split(sep).join("/").slice(0,1024))});
  }
  return {full,info:info!};
 };
 const add=(path:string,required:boolean)=>{path=clean(path);const held=Object.hasOwn(cut,path);let present=true;try{checked(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT"&&!held&&!required)present=false;else throw error;}if(present){if(!held)throw refuseBuildV1("invalid","invocation.cargo-source-outside-held-cut");paths.add(path);}else if(held||required)throw refuseBuildV1("failed","invocation.cargo-source-missing");};
 const directories=new Set<string>(),requiredDirectories=new Set<string>(),mounts=rustMountedRootsByCrateV1(graph,reach);
 for(const name of reach){
  const own=clean(graph.directories.get(name)!);directories.add(own);requiredDirectories.add(own);
  for(const path of mounts.get(name)??[])directories.add(clean(path));
  add(posix.join(own,"Cargo.toml"),true);
  const workspace=clean(graph.workspaces.get(name)??"Cargo.toml");add(workspace,true);add(posix.join(posix.dirname(workspace),"Cargo.lock").replace(/^\.\//u,""),false);
 }
 for(const path of roots)add(path,path==="Cargo.toml");
 const belongs=(directory:string,path:string)=>{if(!path.startsWith(directory+"/"))return false;const tail=path.slice(directory.length+1),parts=tail.split("/");if(parts.some(part=>excluded.has(part)))return false;for(let i=1;i<parts.length;i++)if(graph.byDirectory.has(directory+"/"+parts.slice(0,i).join("/")))return false;return true;};
 for(const directory of directories){
  try{checked(directory);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT"&&!requiredDirectories.has(directory)&&!Object.hasOwn(cut,directory)&&descendants(directory).next().done)continue;throw error;}
  for(const path of descendants(directory))if(belongs(directory,path))expected.add(path);
  const walk=(path:string)=>{const {full,info}=checked(path);if(!info.isDirectory())throw refuseBuildV1("failed","invocation.cargo-source-directory-missing");for(const name of readdirSync(full).sort()){if(excluded.has(name))continue;const child=path+"/"+name;if(graph.byDirectory.has(child)&&child!==directory)continue;const target=join(full,name),entry=stat(target);if(entry.isSymbolicLink()){const refuse=()=>{throw refuseBuildV1("failed","invocation.linked-cargo-source",{detail:JSON.stringify(child.slice(0,1024))});};if(!new RegExp(sourceSchema.definitions.StageName.pattern,"u").test(name)||!Object.hasOwn(cut,path+"/package.json"))refuse();const link=readlinkSync(target),held=snapshotLinkTargetV1(cut[child]?.[1]??"",root);if(held===undefined||!sameStageTargetV1(held,link)||!cargoGeneratedStageTargetV1(root,link))refuse();projected.add(child);continue;}checked(child);if(entry.isDirectory())walk(child);else if(entry.isFile())paths.add(child);else throw refuseBuildV1("invalid","invocation.unsupported-cargo-source");}};
  walk(directory);
 }
 for(const path of expected)if(!paths.has(path)&&!projected.has(path))throw refuseBuildV1("failed","invocation.held-cargo-source-missing");
 const selected=[...paths].sort((a,b)=>Buffer.compare(Buffer.from(a),Buffer.from(b)));
 if(!selected.length)throw refuseBuildV1("failed","invocation.cargo-source-empty");
 const completion=(files?:SourceObservationV1):CargoSourceIdentityV1=>{
  if(files&&files.length!==selected.length)throw refuseBuildV1("failed","invocation.incomplete-cargo-source-observations");
  const rows=selected.map((path,index)=>{
   const row=cut[path];
   if(row===undefined)throw refuseBuildV1("invalid","invocation.cargo-source-differs-from-held-cut");
   const facts=files?files[index]:(()=>{
    const {full,info}=checked(path);
    if(!info.isFile())return null;
    return {sha256:createHash("sha256").update(read(full)).digest("hex"),executable:snapshotExecutableV1(info.mode)};
   })();
   if(!facts)throw refuseBuildV1("invalid","invocation.cargo-source-differs-from-held-cut");
   if(facts.executable!==snapshotFingerprintExecutableV1(row[0]))throw refuseBuildV1("invalid","invocation.cargo-source-mode-differs-from-held-cut");
   if(row[1]!==facts.sha256)throw refuseBuildV1("invalid","invocation.cargo-source-differs-from-held-cut");
   return[path,facts.sha256];
  });
  const after=fstatSync(request.manifest,{bigint:true});if(before.dev!==after.dev||before.ino!==after.ino||before.size!==after.size||before.mtimeNs!==after.mtimeNs)throw refuseBuildV1("failed","invocation.held-source-manifest-changed");
  return{version:1,algorithm:"sha256-path-content-v1",digest:createHash("sha256").update(JSON.stringify(rows)).digest("hex"),files:rows.length};
 };
 return {root,selected,completion,nativeExtent:()=>selected.every(path=>{
  const fingerprint=cut[path]?.[0],size=fingerprint?.slice(0,fingerprint.indexOf(":"));
  return size!==undefined&&/^\d+$/u.test(size)&&Number(size)<=observation.definitions.Worker.const.maximumFileBytes;
 })};
}

/** 🔐️ Verifies a portable Cargo Source identity against the held root and manifest. */
export function cargoSourceIdentityV1(request:SourceRequestV1):CargoSourceIdentityV1{
 return selectedCargoSourceV1(request).completion();
}

/** 📦️ Borrows one bounded physical file observation and keeps the held manifest through completion. */
export async function cargoSourceObservedIdentityV1(request:SourceRequestV1,observe:(root:string,paths:readonly string[])=>Promise<SourceObservationV1>):Promise<CargoSourceIdentityV1>{
 const selected=selectedCargoSourceV1(request);
 const files=selected.nativeExtent()?await observe(selected.root,selected.selected):undefined;
 const result=selected.completion(files);
 if(files)profileMarkV1("snapshot.held-cargo.native-observation",String(result.files));
 return result;
}

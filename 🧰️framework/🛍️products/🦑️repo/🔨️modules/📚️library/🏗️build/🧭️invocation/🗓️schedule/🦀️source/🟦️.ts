import {createHash} from "node:crypto";
import {fstatSync,lstatSync,readFileSync,readdirSync,readlinkSync,realpathSync} from "node:fs";
import * as hostPath from "node:path";
import {dirname,isAbsolute,join,posix,relative,resolve,sep} from "node:path";
import sourceSchema from "./🧬️schema/🔣️.json" with {type:"json"};
import rustPolicy from "../../../🦀️rust-change/🔣️.json" with {type:"json"};
import {rustCrateOfPathV1,rustGraphV1,rustMountedRootsByCrateV1,type RustGraphV1} from "../../../🦀️rust-change/🟦️.ts";
import {snapshotDigestV1,snapshotLinkTargetV1,snapshotRequireManifestV1,type SnapshotReceiptV1} from "../../../📸️snapshot/🟦️.ts";
import {cargoSelectionV1} from "../🟦️.ts";

/** 🧾️ A portable identity over sorted checkout-relative source paths and their SHA-256 content hashes. */
export type CargoSourceIdentityV1=Readonly<{version:1;algorithm:"sha256-path-content-v1";digest:string;files:number}>;
type SourceStatV1=Readonly<{isSymbolicLink():boolean;isDirectory():boolean;isFile():boolean}>;
type SourcePortsV1=Readonly<{stat?:(path:string)=>SourceStatV1;read?:(path:string)=>Uint8Array}>;
const roots=["Cargo.toml","Cargo.lock","rust-toolchain","rust-toolchain.toml",".cargo/config.toml",".cargo/config"];

const stageLinkTextV1=(value:string,paths:Pick<typeof hostPath,"sep">):string=>{if(paths.sep!=="\\")return value;const unc="\\\\?\\UNC\\",prefix="\\\\?\\";return(value.startsWith(unc)?"\\\\"+value.slice(unc.length):value.startsWith(prefix)?value.slice(prefix.length):value).replace(/[\\/]+$/u,"");};
/** 🧭️ Accepts only a normalized absolute target in the held root’s managed dependency generation layout. */
export function cargoGeneratedStageTargetV1(root:string,link:string,paths:Pick<typeof hostPath,"resolve"|"isAbsolute"|"relative"|"sep">=hostPath):boolean{const text=stageLinkTextV1(link,paths);return paths.isAbsolute(text)&&paths.resolve(text)===text&&new RegExp(sourceSchema.definitions.StageTarget.pattern,"u").test(paths.relative(root,text).split(paths.sep).join("/"));}
const sameStageTargetV1=(left:string,right:string):boolean=>{const a=stageLinkTextV1(left,hostPath),b=stageLinkTextV1(right,hostPath);return process.platform==="win32"?a.toLowerCase()===b.toLowerCase():a===b;};

/** 🔐️ Verifies the selected Cargo source roster against a held, closed root snapshot cut and hashes its portable path/content pairs; the caller must retain the snapshot lease and manifest descriptor throughout the operation. */
export function cargoSourceIdentityV1(request:Readonly<{root:string;cwd:string;args:readonly string[];receipt:SnapshotReceiptV1;manifest:number;graph?:RustGraphV1}>&SourcePortsV1):CargoSourceIdentityV1{
 const {receipt}=request,root=resolve(request.root),stat=request.stat??lstatSync,read=request.read??readFileSync;
 if(receipt.mode!=="root"||!receipt.consistent||realpathSync(receipt.snapshotRoot)!==realpathSync(root))throw Error("Cargo source requires a consistent root snapshot");
 const before=fstatSync(request.manifest,{bigint:true});if(!before.isFile())throw Error("Held source manifest is not a file");
 const manifest=snapshotRequireManifestV1(request.manifest),cut=new Map<string,string>();
 for(const [path,row] of Object.entries(manifest.entries)){
  if(!Array.isArray(row)||typeof row[1]!=="string")throw Error("Incomplete held source manifest");
  cut.set(path,row[1]);
 }
 if(cut.size!==receipt.files||snapshotDigestV1(cut)!==receipt.digest)throw Error("Held source manifest does not match receipt");
 const keys=[...cut.keys()].sort();
 const descendants=function*(directory:string){const prefix=directory+"/";let low=0,high=keys.length;while(low<high){const mid=low+Math.floor((high-low)/2);if(keys[mid]!<prefix)low=mid+1;else high=mid;}for(let i=low;i<keys.length&&keys[i]!.startsWith(prefix);i++)yield keys[i]!;};
 const boundary=request.args.indexOf("--");if(boundary<0)throw Error("Cargo selection missing");
 const graph=request.graph??rustGraphV1(root),selection=cargoSelectionV1(request.args.slice(boundary+1));
 const seeds=selection.workspace?[...graph.directories.keys()]:[...selection.packages];
 if(!selection.workspace&&seeds.length===0){const owner=rustCrateOfPathV1(relative(root,resolve(request.cwd)).split(sep).join("/"),graph);if(!owner)throw Error("Cargo package unresolved");seeds.push(owner.crate);}
 if(seeds.some(name=>!graph.directories.has(name)))throw Error("Cargo package unresolved");
 const reach=new Set(seeds.filter(name=>!selection.excluded.includes(name))),pending=[...reach];
 while(pending.length)for(const dep of graph.dependencies.get(pending.pop()!)??[])if(!reach.has(dep)){if(!graph.directories.has(dep))throw Error("Cargo dependency unresolved");reach.add(dep);pending.push(dep);}
 if(!reach.size)throw Error("Cargo selection empty");
 const paths=new Set<string>(),expected=new Set<string>(),projected=new Set<string>(),excluded=new Set<string>(rustPolicy.excludedSegments);
 const clean=(path:string)=>{const normalized=path.split("\\").join("/");if(!normalized||isAbsolute(path)||normalized.split("/").some(part=>part===".."||part==="."||part===""))throw Error("Invalid Cargo source path");return normalized;};
 const checked=(path:string)=>{let current=root;for(const part of clean(path).split("/")){current=join(current,part);const info=stat(current);if(info.isSymbolicLink())throw Error("Linked Cargo source "+JSON.stringify(relative(root,current).split(sep).join("/").slice(0,1024)));}return current;};
 const add=(path:string,required:boolean)=>{path=clean(path);const held=cut.has(path);let present=true;try{checked(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT"&&!held&&!required)present=false;else throw error;}if(present){if(!held)throw Error("Cargo source outside held cut");paths.add(path);}else if(held||required)throw Error("Cargo source missing");};
 const directories=new Set<string>(),requiredDirectories=new Set<string>(),mounts=rustMountedRootsByCrateV1(graph,reach);
 for(const name of reach){
  const own=clean(graph.directories.get(name)!);directories.add(own);requiredDirectories.add(own);
  for(const path of mounts.get(name)??[])directories.add(clean(path));
  add(posix.join(own,"Cargo.toml"),true);
  const workspace=clean(graph.workspaces.get(name)??"Cargo.toml");add(workspace,true);add(posix.join(posix.dirname(workspace),"Cargo.lock").replace(/^\.\//u,""),false);
 }
 for(const path of roots)add(path,path==="Cargo.toml");
 const selected=(directory:string,path:string)=>{if(!path.startsWith(directory+"/"))return false;const tail=path.slice(directory.length+1),parts=tail.split("/");if(parts.some(part=>excluded.has(part)))return false;for(let i=1;i<parts.length;i++)if(graph.byDirectory.has(directory+"/"+parts.slice(0,i).join("/")))return false;return true;};
 for(const directory of directories){
  try{checked(directory);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT"&&!requiredDirectories.has(directory)&&!cut.has(directory)&&descendants(directory).next().done)continue;throw error;}
  for(const path of descendants(directory))if(selected(directory,path))expected.add(path);
  const walk=(path:string)=>{const full=checked(path),info=stat(full);if(!info.isDirectory())throw Error("Cargo source directory missing");for(const name of readdirSync(full).sort()){if(excluded.has(name))continue;const child=path+"/"+name;if(graph.byDirectory.has(child)&&child!==directory)continue;const target=join(full,name),entry=stat(target);if(entry.isSymbolicLink()){const refuse=()=>{throw Error("Linked Cargo source "+JSON.stringify(child.slice(0,1024)));};if(!new RegExp(sourceSchema.definitions.StageName.pattern,"u").test(name)||!cut.has(path+"/package.json"))refuse();const link=readlinkSync(target),held=snapshotLinkTargetV1(cut.get(child)??"",root);if(held===undefined||!sameStageTargetV1(held,link)||!cargoGeneratedStageTargetV1(root,link))refuse();projected.add(child);continue;}checked(child);if(entry.isDirectory())walk(child);else if(entry.isFile())paths.add(child);else throw Error("Unsupported Cargo source");}};
  walk(directory);
 }
 for(const path of expected)if(!paths.has(path)&&!projected.has(path))throw Error("Held Cargo source missing");
 const rows=[...paths].sort((a,b)=>Buffer.compare(Buffer.from(a),Buffer.from(b))).map(path=>{
  const content=read(checked(path)),hash=createHash("sha256").update(content).digest("hex");
  if(cut.get(path)!==hash)throw Error("Cargo source differs from held cut");
  return[path,hash];
 });
 if(!rows.length)throw Error("Cargo source empty");
 const after=fstatSync(request.manifest,{bigint:true});if(before.dev!==after.dev||before.ino!==after.ino||before.size!==after.size||before.mtimeNs!==after.mtimeNs)throw Error("Held source manifest changed");
 return{version:1,algorithm:"sha256-path-content-v1",digest:createHash("sha256").update(JSON.stringify(rows)).digest("hex"),files:rows.length};
}

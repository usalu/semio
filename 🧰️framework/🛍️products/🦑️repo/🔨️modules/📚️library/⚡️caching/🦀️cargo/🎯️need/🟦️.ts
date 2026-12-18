import {existsSync,readFileSync,statSync} from "node:fs";
import {dirname,isAbsolute,join,posix,relative,resolve,sep} from "node:path";
import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {GlobV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🌐️glob/🟦️.ts";
import {manifestClosureV1} from "../🧮️manifest-closure/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;
const slash=(path:string)=>path.split(sep).join("/");
const fill=(text:{en:string;de:string},values:Record<string,string|number>)=>[text.en,text.de].map(row=>row.replace(/\{(\w+)\}/gu,(_all,name:string)=>String(values[name]))).join(" / ");

/** 🎯️ The Cargo coherence a command requires: nothing (TypeScript only), the dependency closure of named crate directories, or the whole workspace when the command cannot say.
 * @see ./🧬️schema/🔣️.json */
export type CargoNeedV1=Readonly<{kind:"none"}|{kind:"workspace"}|{kind:"crates";roots:readonly string[]}>;
/** 🕳️ One thing that makes Cargo incoherent: a workspace member whose manifest is absent (`member`, with the checkout-relative `directory` of the missing crate) or a closure that cannot be derived (`closure`, with the reason in `detail`). */
export type CargoGapV1=Readonly<{reason:"member"|"closure";manifest:string;directory:string;detail:string}>;
/** 🧭️ What a command's need makes of the gaps in a tree: `blocking` ones lie in the closure it reads, `held` ones lie outside it and only deserve a notice. */
export type CargoCoherenceV1=Readonly<{blocking:readonly CargoGapV1[];held:readonly CargoGapV1[]}>;
/** 🧰️ What the command line alone cannot say: the crate directories a `cargo` invocation selects (`snapshotCargoSelectionV1` of the snapshot door), absent when it names none or cannot be read. */
export type CargoNeedPortsV1=Readonly<{selection?:(request:Readonly<{root:string;cwd:string;operation:readonly string[]}>)=>Readonly<{directories:readonly string[]}>|undefined}>;

type OwnerV1=Readonly<{name:string;root:string;manifest:string}>;
const registries=new Map<string,Readonly<{stamp:string;owners:ReadonlyMap<string,OwnerV1>}>>();

function ownersV1(root:string):ReadonlyMap<string,OwnerV1>|undefined{
 const file=join(root,policy.registryFile);
 try{
  const info=statSync(file,{bigint:true}),stamp=info.size+":"+info.mtimeNs,known=registries.get(file);
  if(known?.stamp===stamp)return known.owners;
  const owners=new Map<string,OwnerV1>();
  for(const row of (JSON.parse(readFileSync(file,"utf8")) as {owners:readonly OwnerV1[]}).owners)owners.set(row.name,row);
  registries.set(file,{stamp,owners});
  return owners;
 }catch{return undefined;}
}

const crateDirectoryV1=(root:string,directory:string):string|undefined=>{
 const path=posix.normalize(slash(directory));
 if(path===""||path==="."||path===".."||path.startsWith("../")||isAbsolute(path)||/^[A-Za-z]:/u.test(path))return undefined;
 return existsSync(join(root,path,policy.manifest))?path:undefined;
};

function declaredRootsV1(root:string,value:unknown,depth:number,found:Set<string>):void{
 if(depth>policy.maximumDepth||found.size>=policy.maximumDeclaredRoots||typeof value!=="object"||value===null)return;
 for(const [key,child] of Object.entries(value)){
  if(key===policy.declaredRootKey&&typeof child==="string"){const directory=crateDirectoryV1(root,child);if(directory!==undefined)found.add(directory);}
  else declaredRootsV1(root,child,depth+1,found);
 }
}

function ownedNeedV1(root:string,operation:readonly string[]):CargoNeedV1{
 const task=operation.slice(1).find(word=>!word.startsWith("-"));
 if(task===undefined)return {kind:"workspace"};
 const [project,target]=task.split(":"),owner=target===undefined?undefined:ownersV1(root)?.get(project!);
 if(owner===undefined)return {kind:"workspace"};
 const roots=new Set<string>(),own=crateDirectoryV1(root,owner.root);
 if(own!==undefined)roots.add(own);
 if(owner.manifest.endsWith("project.json"))try{
  const targets=(JSON.parse(readFileSync(join(root,owner.manifest),"utf8")) as {targets?:Readonly<Record<string,unknown>>}).targets;
  declaredRootsV1(root,targets?.[target!],0,roots);
 }catch{}
 return roots.size===0?{kind:"none"}:{kind:"crates",roots:Object.freeze([...roots].sort((left,right)=>Buffer.compare(Buffer.from(left),Buffer.from(right))))};
}

/** 🎯️ The Cargo coherence one command requires, from its words alone (no graph, no Cargo): `run-many` and `affected` read every crate (`workspace`); `cargo` reads the closure of its `-p` or `--manifest-path` selection (`workspace` when it names none); `run` reads the closure of the crate its project owns and of the crate folders its target declares as `root` (`none` when the project has no crate: the target runs TypeScript or starts its own Cargo steps, which refuse on their own); every other command, `typecheck` and `test-file` included, needs no Cargo coherence at all.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🟦️.ts */
export function cargoNeedV1(request:Readonly<{root:string;cwd:string;operation:readonly string[]}>,ports:CargoNeedPortsV1={}):CargoNeedV1{
 const command=request.operation[0]??"";
 if((policy.workspaceCommands as readonly string[]).includes(command))return {kind:"workspace"};
 if((policy.selectionCommands as readonly string[]).includes(command)){
  const directories=ports.selection?.(request)?.directories;
  return directories===undefined||directories.length===0?{kind:"workspace"}:{kind:"crates",roots:Object.freeze([...directories])};
 }
 if((policy.ownerCommands as readonly string[]).includes(command))return ownedNeedV1(request.root,request.operation);
 return {kind:"none"};
}

/** 🔎️ The concrete workspace members the workspace manifests of a tree list whose `Cargo.toml` is absent, without expanding globs or rewriting the tree (an excluded member, a glob, an absolute or outside path is not a gap); bounded.
 * @see ./🧪️tests/🟦️.ts */
export function cargoMissingMembersV1(root:string,signal?:AbortSignal):CargoGapV1[]{
 const rows:CargoGapV1[]=[];
 for(const manifest of policy.workspaceManifests){
  signal?.throwIfAborted();let document:unknown;try{document=runtimeParseTomlV1(readFileSync(join(root,manifest),"utf8"));}catch{signal?.throwIfAborted();continue;}
  const workspace=(document as {workspace?:{members?:unknown;exclude?:unknown}})?.workspace,members=workspace?.members,exclude=workspace?.exclude;
  if(!Array.isArray(members)||exclude!==undefined&&(!Array.isArray(exclude)||exclude.some(value=>typeof value!=="string")))continue;
  const excluded=(exclude??[]).map((value:string)=>new GlobV1(value));
  for(const member of members){
   signal?.throwIfAborted();if(typeof member!=="string"||!member||/[*?\[\]{}]/u.test(member)||isAbsolute(member)||excluded.some((pattern:{match:(path:string)=>boolean})=>pattern.match(member)))continue;
   const directory=resolve(root,dirname(manifest),member),local=relative(root,directory);if(local===".."||local.startsWith(".."+sep)||isAbsolute(local))continue;
   if(!existsSync(join(directory,policy.manifest))){rows.push({reason:"member",manifest,directory:slash(local),detail:member});if(rows.length>=policy.maximumRows)return rows;}
  }
 }
 return rows;
}

/** 🧭️ Splits the missing workspace members of a tree by what a command needs: nothing is read for `none`; for `workspace` every missing member blocks; for `crates` the closure is derived only when a member is missing (it costs a read of every crate of the closure): a closure that cannot be derived (a path dependency without manifest, an unreadable manifest, possibly the missing member itself) blocks, and when it can be derived every missing member lies outside it and is held back. An incomplete closure with every member present is no settle matter: the manifest gate and Cargo name it.
 * @see ./🧪️tests/🟦️.ts */
export function cargoCoherenceV1(root:string,need:CargoNeedV1,signal?:AbortSignal):CargoCoherenceV1{
 if(need.kind==="none")return {blocking:[],held:[]};
 const missing=cargoMissingMembersV1(root,signal);
 if(need.kind==="workspace")return {blocking:missing,held:[]};
 if(missing.length===0)return {blocking:[],held:[]};
 try{manifestClosureV1(root,need.roots,{scope:"package",tests:"all"});}
 catch(error){return {blocking:[{reason:"closure",manifest:need.roots[0]+"/"+policy.manifest,directory:need.roots.join(", "),detail:error instanceof Error?error.message:String(error)}],held:[]};}
 return {blocking:[],held:missing};
}

/** 🗒️ The short notice that names the held back members in both languages, or nothing when none is held.
 * @see ./🧬️schema/🔣️.json */
export function cargoHeldNoticeV1(held:readonly CargoGapV1[]):string|undefined{
 if(held.length===0)return undefined;
 const names=held.slice(0,policy.shownCrates).map(gap=>gap.directory).join(", ")+(held.length>policy.shownCrates?" +"+(held.length-policy.shownCrates):"");
 return fill(policy.texts.held,{count:held.length,crates:names});
}

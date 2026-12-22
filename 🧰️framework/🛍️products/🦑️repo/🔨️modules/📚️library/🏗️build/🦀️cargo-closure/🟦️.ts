import {createHash,randomBytes} from "node:crypto";
import {copyFileSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {dirname,join,relative,resolve,sep} from "node:path";
import {isDeepStrictEqual} from "node:util";
import {runtimeParseTomlV1} from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import type {ManifestClosureV1} from "../../⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The authored closed-workspace policy.
 * @see ./🧬️schema/🔣️.json */
export const CLOSED_WORKSPACE_POLICY_V1=schema.definitions.Policy.const;
const policy=CLOSED_WORKSPACE_POLICY_V1;
type Table=Record<string,any>;
/** 🚫️ Why a closed workspace cannot stand for the whole one; the caller falls back to the whole workspace and says why. */
export class ClosedWorkspaceRefusalV1 extends Error{
 readonly reason:string;
 constructor(reason:string,detail:string=""){super(reason+(detail?": "+detail:""));this.reason=reason;}
}
/** 🧊️ One generated workspace: the checkout root, the workspace directory below it, the closure and its members, the generated manifest and lock, the directory listings it mirrors and the digest that names it. */
export type ClosedWorkspaceV1=Readonly<{root:string;workspace:string;crates:readonly string[];members:readonly string[];manifest:string;lock:string;chain:readonly (readonly string[])[];digest:string}>;

const sha=(value:string)=>createHash("sha256").update(value).digest("hex");
const slash=(path:string)=>path.split(sep).join("/");
const order=(left:string,right:string)=>Buffer.compare(Buffer.from(left),Buffer.from(right));
const plain=(value:unknown):value is Table=>value!==null&&typeof value==="object"&&!Array.isArray(value)&&!(value instanceof Date);
const outside=(root:string,path:string)=>{const local=relative(root,path);return local===".."||local.startsWith(".."+sep)||resolve(local)===local;};

const keyOf=(name:string)=>/^[A-Za-z0-9_-]+$/u.test(name)?name:JSON.stringify(name);
function valueOf(value:unknown):string{
 if(typeof value==="string"||typeof value==="boolean")return JSON.stringify(value);
 if(typeof value==="number"&&Number.isFinite(value))return String(value);
 if(Array.isArray(value))return "["+value.map(valueOf).join(", ")+"]";
 if(plain(value))return "{ "+Object.entries(value).map(([name,row])=>keyOf(name)+" = "+valueOf(row)).join(", ")+" }";
 throw new ClosedWorkspaceRefusalV1("shape");
}
function emit(path:readonly string[],table:Table):string{
 const lines:string[]=[],tables:[string,Table][]=[];
 for(const [name,row] of Object.entries(table))if(plain(row))tables.push([name,row]);else lines.push(keyOf(name)+" = "+valueOf(row));
 return (path.length?`[${path.map(keyOf).join(".")}]\n`:"")+lines.map(line=>line+"\n").join("")+tables.map(([name,row])=>"\n"+emit([...path,name],row)).join("");
}

/** 🗜️ The root lock reduced to what the named path crates reach: every package those crates depend on, transitively, in the root order and with the exact text Cargo writes for that smaller graph (a reference that named a version only to tell two versions apart loses it when the other version is gone).
 * @see https://doc.rust-lang.org/cargo/reference/cargo-targets.html */
export function prunedLockV1(text:string,names:ReadonlySet<string>):string{
 const parsed=runtimeParseTomlV1(text) as Table,packages=parsed.package as Table[]|undefined,blocks=text.split(/^(?=\[\[package\]\]\s*$)/mu),head=blocks.shift()!;
 if(!Array.isArray(packages)||blocks.length!==packages.length||Object.keys(parsed).some(name=>name!=="version"&&name!=="package"))throw new ClosedWorkspaceRefusalV1("lock");
 const byName=new Map<string,number[]>();
 packages.forEach((row,index)=>byName.set(row.name,[...byName.get(row.name)??[],index]));
 const find=(reference:string):number=>{
  const found=/^(\S+)(?: (\S+))?(?: \((.*)\))?$/u.exec(reference);if(found===null)throw new ClosedWorkspaceRefusalV1("lock",reference);
  const rows=(byName.get(found[1]!)??[]).filter(index=>(found[2]===undefined||packages[index]!.version===found[2])&&(found[3]===undefined||packages[index]!.source===found[3]));
  if(rows.length!==1)throw new ClosedWorkspaceRefusalV1("lock",reference);
  return rows[0]!;
 };
 const kept=new Set<number>(),todo=packages.flatMap((row,index)=>row.source===undefined&&names.has(row.name)?[index]:[]);
 for(let index=todo.pop();index!==undefined;index=todo.pop()){if(kept.has(index))continue;kept.add(index);for(const reference of packages[index]!.dependencies??[])todo.push(find(reference));}
 const sameName=new Map<string,number[]>();
 for(const index of [...kept].sort((left,right)=>left-right))sameName.set(packages[index]!.name,[...sameName.get(packages[index]!.name)??[],index]);
 const render=(index:number):string=>{
  const row=packages[index]!,named=sameName.get(row.name)!;
  if(named.length===1)return row.name;
  return named.filter(other=>packages[other]!.version===row.version).length===1?`${row.name} ${row.version}`:`${row.name} ${row.version} (${row.source})`;
 };
 const body=[...kept].sort((left,right)=>left-right).map(index=>blocks[index]!.replace(/^(\s+)"([^"\n]*)",?$/gmu,(_all,space:string,reference:string)=>`${space}"${render(find(reference))}",`).trimEnd());
 return head.trimEnd()+"\n\n"+body.join("\n\n")+"\n";
}

/** 🔐️ Checks that a lock Cargo wrote for the closed manifest only dropped from the lock it was seeded with: every package of `written` is a package of `seeded` with the same version, source and checksum, and every dependency edge of `written` is an edge of `seeded`, so no version moved, nothing was resolved anew and no dependency was added (a lock that is stale for the closure stays stale and is refused by the whole workspace as before). */
export function lockWithinV1(written:string,seeded:string):void{
 const identity=(row:Table)=>JSON.stringify([row.name,row.version,row.source??null,row.checksum??null]);
 const edges=(text:string):Map<string,Set<string>>=>{
  let parsed:Table;try{parsed=runtimeParseTomlV1(text) as Table;}catch{throw new ClosedWorkspaceRefusalV1("lock","unreadable");}
  if(Object.keys(parsed).some(name=>name!=="version"&&name!=="package"))throw new ClosedWorkspaceRefusalV1("lock","shape");
  const rows=(parsed.package??[]) as Table[],found=(reference:string):Table=>{
   const parts=/^(\S+)(?: (\S+))?(?: \((.*)\))?$/u.exec(reference);
   if(parts===null)throw new ClosedWorkspaceRefusalV1("lock",reference);
   const hits=rows.filter(row=>row.name===parts[1]&&(parts[2]===undefined||row.version===parts[2])&&(parts[3]===undefined||row.source===parts[3]));
   if(hits.length!==1)throw new ClosedWorkspaceRefusalV1("lock",reference);
   return hits[0]!;
  };
  return new Map(rows.map(row=>[identity(row),new Set<string>((row.dependencies??[]).map((reference:string)=>identity(found(reference))))] as [string,Set<string>]));
 };
 const before=edges(seeded);
 for(const [row,targets] of edges(written)){
  const known=before.get(row);
  if(known===undefined)throw new ClosedWorkspaceRefusalV1("lock",JSON.parse(row).slice(0,2).join(" "));
  for(const target of targets)if(!known.has(target))throw new ClosedWorkspaceRefusalV1("lock",JSON.parse(row)[0]+" -> "+JSON.parse(target)[0]);
 }
}

function workspaceReader(){
 const cache=new Map<string,Table|undefined>();
 return (file:string):Table|undefined=>{
  if(cache.has(file))return cache.get(file);
  let table:Table|undefined;
  try{table=runtimeParseTomlV1(readFileSync(file,"utf8")) as Table;}catch{table=undefined;}
  cache.set(file,table);return table;
 };
}

/** 🏢️ The directory of the workspace a manifest belongs to (its `package.workspace` pointer, else the nearest ancestor with a `[workspace]` table, never above the checkout root), `undefined` when none.
 * @see https://doc.rust-lang.org/cargo/reference/workspaces.html */
export function workspaceDirectoryV1(root:string,manifest:string,read:(file:string)=>Table|undefined=workspaceReader()):string|undefined{
 const table=read(manifest);if(table===undefined)return undefined;
 const pointer=table.package?.workspace;let at=typeof pointer==="string"?resolve(dirname(manifest),pointer):dirname(manifest);
 for(;;){
  if(outside(root,at)&&at!==root)return undefined;
  if(read(join(at,policy.manifest))?.workspace!==undefined)return at;
  if(typeof pointer==="string"||at===root)return undefined;
  at=dirname(at);
 }
}

function listing(root:string,parts:readonly string[]):string[][]{
 const rows:string[][]=[];let at=root;
 for(let level=0;level<=parts.length;level++){
  rows.push(readdirSync(at).filter(name=>!(level===0&&((policy.skip as readonly string[]).includes(name)||name===policy.mirror.file))&&!(level===parts.length&&(name===policy.manifest||name===policy.lock))).sort(order));
  if(level<parts.length)at=join(at,parts[level]!);
 }
 return rows;
}

/** 🧰️ The closed workspace of `closure` inside the workspace at `workspace` (an absolute directory below `root`): the closure crates that belong to that workspace are its members, every other crate of the closure stays a path dependency reached through the mirror; the inheritable tables of the workspace manifest are carried over and checked by parsing the generated manifest again; the lock is the root lock pruned to the closure. Throws {@link ClosedWorkspaceRefusalV1} when that cannot be exact.
 * @see ./🧬️schema/🔣️.json */
export function closedWorkspaceV1(input:Readonly<{root:string;workspace:string;closure:ManifestClosureV1}>):ClosedWorkspaceV1{
 const root=resolve(input.root),at=resolve(input.workspace),read=workspaceReader(),file=join(at,policy.manifest),table=read(file);
 if(table?.workspace===undefined||outside(root,at)&&at!==root)throw new ClosedWorkspaceRefusalV1("shape",file);
 if(table.package!==undefined)throw new ClosedWorkspaceRefusalV1("root-package");
 if(input.closure.unsupported.length>0)throw new ClosedWorkspaceRefusalV1("unsupported",input.closure.unsupported.join(", "));
 if(input.closure.crates.length>policy.maximumMembers)throw new ClosedWorkspaceRefusalV1("shape","members");
 const placed=input.closure.crates.map(row=>({path:slash(relative(at,join(root,row.directory)))||".",own:workspaceDirectoryV1(root,join(root,row.directory,policy.manifest),read)})),members=placed.filter(row=>row.own===at).map(row=>row.path).sort(order),excluded=placed.filter(row=>row.own!==at&&row.path!=="."&&row.path!==".."&&!row.path.startsWith("../")).map(row=>row.path).sort(order);
 if(members.includes("."))throw new ClosedWorkspaceRefusalV1("root-package");
 const tables:Table=table.workspace,inherited:Table=Object.fromEntries(policy.inheritedWorkspaceTables.flatMap(name=>tables[name]===undefined?[]:[[name,tables[name]]]));
 const document:Table={...table["cargo-features"]===undefined?{}:{"cargo-features":table["cargo-features"]},workspace:{...tables.resolver===undefined?{}:{resolver:tables.resolver},members,...excluded.length===0?{}:{exclude:excluded},...inherited},...Object.fromEntries(policy.inheritedTables.flatMap(name=>table[name]===undefined?[]:[[name,table[name]]]))};
 const manifest=emit([],document),again=runtimeParseTomlV1(manifest) as Table;
 if(!isDeepStrictEqual(again.workspace?.members,members)||!isDeepStrictEqual(again.workspace?.exclude,excluded.length===0?undefined:excluded)||policy.inheritedWorkspaceTables.some(name=>!isDeepStrictEqual(again.workspace?.[name],tables[name]))||policy.inheritedTables.some(name=>!isDeepStrictEqual(again[name],table[name]))||!isDeepStrictEqual(again["cargo-features"],table["cargo-features"])||!isDeepStrictEqual(again.workspace?.resolver,tables.resolver))throw new ClosedWorkspaceRefusalV1("shape","manifest");
 let lock:string;try{lock=prunedLockV1(readFileSync(join(at,policy.lock),"utf8"),new Set(input.closure.crates.map(row=>row.name)));}catch(error){if(error instanceof ClosedWorkspaceRefusalV1)throw error;throw new ClosedWorkspaceRefusalV1("lock",String((error as Error).message));}
 const place=slash(relative(root,at))||".",chain=listing(root,place==="."?[]:place.split("/")),crates=input.closure.crates.map(row=>row.directory).sort(order);
 const inputs=input.closure.inputs.map(row=>[row.path,row.digest] as const).sort((a,b)=>order(a[0],b[0]));
 return Object.freeze({root,workspace:place,crates:Object.freeze(crates),members:Object.freeze(members),manifest,lock,chain:Object.freeze(chain),digest:sha(JSON.stringify([policy.identityVersion,root,place,manifest,lock,chain,inputs]))});
}

function link(source:string,destination:string):void{
 let directory=false;
 try{directory=statSync(source).isDirectory();}catch{directory=false;}
 if(directory)symlinkSync(source,destination,process.platform==="win32"?"junction":"dir");
 else if(process.platform==="win32")copyFileSync(source,destination);
 else symlinkSync(source,destination,"file");
}

const aliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

/** 🧷️ Records the calling process as a user of a mirror (`<mirror>/<holders>/<pid>.lock/owner`, the shape the `snapshot` guard of the cache ledger reads) and forgets the users that ended, so no collector removes the directory a running Cargo has as its working directory. */
export function holdMirrorV1(root:string,pid:number=process.pid):void{
 const holders=join(root,policy.mirror.holders),own=join(holders,pid+".lock");
 mkdirSync(own,{recursive:true});writeFileSync(join(own,"owner"),String(pid));
 for(const name of readdirSync(holders)){const other=Number(name.slice(0,-".lock".length));if(!aliveV1(other))rmSync(join(holders,name),{recursive:true,force:true});}
}

/** 🫴️ Whether a live process still uses a mirror. */
export function mirrorHeldV1(root:string):boolean{
 try{return readdirSync(join(root,policy.mirror.holders)).some(name=>aliveV1(Number(name.slice(0,-".lock".length))));}catch{return false;}
}

function collect(directory:string,keep:string):void{
 try{
  const now=Date.now(),rows=readdirSync(directory).filter(name=>name.endsWith(".complete")).map(name=>({name:name.slice(0,-".complete".length),at:statSync(join(directory,name)).mtimeMs})).sort((left,right)=>right.at-left.at);
  for(const row of rows.slice(policy.keep))if(row.name!==keep&&now-row.at>policy.keepSeconds*1000&&!mirrorHeldV1(join(directory,row.name))){rmSync(join(directory,row.name+".complete"),{force:true});rmSync(join(directory,row.name),{recursive:true,force:true});}
  for(const name of readdirSync(directory))if(name.startsWith(".tmp-")&&now-statSync(join(directory,name)).mtimeMs>policy.keepSeconds*1000)rmSync(join(directory,name),{recursive:true,force:true});
 }catch{}
}

/** 🏷️ The declaration written into the root of every mirror: the checkout root all of its links alias, so a compiler that reaches a source through the links can vouch for the path and expand it as the checkout path (the dsl derive reads it, see `mutation-source-mirror` of its taxonomy).
 * @see ./🧬️schema/🔣️.json */
export function mirrorDeclarationV1(workspace:ClosedWorkspaceV1):string{return JSON.stringify({schema:policy.mirror.schema,root:workspace.root})+"\n";}

/** 🩹️ Whether a mirror a completion marker names still holds what was written into it: the generated manifest and lock and every directory entry of the chain; a cache sweep that removed the directory but not its marker leaves a marker that names nothing, and a mirror trusted by its marker alone makes Cargo refuse a manifest path that does not exist.
 * @see ./🧬️schema/🔣️.json */
export function mirrorIntactV1(workspace:ClosedWorkspaceV1,final:string,parts:readonly string[]):boolean{
 try{
  let at=final;
  for(let level=0;level<=parts.length;level++){
   for(const entry of workspace.chain[level]!)if(!(level<parts.length&&entry===parts[level])){try{lstatSync(join(at,entry));}catch{return false;}}
   if(level<parts.length)at=join(at,parts[level]!);
  }
  return lstatSync(join(at,policy.manifest)).isFile()&&lstatSync(join(at,policy.lock)).isFile()&&readFileSync(join(final,policy.mirror.file),"utf8")===mirrorDeclarationV1(workspace);
 }catch{return false;}
}

/** 🪞️ Writes the generated manifest and lock and mirrors the checkout beside them: every entry of the checkout root, and of each directory down to the workspace, is a directory link (a junction on Windows, no privilege needed; a copy for a file there), except the generated files and the machine-local directories of the policy, so each crate keeps the path below the workspace root that Cargo hashes into its unit identity, and an ancestor workspace manifest of a crate outside the workspace is found where it always was. `settle` is handed the generated manifest while the directory is still private and lets Cargo write the lock it would write for the closed manifest (the reachable lock still holds the edges that only members outside the closure ask for, such as a feature of a dependency that no member of the closure enables, and `--locked` compares the text), which must only drop from the seeded one ({@link lockWithinV1}). The directory is named by the digest, written once through a temporary one and held by the calling process ({@link holdMirrorV1}); returns the checkout mirror root and the generated manifest.
 * @see ./🧬️schema/🔣️.json */
export function materializeClosedWorkspaceV1(workspace:ClosedWorkspaceV1,directory:string,settle:(manifest:string)=>void=()=>{}):Readonly<{root:string;manifest:string}>{
 const name=workspace.digest.slice(0,policy.nameCharacters),final=join(directory,name),marker=final+".complete",parts=workspace.workspace==="."?[]:workspace.workspace.split("/"),manifest=join(final,...parts,policy.manifest);
 if(existsSync(marker)){
  if(mirrorIntactV1(workspace,final,parts)){try{const now=new Date();utimesSync(marker,now,now);utimesSync(join(final,policy.mirror.file),now,now);utimesSync(final,now,now);}catch{}holdMirrorV1(final);return {root:final,manifest};}
  rmSync(marker,{force:true});rmSync(final,{recursive:true,force:true});
 }
 mkdirSync(directory,{recursive:true,mode:0o700});
 const temporary=join(directory,`.tmp-${process.pid}-${randomBytes(4).toString("hex")}`);
 try{
  let from=workspace.root,to=temporary;
  mkdirSync(to,{recursive:true});writeFileSync(join(to,policy.mirror.file),mirrorDeclarationV1(workspace));
  for(let level=0;level<=parts.length;level++){
   mkdirSync(to,{recursive:true});
   for(const entry of workspace.chain[level]!)if(!(level<parts.length&&entry===parts[level]))try{link(join(from,entry),join(to,entry));}catch{}
   if(level<parts.length){from=join(from,parts[level]!);to=join(to,parts[level]!);}
  }
  writeFileSync(join(to,policy.manifest),workspace.manifest);writeFileSync(join(to,policy.lock),workspace.lock);
  settle(join(to,policy.manifest));lockWithinV1(readFileSync(join(to,policy.lock),"utf8"),workspace.lock);
  holdMirrorV1(temporary);
  try{renameSync(temporary,final);}catch(error){if(!existsSync(final))throw error;rmSync(temporary,{recursive:true,force:true});holdMirrorV1(final);}
  writeFileSync(marker,workspace.digest);
 }catch(error){rmSync(temporary,{recursive:true,force:true});throw error;}
 collect(directory,name);
 return {root:final,manifest};
}

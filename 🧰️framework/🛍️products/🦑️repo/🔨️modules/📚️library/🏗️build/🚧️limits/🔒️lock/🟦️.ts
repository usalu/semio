import {existsSync,readdirSync} from "node:fs";
import {join,posix} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {readLimitsFileV1} from "../📁️inventory/🟦️.ts";
import {cargoLockMemberManifestsV1} from "../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/members.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🔒️ One difference between a `Cargo.toml` and the `Cargo.lock` that must resolve it: a typed code, the manifest, the item and the facts a message names. */
export type LockFindingV1=Readonly<{code:"missing"|"member"|"version"|"dependency"|"stale"|"requirement"|"manifest"|"workspace-dependency"|"member-duplicate"|"path";file:string;item:string;detail:Readonly<Record<string,string|number>>}>;
/** 🔌️ The seams of the lock check; tests replace the TOML reader. */
export type LockPortsV1=Readonly<{toml?:(text:string)=>unknown;holders?:readonly string[];read?:(path:string)=>Uint8Array|null}>;

type Table=Record<string,unknown>;
type Version=readonly [number,number,number,string];
const rules=policy.lock;
const SECTIONS=["dependencies","dev-dependencies","build-dependencies"] as const;
const table=(value:unknown):Table|undefined=>typeof value==="object"&&value!==null&&!Array.isArray(value)?value as Table:undefined;
const text=(value:unknown):string|undefined=>typeof value==="string"?value:undefined;
const bunToml=(source:string):unknown=>(globalThis as unknown as {Bun:{TOML:{parse:(text:string)=>unknown}}}).Bun.TOML.parse(source);

/** 🔢️ Parses `major.minor.patch[-pre][+build]`; `undefined` when it is no full version. */
export function lockVersionV1(value:string):Version|undefined{
 const match=/^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$/u.exec(value.trim());
 return match===null?undefined:[Number(match[1]),Number(match[2]),Number(match[3]),match[4]??""];
}

const order=(left:Version,right:Version):number=>{
 for(let at=0;at<3;at++){const difference=(left[at] as number)-(right[at] as number);if(difference!==0)return difference<0?-1:1;}
 if(left[3]===right[3])return 0;
 if(left[3]==="")return 1;
 if(right[3]==="")return -1;
 return left[3]<right[3]?-1:1;
};

type Comparator=Readonly<{test:(version:Version)=>boolean;anchor?:Version}>;
const comparator=(source:string):Comparator|undefined=>{
 const match=/^(\^|~|=|>=|<=|>|<)?\s*([0-9]+|[*xX])(?:\.([0-9]+|[*xX]))?(?:\.([0-9]+|[*xX]))?(?:-([0-9A-Za-z.-]+))?$/u.exec(source.trim());
 if(match===null)return undefined;
 const parts:number[]=[];
 for(const raw of [match[2],match[3],match[4]]){if(raw===undefined||/[*xX]/u.test(raw))break;parts.push(Number(raw));}
 const operator=match[1]??"^",pre=match[5]??"",floor:Version=[parts[0]??0,parts[1]??0,parts[2]??0,pre],size=parts.length;
 if(size===0)return {test:()=>true};
 const next=(major:number,minor:number,patch:number):Version=>[major,minor,patch,""];
 const bump:Version=size===1?next(floor[0]+1,0,0):size===2?next(floor[0],floor[1]+1,0):next(floor[0],floor[1],floor[2]+1);
 const caret:Version=floor[0]>0||size===1?next(floor[0]+1,0,0):floor[1]>0||size===2?next(0,floor[1]+1,0):next(0,0,floor[2]+1);
 const tilde:Version=size===1?next(floor[0]+1,0,0):next(floor[0],floor[1]+1,0);
 const anchor=size===3?floor:undefined,ok=(test:(version:Version)=>boolean):Comparator=>({test,...anchor===undefined?{}:{anchor}});
 if(match[1]===undefined&&(match[2]==="*"||[match[3],match[4]].some(raw=>raw!==undefined&&/[*xX]/u.test(raw))))return ok(version=>order(version,floor)>=0&&order(version,bump)<0);
 switch(operator){
  case "=":return ok(version=>size===3?order(version,floor)===0:order(version,floor)>=0&&order(version,bump)<0);
  case ">":return ok(version=>size===3?order(version,floor)>0:order(version,bump)>=0);
  case ">=":return ok(version=>order(version,floor)>=0);
  case "<":return ok(version=>order(version,floor)<0);
  case "<=":return ok(version=>size===3?order(version,floor)<=0:order(version,bump)<0);
  case "~":return ok(version=>order(version,floor)>=0&&order(version,tilde)<0);
  default:return ok(version=>order(version,floor)>=0&&order(version,caret)<0);
 }
};

/** ✅️ Whether a locked version satisfies a Cargo requirement: comma separated comparators (`^` the default, `~`, `=`, `>`, `>=`, `<`, `<=`, partial versions and `*` wildcards); a pre-release satisfies only a comparator that names a pre-release of the same version. `false` for a requirement it cannot read. */
export function lockSatisfiesV1(version:string,requirement:string):boolean{
 const parsed=lockVersionV1(version);
 if(parsed===undefined)return false;
 const comparators=requirement.split(",").map(comparator);
 if(comparators.some(one=>one===undefined))return false;
 const all=comparators as Comparator[];
 if(parsed[3]!==""&&!all.some(one=>one.anchor!==undefined&&one.anchor[3]!==""&&one.anchor[0]===parsed[0]&&one.anchor[1]===parsed[1]&&one.anchor[2]===parsed[2]))return false;
 return all.every(one=>one.test(parsed));
}

const unlisted=new Set(["node_modules","target",".cache",".git",".🧬semio"]);
/** 🗂️ The folders of a checkout that hold a `Cargo.lock`: every workspace whose resolution a manifest change can leave behind. */
export function lockHoldersV1(root:string):readonly string[]{
 const found:string[]=[],queue=[""];
 for(let at=queue.pop();at!==undefined;at=queue.pop())for(const entry of readdirSync(join(root,at),{withFileTypes:true})){
  if(entry.isDirectory()){if(!unlisted.has(entry.name))queue.push(posix.join(at,entry.name));}
  else if(entry.name===rules.lock)found.push(at||".");
 }
 return found.sort();
}

/** 🆕️ The lag a change would introduce: the dependency, requirement and leftover findings of the changed manifests, over every workspace that holds them, that the tree after the change has and the tree before it has not. */
export function lockIntroducedV1(before:string,after:string,manifests:readonly string[],ports:LockPortsV1={}):readonly LockFindingV1[]{
 const key=(one:LockFindingV1):string=>[one.code,one.item,one.detail.lock].join("\0"),held=new Set(lockCheckV1(before,manifests,ports).map(key));
 return lockCheckV1(after,manifests,ports).filter(one=>(["dependency","requirement","stale","version"].includes(one.code))&&!held.has(key(one)));
}

type Lock=Readonly<{packages:readonly Table[];byName:ReadonlyMap<string,readonly Table[]>}>;
const entryName=(entry:string):string=>entry.split(" ")[0]!;
const entryVersion=(entry:string):string|undefined=>entry.split(" ")[1]?.replace(/^\(.*/u,"")||undefined;

/** 🔒️ Compares every changed `Cargo.toml` with the `Cargo.lock` of its workspace without cargo, network or build: the lock must hold the package at its version, list exactly its declared dependencies (dev, build and target tables, `workspace = true` inherited, renames resolved) and hold a version that satisfies every registry requirement. A manifest that holds a `[workspace]` is checked for every member it lists and refused when its `members` name one member twice; every `path` dependency (own or inherited) is followed to its manifest, which the same lock must hold, and a path with no manifest is a finding. A workspace below an `untracked` package folder keeps its lock out of version control (`.gitignore`: nested workspace locks are never committed), so a missing lock there is no finding while an existing one is still checked. Nothing is written: the findings name the manifest, the item and the regeneration command. */
export function lockCheckV1(root:string,manifests:readonly string[],ports:LockPortsV1={}):readonly LockFindingV1[]{
 const parse=ports.toml??bunToml,findings:LockFindingV1[]=[],parsedFiles=new Map<string,Table|null>(),locks=new Map<string,Lock|null>(),reported=new Set<string>();
 const readPhysical=(file:string):unknown=>{
  const data=ports.read?ports.read(file):readLimitsFileV1(root,file,policy.limits.maximumFileBytes);
  if(data===null)throw refuseBuildV1("failed","limits.physical-cargo-input-unavailable");
  return parse(new TextDecoder().decode(data));
 };
 const read=(file:string):Table|undefined=>{
  if(!parsedFiles.has(file)){let value:Table|null=null;try{value=table(readPhysical(file))??null;}catch(error){parsedFiles.set(file,null);if(existsSync(join(root,file)))manifestError(file,String((error as Error).message??error));return undefined;}parsedFiles.set(file,value);}
  return parsedFiles.get(file)??undefined;
 };
 const manifestError=(file:string,reason:string):void=>{if(reported.has(file))return;reported.add(file);findings.push({code:"manifest",file,item:file,detail:{reason:reason.split("\n")[0]!.slice(0,160),command:command(posix.dirname(file))}});};
 const command=(workspace:string):string=>rules.command.replace("{workspace}",workspace==="."?".":workspace);
 const lockOf=(workspace:string):Lock|undefined=>{
  const file=posix.join(workspace,rules.lock);
  if(!locks.has(file)){
   let lock:Lock|null=null;
   try{const packages=((table(readPhysical(file))??{}).package as Table[]|undefined)??[],byName=new Map<string,Table[]>();for(const one of packages){const name=String(one.name),list=byName.get(name)??[];list.push(one);byName.set(name,list);}lock={packages,byName};}catch{lock=null;}
   locks.set(file,lock);
  }
  return locks.get(file)??undefined;
 };
 const workspaceOf=(file:string,manifest:Table):string=>{
  if(table(manifest.workspace)!==undefined)return posix.dirname(file);
  const explicit=text(table(manifest.package)?.workspace);
  if(explicit!==undefined)return posix.normalize(posix.join(posix.dirname(file),explicit));
  for(let directory=posix.dirname(posix.dirname(file));;directory=posix.dirname(directory)){
   const candidate=posix.join(directory,rules.manifest);
   const holder=existsSync(join(root,candidate))?read(candidate):undefined;
   if(holder!==undefined&&table(holder.workspace)!==undefined&&members(directory,holder).includes(posix.dirname(file)))return directory;
   if(directory==="."||directory==="/"||directory==="")break;
  }
  return posix.dirname(file);
 };
 const membership=new Map<string,readonly string[]>();
 const members=(workspace:string,manifest:Table):readonly string[]=>{
  let result=membership.get(workspace);
  if(result===undefined){
   result=cargoLockMemberManifestsV1(root,workspace,table(manifest.workspace)!).slice(0,rules.maximumMembers).map(path=>posix.dirname(path));
   membership.set(workspace,result);
  }
  return result;
 };
 const untracked=(workspace:string):boolean=>workspace.split("/").includes(rules.untracked);
 const checked=new Set<string>(),duplicated=new Set<string>();
 const duplicates=(file:string,holder:Table):void=>{
  if(duplicated.has(file))return;
  duplicated.add(file);
  const seen=new Set<string>();
  for(const entry of (table(holder.workspace)?.members as unknown[]|undefined)??[]){
   if(typeof entry!=="string")continue;
   const key=posix.normalize(posix.join(posix.dirname(file),entry)).replace(/\/+$/u,"");
   if(seen.has(key))findings.push({code:"member-duplicate",file,item:entry,detail:{}});
   seen.add(key);
  }
 };
 const check=(file:string,manifest:Table,workspace:string,space:Table|undefined,home:string=workspace,held=false):void=>{
  const pack=table(manifest.package);
  if(pack===undefined||checked.has(workspace+"|"+file)||checked.size>=rules.maximumMembers)return;
  checked.add(workspace+"|"+file);
  const lock=lockOf(workspace),lockFile=posix.join(workspace,rules.lock);
  if(lock===undefined){if(!untracked(workspace)&&!reported.has(lockFile)){reported.add(lockFile);findings.push({code:"missing",file,item:workspace,detail:{lock:lockFile,command:command(workspace)}});}return;}
  const owner=read(posix.join(workspace,rules.manifest)),member=posix.dirname(file)===workspace||owner!==undefined&&table(owner.workspace)!==undefined&&members(workspace,owner).includes(posix.dirname(file));
  const inherited=table(table(space?.workspace)?.package),name=String(pack.name),declared=table(pack.version)?.workspace===true?text(inherited?.version):text(pack.version);
  const candidates=(lock.byName.get(name)??[]).filter(one=>one.source===undefined),entry=candidates.find(one=>one.version===declared)??candidates[0];
  if(entry===undefined){if(member||held)findings.push({code:"member",file,item:name,detail:{version:declared??"?",lock:lockFile,command:command(workspace)}});return;}
  if(declared!==undefined&&entry.version!==declared){findings.push({code:"version",file,item:name,detail:{version:declared,locked:String(entry.version),lock:lockFile,command:command(workspace)}});return;}
  const shared=table(table(space?.workspace)?.dependencies),want=new Map<string,{section:string;required:boolean;requirement?:string}>(),paths:{dependency:string;path:string;from:string}[]=[];
  const collect=(owner:Table|undefined,prefix:string):void=>{
   for(const section of SECTIONS)for(const [key,value] of Object.entries(table(owner?.[section])??{})){
    const own=table(value)??{version:value};
    let spec=own;
    if(spec.workspace===true){
     const base=shared?.[key];
     if(base===undefined){findings.push({code:"workspace-dependency",file,item:`${name} -> ${key}`,detail:{dependency:key,workspace:home==="."?rules.manifest:posix.join(home,rules.manifest)}});want.set(text(spec.package)??key,{section:prefix+section,required:false});continue;}
     spec={...table(base)??{version:base},...spec};
    }
    const real=text(spec.package)??key;
    if(text(spec.path)!==undefined)paths.push({dependency:real,path:text(spec.path)!,from:text(own.path)!==undefined?posix.dirname(file):home});
    const requirement=spec.path===undefined&&spec.git===undefined?text(spec.version):undefined;
    want.set(real,{section:prefix+section,required:want.get(real)?.required===true||section!=="dev-dependencies"&&spec.optional!==true,...requirement===undefined?{}:{requirement}});
   }
  };
  collect(manifest,"");
  for(const [target,value] of Object.entries(table(manifest.target)??{}))collect(table(value),`target.${target}.`);
  const listed=new Map<string,string>();
  for(const row of (entry.dependencies as string[]|undefined)??[])listed.set(entryName(row),row);
  for(const [dependency,fact] of want){
   const row=listed.get(dependency);
   if(row===undefined){if(member||fact.required)findings.push({code:"dependency",file,item:`${name} -> ${dependency}`,detail:{package:name,dependency,section:fact.section,lock:lockFile,command:command(workspace)}});continue;}
   if(fact.requirement===undefined)continue;
   const chosen=entryVersion(row),versions=chosen!==undefined?[chosen]:(lock.byName.get(dependency)??[]).map(one=>String(one.version));
   if(versions.length>0&&!versions.some(version=>lockSatisfiesV1(version,fact.requirement!)))findings.push({code:"requirement",file,item:`${name} -> ${dependency}`,detail:{package:name,dependency,requirement:fact.requirement,locked:versions.join(", "),lock:lockFile,command:command(workspace)}});
  }
  for(const dependency of listed.keys())if(!want.has(dependency))findings.push({code:"stale",file,item:`${name} -> ${dependency}`,detail:{package:name,dependency,lock:lockFile,command:command(workspace)}});
  for(const {dependency,path,from} of paths){
   const target=posix.join(from,path),nestedFile=posix.join(target,rules.manifest);
   if(target===".."||target.startsWith("../"))continue;
   const nested=read(nestedFile);
   if(nested===undefined){if(!existsSync(join(root,nestedFile)))findings.push({code:"path",file,item:`${name} -> ${dependency}`,detail:{package:name,dependency,path,target:nestedFile}});continue;}
   const nestedHome=workspaceOf(nestedFile,nested);
   check(nestedFile,nested,workspace,table(nested.workspace)!==undefined?nested:read(posix.join(nestedHome,rules.manifest)),nestedHome,member||want.get(dependency)?.required===true);
  }
 };
 for(const file of [...new Set(manifests)].sort()){
  const manifest=read(file);
  if(manifest===undefined)continue;
  const workspace=workspaceOf(file,manifest),space=table(manifest.workspace)!==undefined?manifest:read(posix.join(workspace,rules.manifest));
  if(space!==undefined)duplicates(table(manifest.workspace)!==undefined?file:posix.join(workspace,rules.manifest),space);
  check(file,manifest,workspace,space);
  if(table(manifest.workspace)!==undefined)for(const directory of members(workspace,manifest)){const path=posix.join(directory,rules.manifest),member=read(path);if(member!==undefined)check(path,member,workspace,manifest);}
 }
 for(const file of ports.holders?.length?[...new Set(manifests)].sort():[]){
  const manifest=read(file),name=text(table(manifest?.package)?.name);
  if(manifest===undefined||name===undefined)continue;
  const home=workspaceOf(file,manifest),space=table(manifest.workspace)!==undefined?manifest:read(posix.join(home,rules.manifest));
  for(const holder of ports.holders!)if(lockOf(holder)?.byName.get(name)?.some(one=>one.source===undefined))check(file,manifest,holder,space,home);
 }
 return findings;
}

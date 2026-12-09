#!/usr/bin/env bun
/** 🔒️ Checks that every Cargo.lock agrees with its manifests without downloading: members, path crates, declared against locked dependencies, dangling references. */
import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";

type Table=Record<string,any>;
type Manifest=Readonly<{path:string;name:string|undefined;member:boolean;declared:Set<string>;required:Set<string>}>;

const DEPENDENCY_TABLES=["dependencies","dev-dependencies","build-dependencies"] as const;
const parsed=new Map<string,Table>();
const read=(path:string):Table=>parsed.get(path)??parsed.set(path,Bun.TOML.parse(readFileSync(path,"utf8")) as Table).get(path)!;

const expand=(directory:string,pattern:string):string[]=>{
 const parts=pattern.split("/");
 let current=[directory];
 for(const part of parts){
  const next:string[]=[];
  for(const base of current){
   if(part.includes("*")){
    const expression=new RegExp("^"+part.replace(/[.+^${}()|[\]\\]/gu,"\\$&").replace(/\*/gu,".*")+"$","u");
    if(existsSync(base)&&statSync(base).isDirectory())for(const entry of readdirSync(base))if(expression.test(entry))next.push(join(base,entry));
   }else next.push(join(base,part));
  }
  current=next;
 }
 return current;
};

const workspaceOf=(manifestPath:string,manifest:Table):{directory:string;dependencies:Table}|undefined=>{
 const declared=manifest.package?.workspace;
 const candidates=typeof declared==="string"?[resolve(dirname(manifestPath),declared)]:ancestors(dirname(manifestPath));
 for(const directory of candidates){
  const path=join(directory,"Cargo.toml");
  if(!existsSync(path))continue;
  const parsed=path===manifestPath?manifest:read(path);
  if(parsed.workspace!==undefined)return{directory,dependencies:parsed.workspace.dependencies??{}};
 }
 return undefined;
};
const ancestors=(start:string):string[]=>{const result:string[]=[];for(let current=start;;current=dirname(current)){result.push(current);if(dirname(current)===current)return result;}};

const traverse=(root:string):Map<string,Manifest>=>{
 const found=new Map<string,Manifest>(),seen=new Set<string>(),members=new Set<string>();
 const visit=(manifestPath:string,member:boolean):void=>{
  const key=resolve(manifestPath);
  if(!existsSync(key))return;
  if(seen.has(key)){if(member&&!members.has(key)){members.add(key);const previous=found.get([...found.keys()].find(name=>found.get(name)!.path===key)??"");if(previous!==undefined)found.set(previous.name!,{...previous,member:true,...declaredOf(key,true)});}return;}
  seen.add(key);
  if(member)members.add(key);
  const manifest=read(key),directory=dirname(key);
  for(const spec of dependencySpecs(key,manifest))if(spec.path!==undefined)visit(join(spec.path,"Cargo.toml"),false);
  if(typeof manifest.package?.name==="string")found.set(manifest.package.name,{path:key,name:manifest.package.name,member,...declaredOf(key,member)});
  const workspace=manifest.workspace;
  if(workspace!==undefined){
   const excluded=new Set<string>((workspace.exclude??[]).flatMap((pattern:string)=>expand(directory,pattern).map(path=>resolve(path))));
   if(member||key===resolve(join(root,"Cargo.toml")))for(const pattern of workspace.members??[])for(const entry of expand(directory,pattern))if(!pattern.includes("*")||!excluded.has(resolve(entry)))visit(join(entry,"Cargo.toml"),true);
   for(const spec of Object.values<any>(workspace.dependencies??{}))if(spec!==null&&typeof spec==="object"&&typeof spec.path==="string")visit(join(directory,spec.path,"Cargo.toml"),false);
  }
  for(const entries of Object.values<Table>(manifest.patch??{}))for(const spec of Object.values<any>(entries))if(typeof spec?.path==="string")visit(join(directory,spec.path,"Cargo.toml"),false);
 };
 const declaredOf=(manifestPath:string,member:boolean):{declared:Set<string>;required:Set<string>}=>{
  const declared=new Set<string>(),required=new Set<string>();
  for(const spec of dependencySpecs(manifestPath,read(manifestPath)))if(member||spec.table!=="dev-dependencies"){declared.add(spec.name);if(member||!spec.optional)required.add(spec.name);}
  return{declared,required};
 };
 visit(join(root,"Cargo.toml"),true);
 return found;
};

const dependencySpecs=(manifestPath:string,manifest:Table):{name:string;table:string;path:string|undefined;optional:boolean}[]=>{
 const directory=dirname(manifestPath),workspace=workspaceOf(manifestPath,manifest),result:{name:string;table:string;path:string|undefined;optional:boolean}[]=[],sections:Table[]=[manifest];
 for(const target of Object.values<Table>(manifest.target??{}))sections.push(target);
 for(const section of sections)for(const table of DEPENDENCY_TABLES)for(const [key,spec] of Object.entries<any>(section[table]??{})){
  let name=key,path:string|undefined;
  const own=spec!==null&&typeof spec==="object"?spec:{};
  if(typeof own.package==="string")name=own.package;
  if(typeof own.path==="string")path=join(directory,own.path);
  if(own.workspace===true&&workspace!==undefined){
   const shared=workspace.dependencies[key];
   if(shared!==null&&typeof shared==="object"){
    if(typeof shared.package==="string")name=shared.package;
    if(typeof shared.path==="string")path=join(workspace.directory,shared.path);
   }
  }
  result.push({name,table,path,optional:own.optional===true});
 }
 return result;
};

const check=(lockPath:string):string[]=>{
 const root=dirname(lockPath),problems:string[]=[],lock=read(lockPath),packages:Table[]=lock.package??[];
 const byName=new Map<string,Table[]>();
 for(const entry of packages)(byName.get(entry.name)??byName.set(entry.name,[]).get(entry.name)!).push(entry);
 const manifests=traverse(root);
 const lockedLocal=new Set<string>();
 for(const entry of packages){
  for(const reference of entry.dependencies??[]){
   const [name,version]=(reference as string).split(" "),candidates=byName.get(name!)??[];
   if(candidates.length===0||(version!==undefined&&!candidates.some(candidate=>candidate.version===version)))problems.push(`dangling: ${entry.name} -> ${reference}`);
  }
  if(entry.source!==undefined)continue;
  lockedLocal.add(entry.name);
  const manifest=manifests.get(entry.name);
  if(manifest===undefined){problems.push(`locked path crate without manifest: ${entry.name}`);continue;}
  const locked=new Set<string>((entry.dependencies??[]).map((reference:string)=>reference.split(" ")[0]!));
  for(const name of manifest.required)if(!locked.has(name))problems.push(`missing in lock: ${entry.name} -> ${name} (${relative(root,manifest.path)})`);
  for(const name of locked)if(!manifest.declared.has(name))problems.push(`extra in lock: ${entry.name} -> ${name} (${relative(root,manifest.path)})`);
 }
 for(const [name,manifest] of manifests)if(manifest.member&&!lockedLocal.has(name))problems.push(`manifest crate absent from lock: ${name} (${relative(root,manifests.get(name)!.path)})`);
 return problems;
};

const locks=process.argv.slice(2);
let failed=0;
for(const lock of locks){
 let problems:string[];
 try{problems=check(resolve(lock));}catch(error){problems=[`unreadable: ${(error as Error).message}`];}
 if(problems.length===0)console.log(`OK   ${lock}`);
 else{failed++;console.log(`FAIL ${lock}`);for(const problem of problems.slice(0,500))console.log(`       ${problem}`);if(problems.length>12)console.log(`       ... ${problems.length-12} more`);}
}
console.log(`${locks.length-failed} ok, ${failed} failed of ${locks.length}`);
process.exit(failed===0?0:1);

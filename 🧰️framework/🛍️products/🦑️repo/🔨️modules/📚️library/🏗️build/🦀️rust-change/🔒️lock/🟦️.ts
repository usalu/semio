import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";

/** 🔒️ One `[[package]]` of a `Cargo.lock`: its id (`name version (source)` as the lock writes a dependency edge), the content that decides how it builds (version, source, checksum) and the ids it resolves to. */
export type RustLockPackageV1=Readonly<{id:string;name:string;version:string;source:string;checksum:string;needs:readonly string[]}>;

const quoted=/"((?:[^"\\]|\\.)*)"/gu;
const unquote=(text:string):string=>text.replace(/\\(.)/gu,"$1");

/** 🔒️ Reads the `[[package]]` entries of a `Cargo.lock` text line by line (the lock format is closed: scalar keys, a `dependencies` array of strings); every dependency edge (`name`, `name version`, `name version (source)`) is resolved to the id of the package it names. Unknown tables end the package list. */
export function rustLockPackagesV1(text:string):readonly RustLockPackageV1[]{
 const rows:{name:string;version:string;source:string;checksum:string;refs:string[]}[]=[];
 let row:(typeof rows)[number]|undefined,inside=false;
 for(const raw of text.split("\n")){
  const line=raw.trim();
  if(line==="[[package]]"){row={name:"",version:"",source:"",checksum:"",refs:[]};rows.push(row);inside=false;continue;}
  if(line.startsWith("[")){row=undefined;inside=false;continue;}
  if(row===undefined||line===""||line.startsWith("#"))continue;
  if(inside){for(const match of line.matchAll(quoted))row.refs.push(unquote(match[1]!));if(line.includes("]"))inside=false;continue;}
  const split=line.indexOf("=");
  if(split<0)continue;
  const key=line.slice(0,split).trim(),value=line.slice(split+1).trim();
  if(key==="dependencies"){for(const match of value.matchAll(quoted))row.refs.push(unquote(match[1]!));inside=!value.includes("]");continue;}
  const scalar=value.startsWith('"')?unquote(value.slice(1,value.lastIndexOf('"'))):value;
  if(key==="name")row.name=scalar;else if(key==="version")row.version=scalar;else if(key==="source")row.source=scalar;else if(key==="checksum")row.checksum=scalar;
 }
 const identity=(row:(typeof rows)[number]):string=>row.name+" "+row.version+(row.source===""?"":" ("+row.source+")");
 const byName=new Map<string,typeof rows>();
 for(const entry of rows)byName.set(entry.name,[...byName.get(entry.name)??[],entry]);
 const resolve=(ref:string):readonly string[]=>{
  const match=/^(\S+)(?: (\S+))?(?: \((.*)\))?$/u.exec(ref);
  if(match===null)return [ref];
  const found=(byName.get(match[1]!)??[]).filter(entry=>(match[2]===undefined||entry.version===match[2])&&(match[3]===undefined||entry.source===match[3]));
  return found.length===0?[ref]:found.map(identity);
 };
 return rows.map(entry=>({id:identity(entry),name:entry.name,version:entry.version,source:entry.source,checksum:entry.checksum,needs:Object.freeze([...new Set(entry.refs.flatMap(resolve))].sort())}));
}

/** 🔒️ The ids of the packages whose entry differs between two lock texts, or that exist in only one of them (`null` is an absent lock): a changed version, source, checksum or resolved dependency list. */
export function rustLockChangedV1(base:string|null,staged:string|null):ReadonlySet<string>{
 const signature=(row:RustLockPackageV1):string=>[row.version,row.source,row.checksum,...row.needs].join("\0");
 const one=new Map((base===null?[]:rustLockPackagesV1(base)).map(row=>[row.id,signature(row)] as const)),two=new Map((staged===null?[]:rustLockPackagesV1(staged)).map(row=>[row.id,signature(row)] as const)),changed=new Set<string>();
 for(const [id,value] of two)if(one.get(id)!==value)changed.add(id);
 for(const id of one.keys())if(!two.has(id))changed.add(id);
 return changed;
}

/** 🔒️ The members whose resolved dependency set changed between two lock texts: the members whose own `[[package]]` entry changed, and the members that reach a changed package through packages that are not members (a registry or git package, which never reaches back into the workspace's own sources). A changed member is not expanded to its dependents here: the Rust gate follows them from the touched crates (`rustScopeV1`, mode `closure`), so every dependent is checked once and none is missed. Cut to the given workspace members, sorted, each once. */
export function rustLockSelectionV1(base:string|null,staged:string|null,members:Iterable<string>):readonly string[]{
 const wanted=new Set(members),reverse=new Map<string,string[]>(),names=new Map<string,string>();
 for(const text of [base,staged])if(text!==null)for(const row of rustLockPackagesV1(text)){names.set(row.id,row.name);for(const need of row.needs)reverse.set(need,[...reverse.get(need)??[],row.id]);}
 const isMember=(id:string):boolean=>wanted.has(names.get(id)??""),seen=new Set(rustLockChangedV1(base,staged)),frontier=[...seen].filter(id=>!isMember(id));
 for(let id=frontier.pop();id!==undefined;id=frontier.pop())for(const user of reverse.get(id)??[])if(!seen.has(user)){seen.add(user);if(!isMember(user))frontier.push(user);}
 return Object.freeze([...new Set([...seen].filter(isMember).map(id=>names.get(id)!))].sort());
}

const own=["workspace","package","dependencies","dev-dependencies","build-dependencies","target","features","lib","bin","test","bench","example"] as const;
const table=(value:unknown):Record<string,any>=>typeof value==="object"&&value!==null&&!Array.isArray(value)?value as Record<string,any>:{};
const stable=(value:unknown):string=>JSON.stringify(value,(_key,item)=>typeof item==="object"&&item!==null&&!Array.isArray(item)?Object.fromEntries(Object.entries(item).sort((a,b)=>a[0]<b[0]?-1:1)):item);

/** 🔒️ The members a workspace manifest edit reaches, when the edit is confined to `[workspace.dependencies]`, `members`, `exclude` and the manifest's own package tables: the members that inherit (`name.workspace = true`) a changed or removed workspace dependency, given each member's inherited dependency keys. `undefined` when another table moved (`workspace.package`, `lints`, `profile`, `patch`, an unreadable text), because then every member is reached. */
export function rustWorkspaceSelectionV1(base:string|null,staged:string|null,inherits:ReadonlyMap<string,ReadonlySet<string>>):readonly string[]|undefined{
 let one:Record<string,any>,two:Record<string,any>;
 try{one=base===null?{}:table(runtimeParseTomlV1(base));two=staged===null?{}:table(runtimeParseTomlV1(staged));}catch{return undefined;}
 const rest=(doc:Record<string,any>):unknown=>{const copy:Record<string,any>={...doc},space={...table(doc.workspace)};for(const key of own)delete copy[key];delete space.dependencies;delete space.members;delete space.exclude;delete space["default-members"];return {copy,space};};
 if(stable(rest(one))!==stable(rest(two)))return undefined;
 const was=table(table(one.workspace).dependencies),now=table(table(two.workspace).dependencies),moved=new Set([...new Set([...Object.keys(was),...Object.keys(now)])].filter(key=>stable(was[key])!==stable(now[key])));
 return Object.freeze([...inherits].filter(([,keys])=>[...keys].some(key=>moved.has(key))).map(([crate])=>crate).sort());
}

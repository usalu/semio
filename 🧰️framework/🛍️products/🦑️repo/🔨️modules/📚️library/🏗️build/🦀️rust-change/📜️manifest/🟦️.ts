import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";

type TomlTableV1=Readonly<Record<string,unknown>>;
const table=(value:unknown):TomlTableV1=>typeof value==="object"&&value!==null&&!Array.isArray(value)?value as TomlTableV1:{};
const canonical=(value:unknown):string=>Array.isArray(value)?"["+value.map(canonical).join(",")+"]":typeof value==="object"&&value!==null?"{"+Object.keys(value).sort().map(key=>JSON.stringify(key)+":"+canonical((value as TomlTableV1)[key])).join(",")+"}":String(JSON.stringify(value));
const plain=(value:unknown):boolean=>{const row=table(value);return typeof row.path==="string"&&Object.keys(row).every(key=>key==="path"||key==="version");};

/** 📜️ Whether a dependant can observe an edit of a crate manifest: `false` only when every difference is a plain path dependency (`path`, optionally `version`, nothing else) added to or removed from a dependency table (also under `target.*`) and everything else (package, features, lib and bin targets, build, links, workspace, patch, profiles) is equal. A dependency list is not part of what a dependant compiles against, so such an edit checks the crate itself alone. An absent, unreadable or otherwise changed manifest, a changed entry, a registry, optional, renamed, inherited or feature carrying entry is observable.
 * @see https://doc.rust-lang.org/cargo/reference/manifest.html */
export function rustManifestObservableV1(before:string|null,after:string|null,dependencyTables:readonly string[]):boolean{
 if(before===null||after===null)return true;
 let one:TomlTableV1,two:TomlTableV1;
 try{one=table(runtimeParseTomlV1(before));two=table(runtimeParseTomlV1(after));}catch{return true;}
 const rest=(document:TomlTableV1):TomlTableV1=>{
  const copy:Record<string,unknown>={...document},targets:Record<string,unknown>={};
  for(const name of dependencyTables)delete copy[name];
  for(const [configuration,value] of Object.entries(table(copy.target))){const row:Record<string,unknown>={...table(value)};for(const name of dependencyTables)delete row[name];if(Object.keys(row).length>0)targets[configuration]=row;}
  if(Object.keys(targets).length>0)copy.target=targets;else delete copy.target;
  return copy;
 };
 if(canonical(rest(one))!==canonical(rest(two)))return true;
 const tables=(document:TomlTableV1):readonly (readonly [string,TomlTableV1])[]=>[...dependencyTables.map(name=>[name,table(document[name])] as const),...Object.entries(table(document.target)).flatMap(([configuration,value])=>dependencyTables.map(name=>[configuration+"\0"+name,table(table(value)[name])] as const))];
 const was=new Map(tables(one)),now=new Map(tables(two));
 for(const name of new Set([...was.keys(),...now.keys()])){
  const left=was.get(name)??{},right=now.get(name)??{};
  for(const key of new Set([...Object.keys(left),...Object.keys(right)])){
   const a=left[key],b=right[key];
   if(canonical(a)===canonical(b))continue;
   if(a!==undefined&&b!==undefined)return true;
   if(!plain(a??b))return true;
  }
 }
 return false;
}

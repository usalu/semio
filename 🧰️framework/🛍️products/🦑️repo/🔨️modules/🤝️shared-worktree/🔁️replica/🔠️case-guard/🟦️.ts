import {foldNameV1} from "../../🚧️boundary/🟦️.ts";
import {randomUUID} from "node:crypto";
import {readdir,rename} from "node:fs/promises";
import {join} from "node:path";
import texts from "./📖️texts/🔣️.json" with {type:"json"};

/** 🔠️ The case-insensitive key of a path: the checked-in fold of the boundary (NFC, the Unicode case-fold table, NFC again), so that spellings that a case-insensitive filesystem cannot hold side by side collide.
 * @see ../../../../../../🔨️modules/📁️filesystem/📂️paths/🔤️fold/🔣️.json */
export const foldPathV1=(path:string):string=>foldNameV1(path);

/** 🔠️ The live spelling `path` collides with: a path of `live` that differs from it only by letter case; `undefined` when there is none (the path itself is never its own twin). */
export function caseTwinV1(path:string,live:ReadonlyMap<string,string>):string|undefined{
 const twin=live.get(foldPathV1(path));
 return twin!==undefined&&twin!==path?twin:undefined;
}

/** 🔠️ The folded index of live paths: fold key to spelling; a path whose fold is already taken keeps the first spelling. */
export function foldedIndexV1(paths:Iterable<string>):Map<string,string>{
 const index=new Map<string,string>();
 for(const path of paths){const key=foldPathV1(path);if(!index.has(key))index.set(key,path);}
 return index;
}

/** 🔠️ A typed finding of the guard in both languages. */
export type CaseCollisionFindingV1=Readonly<{version:1;kind:"case-collision";path:string;twin:string;en:string;de:string}>;

/** 🔠️ The finding for a refused put of `path` beside its live `twin`. */
export function caseCollisionFindingV1(path:string,twin:string):CaseCollisionFindingV1{
 const message=texts.messages["finding.case-collision"],fill=(text:string):string=>text.replace("{path}",path).replace("{twin}",twin);
 return {version:1,kind:"case-collision",path,twin,en:fill(message.en),de:fill(message.de)};
}

/** 🔠️ One rename of a case-only plan: in `directory` (relative, "" for the root) the entry `from` becomes `to`. */
export type CaseRenameStepV1=Readonly<{directory:string;from:string;to:string}>;

/** 🔠️ The renames that make the disk spell `target` exactly as given: walking its components from the root, a component that is listed under another spelling of the same fold is renamed (a directory renames the whole subtree below it in one step), a component that is listed exactly is kept, a component nothing lists ends the walk. Pure over `listing`; the Rust twin reads the same vectors.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json */
export async function caseRenamePlanV1(target:string,listing:(directory:string)=>Promise<readonly string[]>|readonly string[]):Promise<CaseRenameStepV1[]>{
 const steps:CaseRenameStepV1[]=[];
 let directory="",held="";
 const below=(base:string,name:string):string=>base===""?name:`${base}/${name}`;
 for(const component of target.split("/")){
  const names=await listing(held);
  let name=component;
  if(!names.includes(component)){
   const key=foldPathV1(component),found=names.find(item=>foldPathV1(item)===key);
   if(found===undefined)break;
   steps.push({directory,from:found,to:component});
   name=found;
  }
  directory=below(directory,component);held=below(held,name);
 }
 return steps;
}

/** 🔠️ Renames what the disk holds under another spelling of `target` to the spelling of `target`, every step through a temporary name in the same directory (the two renames of the case-only change a case-insensitive disk needs); returns the steps done. */
export async function renameCaseV1(root:string,target:string):Promise<CaseRenameStepV1[]>{
 const plan=await caseRenamePlanV1(target,directory=>readdir(join(root,...directory.split("/").filter(part=>part!==""))).catch(()=>[] as string[]));
 for(const step of plan){
  const parent=join(root,...step.directory.split("/").filter(part=>part!==""));
  const temporary=join(parent,`.${randomUUID()}.case-rename`);
  await rename(join(parent,step.from),temporary);
  await rename(temporary,join(parent,step.to));
 }
 return plan;
}

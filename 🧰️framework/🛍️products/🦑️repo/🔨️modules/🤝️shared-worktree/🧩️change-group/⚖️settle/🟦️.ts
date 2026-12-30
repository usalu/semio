/** ⚖️ The verdict on one held save before the daemon would apply it by age: live may already hold it, a merge may carry both, or it is put aside. Pure: the parser of definitions is given.
 * @see ./🧬️schema/🔣️.json
 * @see ./🗄️pass/🟦️.ts */
import {excludedPathV1,missingHalvesV1,resolveReferenceV1,type SourceFactsV1,type TreeViewV1} from "../../🧩️missing-half/🟦️.ts";
import {compileIgnoreV1,sharedV1} from "../../🚧️boundary/🟦️.ts";
import {mergeTextV1} from "../../🔁️replica/🔀️merge/🟦️.ts";
import schema from "./🧬️schema/🔣️.json";
import texts from "./📖️texts/🔣️.json";

export const SETTLE_POLICY_V1=Object.freeze(schema.definitions.Policy.const);
export type SettleVerdictV1=Readonly<{verdict:"skip"|"reserved"|"wait"|"contained"|"merge"|"needs-other"|"park";reason:string;merged?:Uint8Array}>;
/** 🔬️ The names a text defines, each with its scope, one entry per definition; `undefined` when it does not parse, `null` for a type nothing can check. */
export type SettleDefinitionsV1=(path:string,text:string)=>readonly string[]|undefined|null;

/** 🗣️ One text of the settling pass with its placeholders filled, in English and German. */
export function settleTextV1(key:keyof typeof texts,values:Readonly<Record<string,string>>):Readonly<{en:string;de:string}>{
 const fill=(text:string):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??`{${name}}`);
 return{en:fill(texts[key].en),de:fill(texts[key].de)};
}

const counted=(rows:readonly string[]):Map<string,number>=>rows.reduce((map,row)=>map.set(row,(map.get(row)??0)+1),new Map<string,number>());
const same=(left:Uint8Array,right:Uint8Array):boolean=>Buffer.compare(left,right)===0;

const plain=(path:string):string=>path.normalize("NFC").replaceAll("\uFE0F","");
/** 🔒️ Whether a path is left to a person: a file of the policy, or anything below a folder of it. The pass never writes or re-asserts it. */
export const settleReservedV1=(path:string):boolean=>SETTLE_POLICY_V1.reservedPaths.some(entry=>entry.endsWith("/")?plain(path).startsWith(plain(entry)):plain(path)===plain(entry));

/** ⏱️ When a verdict is acted on: a merge and a contained save once the save is no longer young, a parked one only shortly before the daemon would apply it, and at once when that time has passed. */
export function settlePlanV1(verdict:SettleVerdictV1["verdict"],clockMs:number,nowMs:number):Readonly<{atMs:number;now:boolean}>{
 const first=clockMs+(verdict==="park"||verdict==="needs-other"?SETTLE_POLICY_V1.dueMilliseconds-SETTLE_POLICY_V1.parkBeforeDueMilliseconds:SETTLE_POLICY_V1.youngMilliseconds);
 return{atMs:Math.max(first,nowMs),now:nowMs>=first};
}

/** 🧩️ What one text of a file needs that the tree does not offer: `file` or `file#name`. Rust modules count as their two possible files. */
function lacksV1(path:string,text:string,view:TreeViewV1,facts:SourceFactsV1):readonly string[]{
 const own:TreeViewV1={text:other=>other===path?text:view.text(other)};
 const found=missingHalvesV1([path],own,facts).flatMap(row=>row.names.length===0?[row.path]:row.names.map(name=>`${row.path}#${name}`));
 if(!path.endsWith(".rs"))return found;
 const base=/(?:^|\/)(?:lib|main|mod|🦀️)\.rs$/u.test(path)?"":`${path.slice(path.lastIndexOf("/")+1,-3)}/`,code=text.replace(/\/\/[^\n]*|\/\*[\s\S]*?\*\//gu,"");
 for(const match of code.matchAll(/(?<!\]\s{0,8}(?:pub(?:\([^)]*\))?\s+)?)\bmod\s+(\w+)\s*;/gu)){
  const forms=[`${base}${match[1]}.rs`,`${base}${match[1]}/mod.rs`].flatMap(form=>resolveReferenceV1(path,form)??[]);
  if(forms.every(form=>own.text(form)===undefined))found.push(forms[0]!);
 }
 return found;
}

/** 🆕️ What a merged text newly needs: what it lacks on the tree that live's present text of the same file does not lack already. */
export function settleNeedsV1(path:string,merged:string,view:TreeViewV1,facts:SourceFactsV1):readonly string[]{
 const before=view.text(path),had=new Set(before===undefined?[]:lacksV1(path,before,view,facts));
 return [...new Set(lacksV1(path,merged,view,facts).filter(need=>!had.has(need)))].sort();
}

/** ➕️ The lines a side adds to the base, at most the shown number. */
export function settleAddedV1(base:Uint8Array,side:Uint8Array):readonly string[]{
 const old=counted(Buffer.from(base).toString("utf8").split("\n"));
 return [...counted(Buffer.from(side).toString("utf8").split("\n"))].flatMap(([line,count])=>count>(old.get(line)??0)&&line.trim()!==""?[line]:[]).slice(0,SETTLE_POLICY_V1.shownLines);
}

type LockPackageV1=Readonly<{name:string;version?:string;source?:string;dependencies?:readonly string[]}>;

const tomlV1=(text:string|undefined):Record<string,any>|undefined=>{try{return text===undefined?undefined:Bun.TOML.parse(text) as Record<string,any>;}catch{return undefined;}};
const tablesV1=(manifest:Record<string,any>):Record<string,any>[]=>[manifest,...Object.values(manifest.target??{})].flatMap((owner:any)=>[owner?.dependencies,owner?.["dev-dependencies"],owner?.["build-dependencies"]]).filter(table=>table!==undefined);

/** 📦️ The dependency names of every path package of a workspace, found from its members and their path dependencies; `undefined` without a readable workspace manifest. */
function declaredV1(folder:string,tree:TreeViewV1):ReadonlyMap<string,ReadonlySet<string>>|undefined{
 const at=(from:string,reference:string):string|undefined=>resolveReferenceV1(from,`${reference}/Cargo.toml`),top=`${folder===""?"":`${folder}/`}Cargo.toml`,root=tomlV1(tree.text(top));
 if(root===undefined)return undefined;
 const shared=(root.workspace?.dependencies??{}) as Record<string,any>,declared=new Map<string,ReadonlySet<string>>(),seen=new Set<string>();
 const todo=[top,...((root.workspace?.members??[]) as string[]).flatMap(member=>member.includes("*")?[]:at(top,member)??[]),...Object.values(shared).flatMap(row=>typeof row?.path==="string"?at(top,row.path)??[]:[])];
 for(let path=todo.pop();path!==undefined;path=todo.pop()){
  if(seen.has(path))continue;
  seen.add(path);
  const manifest=tomlV1(tree.text(path));
  if(manifest===undefined)continue;
  const names=new Set<string>();
  for(const table of tablesV1(manifest))for(const[key,row]of Object.entries(table) as [string,any][]){
   names.add((row?.workspace===true?shared[key]?.package:row?.package)??key);
   if(typeof row?.path==="string"){const next=at(path,row.path);if(next!==undefined)todo.push(next);}
  }
  if(typeof manifest.package?.name==="string")declared.set(manifest.package.name,names);
 }
 return declared;
}

/** 🔒️ Why a merged `Cargo.lock` is not to be written, `undefined` when it may: it parses, holds no package twice, and every dependency name it newly gives a package stands in that package's manifest and as a package of the lock. */
export function settleLockV1(path:string,merged:string,live:string,tree:TreeViewV1):string|undefined{
 const after=tomlV1(merged),before=tomlV1(live);
 if(after===undefined||before===undefined)return "does-not-parse";
 const declared=declaredV1(path.split("/").slice(0,-1).join("/"),tree);
 if(declared===undefined)return "no workspace manifest";
 const packages=(after.package??[]) as LockPackageV1[],identities=new Set<string>(),names=new Set(packages.map(row=>row.name)),first=(entry:string):string=>entry.split(" ")[0]!;
 for(const row of packages){
  const identity=JSON.stringify([row.name,row.version,row.source]);
  if(identities.has(identity))return `package ${row.name} twice`;
  identities.add(identity);
 }
 const had=new Map<string,Set<string>>();
 for(const row of(before.package??[]) as LockPackageV1[]){const key=JSON.stringify([row.name,row.source]),held=had.get(key)??had.set(key,new Set()).get(key)!;for(const entry of row.dependencies??[])held.add(first(entry));}
 for(const row of packages){
  const old=had.get(JSON.stringify([row.name,row.source]));
  for(const added of(row.dependencies??[]).map(first).filter(name=>old?.has(name)!==true)){
   const manifest=row.source===undefined?declared.get(row.name):undefined;
   if(manifest===undefined)return `no manifest of ${row.name}`;
   if(!manifest.has(added))return `${added} not in the manifest of ${row.name}`;
   if(!names.has(added))return `${added} is no package of the lock`;
  }
 }
 return undefined;
}

/** ⚖️ Judges one held save. A merge must be clean, keep every line either side added, still parse and define no name more often than the side that defines it most. */
export function settleVerdictV1(hold:Readonly<{path:string;base:Uint8Array|undefined;live:Uint8Array|undefined;save:Uint8Array|undefined;ageMs:number;ignoreText:string;tree?:TreeViewV1}>,definitions:SettleDefinitionsV1):SettleVerdictV1{
 const{path,base,live,save}=hold,parts=path.split("/"),say=(verdict:SettleVerdictV1["verdict"],reason:string):SettleVerdictV1=>({verdict,reason});
 if(parts.some(part=>part===""||part==="."||part===".."||part===".git"||part===".cache")||excludedPathV1(path,SETTLE_POLICY_V1.excludedSegments)||!sharedV1(path,false,compileIgnoreV1(hold.ignoreText)))return say("skip","not-shared");
 if(settleReservedV1(path))return say("reserved","reserved");
 if(hold.ageMs<SETTLE_POLICY_V1.youngMilliseconds)return say("wait","young");
 if(live===undefined)return say("park","live-gone");
 if(save===undefined)return say("park","content-gone");
 if(same(live,save))return say("contained","live-holds-it");
 if(base===undefined)return say("park","no-base");
 const outcome=mergeTextV1(base,live,save);
 if(!outcome.clean)return say("park",outcome.reason);
 if(same(outcome.merged,live))return say("contained","live-holds-it-and-replaces-the-authors-file");
 const text=(bytes:Uint8Array):string=>Buffer.from(bytes).toString("utf8"),merged=text(outcome.merged),have=new Set(merged.split("\n")),old=counted(text(base).split("\n"));
 for(const side of[live,save])if([...counted(text(side).split("\n"))].some(([line,count])=>count>(old.get(line)??0)&&!have.has(line)))return say("park","lines-lost");
 if(/(?:^|\/)Cargo\.lock$/u.test(path)&&hold.tree!==undefined){
  const why=settleLockV1(path,merged,text(live),hold.tree);
  return why===undefined?{verdict:"merge",reason:"clean",merged:outcome.merged}:say("park",why);
 }
 const after=definitions(path,merged);
 if(after===null)return say("park","unverifiable");
 if(after===undefined)return say("park","does-not-parse");
 const left=counted(definitions(path,text(live))??[]),right=counted(definitions(path,text(save))??[]);
 if([...counted(after)].some(([name,count])=>count>1&&count>Math.max(left.get(name)??0,right.get(name)??0)))return say("park","defined-twice");
 return{verdict:"merge",reason:"clean",merged:outcome.merged};
}

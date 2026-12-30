import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {appendFileSync,closeSync,existsSync,fsyncSync,mkdirSync,mkdtempSync,fstatSync,lstatSync,openSync,readSync,readdirSync,renameSync,rmSync,statSync,writeFileSync,writeSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {importKeysV1} from "../🔬️typecheck/🟦️.ts";
import {refuseLandV1,type LandLanguageV1} from "./📖️texts/🟦️.ts";
import {landLiveBytesV1,landLiveTextV1} from "./📖️live-read/🟦️.ts";
import {landRepeatedKeysV1} from "./🔑️repeated-keys/🟦️.ts";
import {damagedNameV1,escapedNameV1} from "../../../🤝️shared-worktree/🚧️boundary/🧨️damaged-name/🟦️.ts";
import {checkoutShortParentV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";

/** 📐️ The closed policy of `repo land`: areas and cadence classes, lock protocol, overlay roots, gates and limits.
 * @see ./🧬️schema/🔣️.json */
type LandWithheldV1=Omit<(typeof policy.overlay.withheld)[number],"neededBy">&{neededBy:string[]};
export type LandPolicyV1=Readonly<Omit<typeof policy,"overlay">&{overlay:Omit<typeof policy.overlay,"withheld">&{withheld:LandWithheldV1[]}}>;
/** 📝️ The closed arguments of `repo land`. */
export type LandOptionsV1=Readonly<{words:readonly string[];json:boolean;dryRun:boolean;outage:boolean;rebase:boolean;resolveAddedLines:boolean;noWait:boolean;bench:boolean;list:boolean;hold:boolean;awaitRelease:boolean;lane:string|undefined;title:string|undefined;wave:string|undefined;reason:string|undefined;language:LandLanguageV1|undefined}>;
/** 🗂️ A staged changeset on disk: the base hash of every path when it was staged, the paths staged for deletion (`null` base = a new file) and the ids of the stages of the same batch it needs landed before it (`after`). */
export type LandStageV1=Readonly<{version:1;id:string;lane:string;title:string;bases:Readonly<Record<string,string|null>>;deletes:readonly string[];objects?:Readonly<Record<string,string>>;requires?:Readonly<Record<string,string>>;closure?:string;sourcePins?:Readonly<Record<string,string|null>>;manifestInventory?:string;lockGroup?:Readonly<{count:number;sha256:string}>;after?:readonly string[];takesBack?:readonly Readonly<{path:string;reason:string}>[]}>;
/** 🧾️ One change: the content hash it was staged against and the one it leaves. */
export type LandEntryV1=Readonly<{path:string;op:"write"|"delete";base:string|null;after:string|null;area:string}>;
/** 📦️ A changeset: its entries, the new bytes of every write and, for a path a merge moved onto a newer base, the bytes of that base (`originals`; every other base lies in the stage as `base/<sha256>`). */
export type LandChangesetV1=Readonly<{stage:LandStageV1;entries:readonly LandEntryV1[];bytes:ReadonlyMap<string,Uint8Array>;originals?:ReadonlyMap<string,Uint8Array>}>;
/** 🚧️ Why a staged base no longer matches the live tree, or why it cannot be merged: the bytes of the recorded `base` are not in the stage (`original`). */
export type LandBaseProblemV1=Readonly<{path:string;kind:"stale"|"exists"|"gone"|"deleted-changed"|"original";live:string|null;base?:string;texts?:LandConflictTextsV1}>;
/** 📑️ The files that hold the three texts of a conflict, absolute: what the stage has, what the live tree has and the base both started from. */
export type LandConflictTextsV1=Readonly<{stage:string;live:string;base:string}>;
/** 🧾️ One file a landing merged: when live's other change was made (ISO time) and the landing it came from, `null` when no record names it. */
export type LandMergedV1=Readonly<{path:string;at:string;from:string|null}>;
/** 🎯️ The area a path belongs to and its cadence class (`undefined`: lands at any time). */
export type LandAreaV1=Readonly<{area:string;cadence:"closure"|"fixed"|undefined}>;
/** 📍️ A rollback point on disk: the entries as landed; the previous bytes sit beside it. */
export type LandRollbackPointV1=Readonly<{version:1;id:string;lane:string;title:string;atMs:number;entries:readonly LandEntryV1[]}>;

const rules=policy as LandPolicyV1,valued=["--lane","--title","--wave","--language","--reason"] as const,plain=["--json","--dry-run","--outage","--no-rebase","--resolve-added-lines","--no-wait","--bench","--list","--hold","--await-release"] as const;
const posix=(path:string):string=>path.split(sep).join("/");
const keyOf=(file:string):string=>file.replace(/(?:\.d\.mts|\.mts|\.mjs|\.tsx|\.ts|\.js|\.jsx|\.cjs|\.cts)$/u,"");

/** 🛡️ Reads the policy under its closed schema (the live one, or the staged one a staged policy is judged by). */
export function readLandPolicyV1(value:unknown=policy,definitions:unknown=schema):LandPolicyV1{
 const errors=validateJsonSchemaSubset({$ref:"#/definitions/Policy"},value,definitions as never);
 if(errors.length)throw Error("land-policy-invalid:"+JSON.stringify(errors[0]));
 return value as LandPolicyV1;
}

/** 🛂️ Validates a stage, result or rollback point against its closed schema; the problems are returned, never thrown. */
export function validateLandDocumentV1(definition:"Stage"|"Result"|"BatchResult"|"RollbackPoint"|"Policy",value:unknown):readonly string[]{
 return validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}

/** 🚩️ The option names the parser accepts, so the operations catalogue can be checked against it. */
export function landOptionNamesV1():{valued:readonly string[];plain:readonly string[]}{return {valued,plain};}

/** 🧷️ Reads `land [options] <word>...`; unknown and unvalued options are refused in both languages, every word after `--` is positional. */
export function landArgumentsV1(args:readonly string[]):LandOptionsV1{
 const flags=new Set<string>(),values=new Map<string,string>(),words:string[]=[];
 let tail=false;
 for(let index=0;index<args.length;index++){
  const argument=args[index]!;
  if(tail||!argument.startsWith("-")||argument==="-"){words.push(argument);continue;}
  if(argument==="--"){tail=true;continue;}
  const cut=argument.indexOf("="),name=cut<0?argument:argument.slice(0,cut);
  if((valued as readonly string[]).includes(name)){const value=cut<0?args[++index]:argument.slice(cut+1);if(!value||value.startsWith("--"))throw refuseLandV1("usage","option.value",{option:name});values.set(name,value);}
  else if((plain as readonly string[]).includes(name)&&cut<0)flags.add(name);
  else throw refuseLandV1("usage","option.unknown",{option:argument});
 }
 const language=values.get("--language");
 if(language!==undefined&&language!=="en"&&language!=="de")throw refuseLandV1("usage","language.unknown",{value:language});
 if(!words.length)throw refuseLandV1("usage","usage");
 return Object.freeze({words:Object.freeze(words),json:flags.has("--json"),dryRun:flags.has("--dry-run"),outage:flags.has("--outage"),rebase:!flags.has("--no-rebase"),resolveAddedLines:flags.has("--resolve-added-lines"),noWait:flags.has("--no-wait"),bench:flags.has("--bench"),list:flags.has("--list"),hold:flags.has("--hold"),awaitRelease:flags.has("--await-release"),lane:values.get("--lane"),title:values.get("--title"),wave:values.get("--wave"),reason:values.get("--reason"),language:language as LandLanguageV1|undefined});
}

/** #️⃣ The SHA-256 of bytes as lowercase hex. */
export const landHashV1=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");

/** 🗂️ The machine cache directory of one checkout: the variable of the policy, else the user cache of the platform, one folder per checkout. */
export function landCacheDirectoryV1(root:string,environment:NodeJS.ProcessEnv=process.env,limits:LandPolicyV1=rules,platform:string=process.platform,home:string=homedir()):string{
 const chosen=environment[limits.overlay.variable],hash=createHash("sha256").update(root).digest("hex").slice(0,12);
 if(chosen)return resolve(chosen,hash);
 const parent=platform==="darwin"?join(home,"Library","Caches"):platform==="win32"?environment.LOCALAPPDATA??join(home,"AppData","Local"):environment.XDG_CACHE_HOME??join(home,".cache");
 return join(parent,"semio",limits.overlay.cacheDirectory,hash);
}

/** 📍️ Resolves one path to a checkout-relative POSIX path of a regular-file candidate; protected folders, paths outside the checkout and overlong paths are refused. */
export function landPathV1(root:string,directory:string,input:string,limits:LandPolicyV1=rules):string{
 const base=resolve(root),candidate=isAbsolute(input)?resolve(input):existsSync(resolve(directory,input))&&relative(base,resolve(directory,input)).split(sep)[0]!==".."?resolve(directory,input):resolve(base,input),inside=relative(base,candidate);
 if(inside===""||inside===".."||inside.startsWith(".."+sep)||isAbsolute(inside))throw refuseLandV1("invalid","path.outside",{path:input});
 const name=posix(inside);
 if(name.length>limits.limits.maximumPathCharacters||candidate.length>limits.limits.maximumPathCharacters)throw refuseLandV1("invalid","path.long",{path:input});
 if(name.split("/").some(segment=>limits.refusedSegments.includes(segment)))throw refuseLandV1("invalid","path.segment",{path:input});
 return name;
}

const stripEmoji=(name:string):string=>name.replace(/^[^A-Za-z0-9]+/u,"");

/** 🕐️ The cadence class of a path or `undefined` when it lands at any time: tests and documents never wait, a manifest takes the class of its basename, else the class of its area rule. */
export function landCadenceOfV1(path:string,areaCadence:"closure"|"fixed"|undefined,limits:LandPolicyV1):"closure"|"fixed"|undefined{
 const exempt=limits.cadence.exemptSegments.some(segment=>("/"+path).includes(segment))||limits.cadence.exemptExtensions.some(extension=>path.endsWith(extension));
 if(exempt)return undefined;
 const name=path.slice(path.lastIndexOf("/")+1),named=(limits.cadence.basenames as Readonly<Record<string,"closure"|"fixed">>)[name];
 return named??areaCadence;
}

/** 🎯️ The area of a path (the lock name) and its cadence class: the first folder below a build or caching root, the process module, else the fallback; manifests take the class of their basename wherever they lie, tests and documents none. */
export function landAreaOfV1(path:string,limits:LandPolicyV1=rules):LandAreaV1{
 const rule=limits.areas.find(row=>path===row.prefix||path.startsWith(row.prefix+"/"));
 let area:string=limits.fallbackArea;
 if(rule){
  const rest=path.slice(rule.prefix.length+1).split("/"),first=rest.length>1?rest[0]!:basename(rule.prefix);
  area=rule.area==="derive"?("prefixLabel" in rule?rule.prefixLabel:"")+stripEmoji(first).replace(/\.[^.]*$/u,""):rule.area;
 }
 return {area:area.toLowerCase().replace(/[^a-z0-9-]+/gu,"-").replace(/^-+|-+$/gu,"")||limits.fallbackArea,cadence:landCadenceOfV1(path,rule?.cadence as "closure"|"fixed"|undefined,limits)};
}

/** 🧮️ The paths of a changeset by cadence class; paths of no class are left out. */
export function landCadencePathsV1(paths:readonly string[],limits:LandPolicyV1=rules):Readonly<{closure:readonly string[];fixed:readonly string[]}>{
 const of=(cadence:"closure"|"fixed"):readonly string[]=>paths.filter(path=>landAreaOfV1(path,limits).cadence===cadence);
 return {closure:of("closure"),fixed:of("fixed")};
}

const readJson=(path:string):unknown=>JSON.parse(landLiveTextV1(path));
const writeAtomic=(path:string,data:string|Uint8Array):void=>{
 mkdirSync(dirname(path),{recursive:true});
 const temporary=path+"."+process.pid+".tmp",handle=openSync(temporary,"w");
 try{writeFileSync(handle,data);fsyncSync(handle);}finally{closeSync(handle);}
 renameSync(temporary,path);
};
/** 🪞️ The bytes of a live file, `null` when it is absent. `repo land` runs from a sealed implementation image whose loader answers `readFileSync` of every file of the image with the captured bytes, so every read of the live tree goes through the raw descriptor calls the loader leaves alone: a base check, a three-way rebase, a read-back or a rollback point of a file that is part of the image then sees the file as it is now, not as it was captured.
 * @see ../🏛️sealed/README.md */
export function landReadLiveBytesV1(path:string):Uint8Array|null{
 let descriptor:number;
 try{descriptor=openSync(path,"r");}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT"||(error as NodeJS.ErrnoException).code==="ENOTDIR")return null;throw error;}
 try{
  const size=fstatSync(descriptor).size,buffer=Buffer.allocUnsafe(size);
  let filled=0;
  while(filled<size){const count=readSync(descriptor,buffer,filled,size-filled,filled);if(count===0)break;filled+=count;}
  return filled===size?buffer:buffer.subarray(0,filled);
 }finally{closeSync(descriptor);}
}
const liveHash=(root:string,path:string):string|null=>{
 try{return statSync(resolve(root,path)).isFile()?landHashV1(landReadLiveBytesV1(resolve(root,path))!):null;}catch{return null;}
};

/** 📖️ Reads a stage directory; a missing or invalid `stage.json` is a typed refusal. */
export function readLandStageV1(directory:string):LandStageV1{
 const file=join(directory,"stage.json");
 if(!existsSync(file))throw refuseLandV1("missing","stage.missing",{directory});
 let value:unknown;
 try{if(statSync(file).size>rules.limits.maximumBytes)throw Error("stage descriptor too large");value=readJson(file);}catch(error){throw refuseLandV1("invalid","stage.invalid",{directory,details:String((error as Error).message).slice(0,rules.limits.diagnosticCharacters)});}
 const problems=validateLandDocumentV1("Stage",value);
 if(problems.length)throw refuseLandV1("invalid","stage.invalid",{directory,details:problems.slice(0,3).join("; ")});
 return value as LandStageV1;
}

/** 📥️ Stages live files into `<directory>/tree/<path>` and remembers the content hash they had (the base); a path that does not exist is a new file. Files already staged keep their edits and their first base. */
export function landCheckoutV1(root:string,directory:string,paths:readonly string[],meta:Readonly<{lane:string;title:string}>,cwd:string=process.cwd(),limits:LandPolicyV1=rules):Readonly<{stage:LandStageV1;rows:readonly Readonly<{path:string;state:"existing"|"new"}>[]}>{
 const stage:LandStageV1=existsSync(join(directory,"stage.json"))?readLandStageV1(directory):{version:1 as const,id:basename(resolve(directory)).replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"").slice(0,64)||"stage",lane:meta.lane,title:meta.title,bases:{},deletes:[]},bases:Record<string,string|null>={...stage.bases},rows:{path:string;state:"existing"|"new"}[]=[];
 for(const input of paths){
  const path=landPathV1(root,cwd,input,limits),live=resolve(root,path);
  if(existsSync(live)&&!statSync(live).isFile())throw refuseLandV1("invalid","path.kind",{path:input});
  if(existsSync(live)){
   const bytes=landReadLiveBytesV1(live)!,sha=landHashV1(bytes);
   if(!(path in bases))bases[path]=sha;
   if(stage.objects===undefined&&!existsSync(join(directory,"tree",path)))writeAtomic(join(directory,"tree",path),bytes);
   if(!existsSync(join(directory,"base",sha)))writeAtomic(join(directory,"base",sha),bytes);
   rows.push({path,state:"existing"});
  }else{if(!(path in bases))bases[path]=null;rows.push({path,state:"new"});}
 }
 const next:LandStageV1={...stage,lane:meta.lane||stage.lane,title:meta.title||stage.title,bases,deletes:stage.deletes.filter(path=>!(paths.some(input=>landPathV1(root,cwd,input,limits)===path)))};
 writeAtomic(join(directory,"stage.json"),JSON.stringify(next,null,1));
 return {stage:next,rows};
}

/** 🗑️ Stages the deletion of live files: the base is remembered and the staged copy dropped. */
export function landDeleteV1(root:string,directory:string,paths:readonly string[],cwd:string=process.cwd(),limits:LandPolicyV1=rules):LandStageV1{
 const stage:LandStageV1=existsSync(join(directory,"stage.json"))?readLandStageV1(directory):{version:1 as const,id:basename(resolve(directory)).replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"").slice(0,64)||"stage",lane:"agent",title:"",bases:{},deletes:[]},bases:Record<string,string|null>={...stage.bases},deletes=new Set(stage.deletes);
 const objects=stage.objects===undefined?undefined:{...stage.objects};
 for(const input of paths){
  const path=landPathV1(root,cwd,input,limits),sha=liveHash(root,path);
  if(sha===null)throw refuseLandV1("missing","base.gone",{path});
  if(!(path in bases))bases[path]=sha;
  const live=landReadLiveBytesV1(resolve(root,path))!;
  if(!existsSync(join(directory,"base",sha)))writeAtomic(join(directory,"base",sha),live);
  if(objects!==undefined)delete objects[path];
  else rmSync(join(directory,"tree",path),{force:true});
  deletes.add(path);
 }
 const next:LandStageV1={...stage,bases,deletes:[...deletes].sort(),...objects===undefined?{}:{objects}};
 writeAtomic(join(directory,"stage.json"),JSON.stringify(next,null,1));
 return next;
}

/** 🧱️ Writes a staged file in the stage's chosen representation after recording its live base. */
export function landStageWriteV1(root:string,directory:string,input:string,bytes:Uint8Array,cwd:string=process.cwd(),limits:LandPolicyV1=rules):void{
 const path=landPathV1(root,cwd,input,limits),stage=landCheckoutV1(root,directory,[path],{lane:"",title:""},cwd,limits).stage;
 if(stage.objects===undefined){writeAtomic(join(directory,"tree",path),bytes);return;}
 const hash=landHashV1(bytes),target=join(directory,"objects",hash);
 if(!existsSync(target))writeAtomic(target,bytes);
 const objects={...stage.objects,[path]:hash};
 writeAtomic(join(directory,"stage.json"),JSON.stringify({...stage,objects},null,1));
}

/** 🔐️ Reads a bounded content object only while its regular file identity stays fixed and its digest matches. */
function landObjectV1(directory:string,hash:string,maximum:number):Uint8Array{
 const folder=join(directory,"objects"),file=join(folder,hash),parent=lstatSync(folder),before=lstatSync(file);
 if(!parent.isDirectory()||parent.isSymbolicLink()||!before.isFile()||before.isSymbolicLink()||before.size>maximum)throw Error("invalid stage object");
 const fd=openSync(file,"r");
 try{
  const start=fstatSync(fd);
  if(start.dev!==before.dev||start.ino!==before.ino||start.size!==before.size)throw Error("stage object changed");
  const content=Buffer.alloc(start.size);let at=0;
  while(at<content.length){const count=readSync(fd,content,at,content.length-at,at);if(!count)throw Error("stage object incomplete");at+=count;}
  const end=fstatSync(fd),named=lstatSync(file),owner=lstatSync(folder);
  if(end.dev!==start.dev||end.ino!==start.ino||end.size!==start.size||end.mtimeMs!==start.mtimeMs||named.dev!==start.dev||named.ino!==start.ino||owner.dev!==parent.dev||owner.ino!==parent.ino||landHashV1(content)!==hash)throw Error("stage object changed");
  return content;
 }finally{closeSync(fd);}
}

const treeFiles=(directory:string,found:string[]=[],prefix=""):string[]=>{
 if(!existsSync(directory))return found;
 for(const entry of readdirSync(directory,{withFileTypes:true})){
  const path=prefix===""?entry.name:prefix+"/"+entry.name;
  if(entry.isDirectory())treeFiles(join(directory,entry.name),found,path);else if(entry.isFile())found.push(path);
 }
 return found;
};

/** 🧱️ Builds the changeset of a stage: every staged file whose content differs from its base is a write, every staged deletion a delete; unchanged files drop out. A new or changed path with a damaged name is refused, its deletion is not. */
export function landChangesetV1(directory:string,limits:LandPolicyV1=rules):LandChangesetV1{
 const stage=readLandStageV1(directory),tree=new Set(treeFiles(join(directory,"tree"))),deletes=new Set(stage.deletes),objects=stage.objects??{},entries:LandEntryV1[]=[],bytes=new Map<string,Uint8Array>();
 let total=0;
 if(stage.objects!==undefined&&tree.size)throw refuseLandV1("invalid","stage.invalid",{directory,details:"mixed stage representations"});
 if(Object.keys(objects).length>limits.limits.maximumEntries)throw refuseLandV1("invalid","entries.too-many",{maximum:limits.limits.maximumEntries,count:Object.keys(objects).length});
 for(const path of [...new Set([...tree,...Object.keys(stage.bases),...deletes,...Object.keys(objects)])].sort()){
  const area=landAreaOfV1(path,limits).area,base=stage.bases[path]??null;
  if(path.length>limits.limits.maximumPathCharacters||isAbsolute(path)||path.includes("\\")||path.includes(":")||path.split("/").some(segment=>!segment||segment==="."||segment===".."||limits.refusedSegments.includes(segment)))throw refuseLandV1("invalid","path.segment",{path});
  const object=Object.hasOwn(objects,path)?objects[path]:undefined;
  if(object!==undefined&&(!Object.hasOwn(stage.bases,path)||tree.has(path)||deletes.has(path)))throw refuseLandV1("invalid","stage.invalid",{directory,details:"ambiguous stage object: "+path});
  if(deletes.has(path)){entries.push({path,op:"delete",base,after:null,area});continue;}
  const sound=():void=>{if(damagedNameV1(path))throw refuseLandV1("invalid","path.damaged",{path:escapedNameV1(path)});};
  if(!tree.has(path)&&object===undefined){sound();if(base!==null)throw refuseLandV1("invalid","tracked.missing",{path});continue;}
  let content:Uint8Array;
  try{content=object===undefined?landLiveBytesV1(join(directory,"tree",path)):landObjectV1(directory,object,limits.limits.maximumBytes-total);}
  catch(error){if(object===undefined)throw error;throw refuseLandV1("invalid","stage.invalid",{directory,details:"invalid stage object: "+path});}
  const after=landHashV1(content);
  if(base!==null&&after===base)continue;
  sound();
  total+=content.length;entries.push({path,op:"write",base,after,area});bytes.set(path,content);
 }
 if(entries.length>limits.limits.maximumEntries)throw refuseLandV1("invalid","entries.too-many",{maximum:limits.limits.maximumEntries,count:entries.length});
 if(total>limits.limits.maximumBytes)throw refuseLandV1("invalid","bytes.too-many",{maximum:limits.limits.maximumBytes});
 return Object.freeze({stage,entries:Object.freeze(entries),bytes});
}

/** 🔎️ The changeset of `repo land verify`: every given live file as a write of its own content (base equal to after), so the gates run on files that are already live; nothing is ever applied from it. */
export function landVerifyChangesetV1(root:string,directory:string,paths:readonly string[],meta:Readonly<{lane:string;title:string}>,limits:LandPolicyV1=rules):LandChangesetV1{
 if(!paths.length)throw refuseLandV1("usage","usage");
 const entries:LandEntryV1[]=[],bytes=new Map<string,Uint8Array>(),bases:Record<string,string|null>={};
 for(const input of [...new Set(paths.map(path=>landPathV1(root,directory,path,limits)))].sort()){
  const live=resolve(root,input);
  if(!existsSync(live)||!statSync(live).isFile())throw refuseLandV1("missing","base.gone",{path:input});
  const content=landReadLiveBytesV1(live)!,sha=landHashV1(content);
  bases[input]=sha;bytes.set(input,content);entries.push({path:input,op:"write",base:sha,after:sha,area:landAreaOfV1(input,limits).area});
 }
 if(entries.length>limits.limits.maximumEntries)throw refuseLandV1("invalid","entries.too-many",{maximum:limits.limits.maximumEntries,count:entries.length});
 return Object.freeze({stage:{version:1,id:"verify",lane:meta.lane,title:meta.title,bases,deletes:[]},entries:Object.freeze(entries),bytes});
}

/** 🧬️ The canonical identity of the complete set of source changesets in a closure. */
export function landClosureIdentityV1(changesets:readonly LandChangesetV1[]):string{
 const compare=(a:string,b:string)=>a<b?-1:a>b?1:0;
 const rows=changesets.map(row=>[row.stage.id,[...row.entries].sort((a,b)=>compare(a.path,b.path)).map(entry=>[entry.path,entry.op,entry.base,entry.after])] as const).sort((a,b)=>compare(a[0],b[0]));
 return landHashV1(new TextEncoder().encode(JSON.stringify(rows)));
}

/** 🧾️ Binds a prerequisite stage to its exact planned entries. */
export function landStageReceiptV1(changeset:LandChangesetV1):string{
 return landHashV1(new TextEncoder().encode(JSON.stringify([changeset.stage.id,changeset.stage.lane,changeset.stage.title,changeset.stage.closure??null,changeset.stage.after??[],changeset.stage.takesBack??[],changeset.stage.requires??{},changeset.entries])));
}

/** 🧱️ Binds every Cargo lock slice and its retained inputs as a single group. */
export function landLockGroupIdentityV1(changesets:readonly LandChangesetV1[]):string{
 const compare=(a:string,b:string)=>a<b?-1:a>b?1:0;
 const sortedEntries=<T>(values:Readonly<Record<string,T>>)=>Object.entries(values).sort(([a],[b])=>compare(a,b));
 const rows=[...changesets].sort((a,b)=>compare(a.stage.id,b.stage.id)).map(({stage,entries})=>[
  stage.id,stage.lane,stage.title,stage.closure??null,[...stage.after??[]].sort(compare),sortedEntries(stage.requires??{}),
  sortedEntries(stage.sourcePins??{}),stage.manifestInventory??null,
  [...entries].sort((a,b)=>compare(a.path,b.path)).map(entry=>[entry.path,entry.op,entry.base,entry.after]),
 ]);
 return landHashV1(new TextEncoder().encode(JSON.stringify(["land-cargo-lock-group/v1",rows])));
}

/** 🔬️ Compares every staged base with the live tree and names each path that moved; with `tolerateLanded` a write whose live content already is the landed content (someone put the same bytes there while the gates ran) is not a problem, so the apply is idempotent. `held` overlays the outputs of the stages that land before this one (path to the hash they leave, `null` when they delete it): a base is then compared with that output instead of the live file, so a chain of stages that build on each other is stale only where it truly conflicts. */
export function landBaseProblemsV1(root:string,changeset:LandChangesetV1,held:ReadonlyMap<string,string|null>=new Map(),tolerateLanded:boolean=false):readonly LandBaseProblemV1[]{
 const rows:LandBaseProblemV1[]=[];
 for(const entry of changeset.entries){
  if(changeset.stage.objects!==undefined&&resolve(root,entry.path).length>rules.limits.maximumPathCharacters)throw refuseLandV1("invalid","path.long",{path:entry.path});
  const live:string|null=held.has(entry.path)?held.get(entry.path) as string|null:liveHash(root,entry.path);
  if(live===entry.base)continue;
  if(tolerateLanded&&entry.op==="write"&&live===entry.after)continue;
  if(entry.op==="delete")rows.push({path:entry.path,kind:live===null?"gone":"deleted-changed",live});
  else if(entry.base===null)rows.push({path:entry.path,kind:"exists",live});
  else rows.push({path:entry.path,kind:live===null?"gone":"stale",live});
 }
 return Object.freeze(rows);
}

/** 🔀️ A three-way text merge: the merged bytes and the number of conflicts, and `beside` when every conflict is a line added beside a changed line (see `landBesideV1`); `undefined` when no merge tool is available. */
export type LandMergeV1=(base:Uint8Array,ours:Uint8Array,theirs:Uint8Array)=>Readonly<{merged:Uint8Array;conflicts:number;beside?:Uint8Array;places?:readonly string[]}>|undefined;

const besideHunk=(kept:readonly string[],base:readonly string[],changed:readonly string[]):readonly string[]|undefined=>{
 const at=base.map(line=>kept.indexOf(line));
 if(!base.length||new Set(base).size!==base.length||changed.length!==base.length||kept.length<=base.length)return undefined;
 if(at.some((index,n)=>index<0||index!==kept.lastIndexOf(base[n]!)||(n>0&&index<=at[n-1]!)))return undefined;
 if(changed.some(line=>base.includes(line))||kept.some((line,index)=>!at.includes(index)&&changed.includes(line)))return undefined;
 return kept.map((line,index)=>at.includes(index)?changed[at.indexOf(index)]!:line);
};

/** 🤝️ Resolves a `--diff3` merge whose conflicts are all of one kind: one side kept every base line in order and only added lines, the other changed exactly those base lines one for one; the changed lines replace the base lines and the added lines stay. Anything else, a repeated base line included, is `undefined`. `marker` is the length of the conflict markers. */
export function landBesideV1(marked:Uint8Array,marker:number):Uint8Array|undefined{
 const lines=Buffer.from(marked).toString("latin1").split(/(?<=\n)/u),out:string[]=[],is=(line:string,sign:string):boolean=>line.startsWith(sign.repeat(marker));
 for(let at=0;at<lines.length;at++){
  if(!is(lines[at]!,"<")){out.push(lines[at]!);continue;}
  const sides:[string[],string[],string[]]=[[],[],[]];
  let side:0|1|2=0;
  while(++at<lines.length&&!is(lines[at]!,">")){if(is(lines[at]!,"|"))side=1;else if(is(lines[at]!,"="))side=2;else sides[side].push(lines[at]!);}
  const [ours,base,theirs]=sides,resolved=besideHunk(theirs,base,ours)??besideHunk(ours,base,theirs);
  if(resolved===undefined||at>=lines.length)return undefined;
  out.push(...resolved);
 }
 return Buffer.from(out.join(""),"latin1");
}

const MARKER=31;

/** 📍️ The lines of the conflicting places of a `--diff3` merge, all three sides, without the markers. */
export function landConflictPlacesV1(marked:Uint8Array,marker:number):readonly string[]{
 const out:string[]=[];
 let inside=false;
 for(const line of new TextDecoder().decode(marked).split("\n")){
  if(line.startsWith("<".repeat(marker)))inside=true;
  else if(line.startsWith(">".repeat(marker)))inside=false;
  else if(inside&&!line.startsWith("|".repeat(marker))&&!line.startsWith("=".repeat(marker)))out.push(line);
 }
 return out;
}

const IMPORT_LINE=/^\s*(?:(?:import|export)\b[^;"'()=]*?\bfrom\s*(?:"[^"]*"|'[^']*')\s*;?\s*)+$/u,MEMBER_LINE=/^\s*"(?:[^"\\]|\\.)*"\s*:/u;

/** 🔑️ Every key path of a JSON text (an element of an array counts by its `name` or `id`), `undefined` when the text does not parse or holds a key twice in one object. */
export function landJsonKeysV1(bytes:Uint8Array):ReadonlySet<string>|undefined{
 const text=new TextDecoder().decode(bytes);
 let value:unknown;
 try{value=JSON.parse(text);}catch{return undefined;}
 if(landRepeatedKeysV1(text).length)return undefined;
 const found=new Set<string>(),walk=(node:unknown,path:readonly string[]):void=>{
  if(Array.isArray(node))for(const inner of node){const row=inner as {name?:unknown;id?:unknown}|null;walk(inner,[...path,String((typeof row==="object"&&row!==null?row.name??row.id:undefined)??null)]);}
  else if(typeof node==="object"&&node!==null)for(const [key,inner] of Object.entries(node)){found.add(JSON.stringify([...path,key]));walk(inner,[...path,key]);}
 };
 walk(value,[]);
 return found;
}

/** 🔀️ Whether the order at the conflicting places means nothing, so that lines added beside a changed line may be resolved unasked: in a program only import and export-from lines; in a table the policy names only object members, and the result holds every key of both sides, none twice. */
export function landUnorderedV1(path:string,places:readonly string[],resolved:Uint8Array,ours:Uint8Array,theirs:Uint8Array,limits:LandPolicyV1=rules):boolean{
 if(limits.gates.scriptExtensions.some(extension=>path.endsWith(extension)))return places.every(line=>IMPORT_LINE.test(line.replace(/\r$/u,"")));
 if(!limits.merge.tables.some(table=>new Bun.Glob(table).match(path))||!places.every(line=>MEMBER_LINE.test(line)))return false;
 const found=landJsonKeysV1(resolved),mine=landJsonKeysV1(ours),live=landJsonKeysV1(theirs);
 if(!found||!mine||!live)return false;
 const both=new Set([...mine,...live]);
 return found.size===both.size&&[...both].every(key=>found.has(key));
}

/** 🕵️ When the live tree got the bytes `hash` of `path` and from which landing: a rollback point of `repo land` that left them, else the record of the landing script (`merge.recent`) when the file was not written after it, else the time of the file and no landing. */
export function landSourceV1(root:string,cacheDirectory:string|undefined,path:string,hash:string,limits:LandPolicyV1=rules):Readonly<{at:string;from:string|null}>{
 const file=resolve(root,path),written=statSync(file).mtimeMs,folder=cacheDirectory===undefined?undefined:join(cacheDirectory,"rollback");
 const read=<Value>(source:string):Value|undefined=>{try{return JSON.parse(landLiveTextV1(source)) as Value;}catch{return undefined;}};
 const points=folder!==undefined&&existsSync(folder)?readdirSync(folder).flatMap(name=>{const point=read<LandRollbackPointV1>(join(folder,name,"rollback.json"));return point?.entries?.some(entry=>entry.path===path&&entry.after===hash)?[point]:[];}):[];
 const point=points.sort((left,right)=>right.atMs-left.atMs)[0];
 if(point)return {at:new Date(point.atMs).toISOString(),from:point.id};
 const row=read<Record<string,{at?:unknown;stage?:unknown}>>(resolve(root,limits.merge.recent))?.[path];
 if(row&&typeof row.at==="number"&&typeof row.stage==="string"&&written<=row.at*1000+2000)return {at:new Date(row.at*1000).toISOString(),from:row.stage};
 return {at:new Date(written).toISOString(),from:null};
}

/** 🔌️ The default merge: `git merge-file -p` on three scratch files, which reads and writes nothing in any repository. A conflicting merge is read a second time with `--diff3` for `landBesideV1`; three files without a final newline get one for that reading, files that disagree about it are not resolved. */
export const landMergeGitV1:LandMergeV1=(base,ours,theirs)=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-land-merge-"));
 const inputs=[["ours",ours],["base",base],["theirs",theirs]] as const,names=inputs.map(([name])=>join(directory,name));
 const merge=(tail:string,flags:readonly string[])=>{
  inputs.forEach(([,bytes],index)=>writeFileSync(names[index]!,Buffer.concat([bytes,Buffer.from(tail)])));
  const run=spawnSync("git",["merge-file","-p",...flags,"--",...names],{encoding:"buffer",windowsHide:true});
  return run.error||run.status===null||run.status<0||run.status>127?undefined:{merged:new Uint8Array(run.stdout),conflicts:run.status};
 };
 try{
  const plain=merge("",[]);
  if(plain===undefined||plain.conflicts===0)return plain;
  const open=inputs.filter(([,bytes])=>bytes.at(-1)!==10).length;
  if(open!==0&&open!==inputs.length)return plain;
  const tail=open===0?"":Buffer.from(ours).includes("\r\n")?"\r\n":"\n",marked=merge(tail,["--diff3",`--marker-size=${MARKER}`]),resolved=marked&&landBesideV1(marked.merged,MARKER);
  return resolved===undefined?plain:{...plain,beside:resolved.subarray(0,resolved.length-tail.length),places:landConflictPlacesV1(marked!.merged,MARKER)};
 }finally{rmSync(directory,{recursive:true,force:true});}
};

/** 🧾️ Whether a file named `.json` holds JSON in which no object names a key twice. */
const parsesAsNamed=(path:string,bytes:Uint8Array):boolean=>{
 if(!path.endsWith(".json"))return true;
 try{const text=new TextDecoder("utf-8",{fatal:true}).decode(bytes);JSON.parse(text);return landRepeatedKeysV1(text).length===0;}catch{return false;}
};

/** 🗄️ The bytes of the base an entry was staged against: what a merge of this run left in the changeset, else `base/<sha256>` of the stage; `undefined` when neither has that digest. */
function originalOf(directory:string,changeset:LandChangesetV1,entry:LandEntryV1):Uint8Array|undefined{
 const file=join(directory,"base",entry.base!),held=changeset.originals?.get(entry.path);
 if(held!==undefined&&landHashV1(held)===entry.base)return held;
 const bytes=existsSync(file)?landLiveBytesV1(file):undefined;
 return bytes!==undefined&&landHashV1(bytes)===entry.base?bytes:undefined;
}

/** 🕳️ Every staged path with a base whose original bytes are not in the stage: such a path cannot be merged, whatever the live tree does. */
export function landMissingOriginalsV1(directory:string,changeset:LandChangesetV1):readonly LandBaseProblemV1[]{
 return Object.freeze(changeset.entries.filter(entry=>entry.base!==null&&originalOf(directory,changeset,entry)===undefined).map(entry=>({path:entry.path,kind:"original" as const,live:null,base:entry.base!})));
}

/** 🔎️ Where a three-way merge conflicts: the first conflicting hunk (1-based line of its opening marker, and how many staged and live lines it holds) and how many hunks conflict. */
export type LandHunkV1=Readonly<{line:number;staged:number;live:number;count:number}>;

/** 🔎️ Names the first conflicting hunk of merged text that carries conflict markers. */
export function landHunkV1(merged:Uint8Array):LandHunkV1{
 const lines=new TextDecoder().decode(merged).split("\n");
 let line=0,staged=0,live=0,count=0,side:0|1|2=0;
 lines.forEach((text,index)=>{
  if(text.startsWith("<<<<<<<")){count++;side=1;if(count===1)line=index+1;}
  else if(side===1&&text.startsWith("=======")){side=2;}
  else if(side===2&&text.startsWith(">>>>>>>")){side=0;}
  else if(count===1&&side===1)staged++;
  else if(count===1&&side===2)live++;
 });
 return {line,staged,live,count};
}

/** 🟰️ Drops every new file whose live bytes are the staged bytes: it is already on the live tree, so it is neither applied nor refused (a chain stacked on a predecessor that just landed). */
export function landPresentV1(changeset:LandChangesetV1,problems:readonly LandBaseProblemV1[]):Readonly<{changeset:LandChangesetV1;present:readonly string[];remaining:readonly LandBaseProblemV1[]}>{
 const entries=new Map(changeset.entries.map(entry=>[entry.path,entry])),same=problems.filter(problem=>problem.kind==="exists"&&entries.get(problem.path)?.op==="write"&&problem.live===entries.get(problem.path)!.after),bytes=new Map(changeset.bytes);
 for(const problem of same){entries.delete(problem.path);bytes.delete(problem.path);}
 return {changeset:Object.freeze({stage:changeset.stage,entries:Object.freeze([...entries.values()]),bytes}),present:same.map(problem=>problem.path),remaining:problems.filter(problem=>!same.includes(problem))};
}

/** 🔁️ Rebases moved writes onto the live version by a three-way merge of (their base, our staged content, the live content); a new file of a chain (the stage names predecessors in `after`) that differs from the live file merges against an empty base; what merges cleanly, or conflicts only by lines added beside a changed line (`beside`; a `.json` result has to parse), gets the live hash as its new base, the rest stays a problem and a conflict names its first hunk; a stale file whose original is not in the stage is an `original` problem. A path in `held` (what the earlier stages of a chain leave) is merged onto those bytes instead of the live file. */
export function landRebaseV1(root:string,directory:string,changeset:LandChangesetV1,problems:readonly LandBaseProblemV1[],merge:LandMergeV1=landMergeGitV1,held:ReadonlyMap<string,Uint8Array|null>=new Map(),merging:Readonly<{asked?:boolean;keep?:string;limits?:LandPolicyV1}>={}):Readonly<{changeset:LandChangesetV1;merged:readonly string[];beside:readonly string[];remaining:readonly LandBaseProblemV1[];unavailable:boolean;hunks:ReadonlyMap<string,LandHunkV1>}>{
 const entries=new Map(changeset.entries.map(entry=>[entry.path,entry])),bytes=new Map(changeset.bytes),originals=new Map(changeset.originals),merged:string[]=[],beside:string[]=[],remaining:LandBaseProblemV1[]=[],hunks=new Map<string,LandHunkV1>(),chained=(changeset.stage.after??[]).length>0;
 let unavailable=false;
 const holds=(file:string,content:Uint8Array):string=>{
  if(existsSync(file)&&landHashV1(landLiveBytesV1(file))===landHashV1(content))return resolve(file);
  const copy=resolve(merging.keep??join(tmpdir(),"semio-land-conflicts"),landHashV1(content));
  writeAtomic(copy,content);
  return copy;
 };
 for(const problem of problems){
  const entry=entries.get(problem.path)!,fresh=problem.kind==="exists"&&chained;
  if(!(problem.kind==="stale"||fresh)||entry.op!=="write"||problem.live===null){remaining.push(problem);continue;}
  const original=fresh?new Uint8Array():originalOf(directory,changeset,entry);
  if(original===undefined){remaining.push({...problem,kind:"original",base:entry.base!});continue;}
  const theirs=held.get(entry.path)??landReadLiveBytesV1(resolve(root,entry.path))!,result=merge(original,bytes.get(entry.path)!,theirs);
  if(result===undefined){unavailable=true;remaining.push(problem);continue;}
  let content=result.merged;
  if(result.conflicts>0){
   const ours=bytes.get(entry.path)!;
   if(result.beside===undefined||!parsesAsNamed(entry.path,result.beside)||!(merging.asked||landUnorderedV1(entry.path,result.places??[],result.beside,ours,theirs,merging.limits))){
    remaining.push({...problem,texts:{stage:holds(join(directory,"tree",entry.path),ours),live:holds(resolve(root,entry.path),theirs),base:holds(join(directory,"base",entry.base??landHashV1(original)),original)}});hunks.set(problem.path,landHunkV1(result.merged));continue;
   }
   content=result.beside;beside.push(entry.path);
  }else if(!parsesAsNamed(entry.path,content)&&parsesAsNamed(entry.path,bytes.get(entry.path)!)&&parsesAsNamed(entry.path,theirs)){
   remaining.push({...problem,texts:{stage:holds(join(directory,"tree",entry.path),bytes.get(entry.path)!),live:holds(resolve(root,entry.path),theirs),base:holds(join(directory,"base",entry.base??landHashV1(original)),original)}});continue;
  }
  entries.set(entry.path,{...entry,base:problem.live,after:landHashV1(content)});bytes.set(entry.path,content);originals.set(entry.path,theirs);merged.push(entry.path);
 }
 return {changeset:Object.freeze({stage:changeset.stage,entries:Object.freeze([...entries.values()]),bytes,originals}),merged,beside,remaining,unavailable,hunks};
}

/** 🧮️ The order the files are renamed in: new files first (nothing imports them yet), then rewritten files with every imported file before its importer, deletions last (their importers were rewritten before). */
export function landApplyOrderV1(changeset:LandChangesetV1):readonly LandEntryV1[]{
 const decoder=new TextDecoder(),writes=changeset.entries.filter(entry=>entry.op==="write"),deletes=changeset.entries.filter(entry=>entry.op==="delete");
 const sorted=(group:readonly LandEntryV1[]):LandEntryV1[]=>{
  const byKey=new Map(group.map(entry=>[keyOf(entry.path),entry])),done=new Set<string>(),out:LandEntryV1[]=[];
  const visit=(entry:LandEntryV1,trail:Set<string>):void=>{
   if(done.has(entry.path)||trail.has(entry.path))return;
   trail.add(entry.path);
   if(/\.(?:d\.mts|mts|mjs|tsx|ts|js|jsx|cjs|cts)$/u.test(entry.path))for(const key of importKeysV1(entry.path,decoder.decode(changeset.bytes.get(entry.path)!))){const dependency=byKey.get(key);if(dependency)visit(dependency,trail);}
   trail.delete(entry.path);done.add(entry.path);out.push(entry);
  };
  for(const entry of [...group].sort((left,right)=>left.path<right.path?-1:1))visit(entry,new Set());
  return out;
 };
 return Object.freeze([...sorted(writes.filter(entry=>entry.base===null)),...sorted(writes.filter(entry=>entry.base!==null)),...deletes.sort((left,right)=>left.path<right.path?-1:1)]);
}

/** 🔢️ The generation counter of an area: odd while a landing writes its files, even otherwise; a reader that needs one consistent view reads it before and after and retries unless both reads are equal and even. */
export function landGenerationV1(lockRoot:string,area:string,limits:LandPolicyV1=rules):number{
 try{return Number(landLiveTextV1(join(lockRoot,limits.locks.generationPrefix+area)).trim())||0;}catch{return 0;}
}
const bumpGeneration=(lockRoot:string,area:string,limits:LandPolicyV1):void=>writeAtomic(join(lockRoot,limits.locks.generationPrefix+area),String(landGenerationV1(lockRoot,area,limits)+1));

/** 🔌️ The seams of the apply; tests replace them to observe the files between two renames. */
export type LandApplyPortsV1=Readonly<{lockRoot:string;before?:(step:Readonly<{phase:"temp"|"rename"|"delete";path:string;index:number}>)=>void;rename?:(from:string,to:string)=>void}>;

/** ⚛️ Applies a changeset in two phases: every new content is written and synced to a hidden temporary file beside its target first, then the files are renamed in the safe order while the area generations are odd; deletions come last. A failure restores every file already replaced. */
export function landApplyV1(root:string,changeset:LandChangesetV1,ports:LandApplyPortsV1,limits:LandPolicyV1=rules):void{
 const order=landApplyOrderV1(changeset),areas=[...new Set(order.map(entry=>entry.area))].sort(),temporaries=new Map<string,string>(),previous=new Map<string,Uint8Array|null>(),renamed:string[]=[],rename=ports.rename??renameSync;
 const target=(path:string):string=>resolve(root,path);
 try{
  order.forEach((entry,index)=>{
   if(entry.op!=="write")return;
   ports.before?.({phase:"temp",path:entry.path,index});
   const temporary=join(dirname(target(entry.path)),".land-"+process.pid+"-"+index+".tmp");
   mkdirSync(dirname(temporary),{recursive:true});
   const handle=openSync(temporary,"w");
   try{writeSync(handle,changeset.bytes.get(entry.path)!);fsyncSync(handle);}finally{closeSync(handle);}
   temporaries.set(entry.path,temporary);
  });
 }catch(error){for(const temporary of temporaries.values())rmSync(temporary,{force:true});throw refuseLandV1("failed","apply.failed",{path:"",reason:String((error as Error).message).slice(0,limits.limits.diagnosticCharacters)});}
 for(const area of areas)bumpGeneration(ports.lockRoot,area,limits);
 let failing="";
 try{
  order.forEach((entry,index)=>{
   failing=entry.path;
   previous.set(entry.path,landReadLiveBytesV1(target(entry.path)));
   ports.before?.({phase:entry.op==="write"?"rename":"delete",path:entry.path,index});
   if(entry.op==="write")rename(temporaries.get(entry.path)!,target(entry.path));else rmSync(target(entry.path),{force:true});
   renamed.push(entry.path);
  });
 }catch(error){
  for(const path of [...renamed].reverse()){const old=previous.get(path)!;if(old===null)rmSync(target(path),{force:true});else writeAtomic(target(path),old);}
  for(const temporary of temporaries.values())rmSync(temporary,{force:true});
  for(const area of areas)bumpGeneration(ports.lockRoot,area,limits);
  throw refuseLandV1("failed","apply.failed",{path:failing,reason:String((error as Error).message).slice(0,limits.limits.diagnosticCharacters)});
 }
 for(const area of areas)bumpGeneration(ports.lockRoot,area,limits);
}

/** 🔌️ The seams of the read-back: the read of one live file (`null` when absent, a throw when unreadable), the bytes the file held before the landing, the wait between two attempts and the merge. */
export type LandVerifyPortsV1=Readonly<{read?:(path:string)=>Uint8Array|null;before?:(path:string)=>Uint8Array|null;sleep?:(milliseconds:number)=>void;merge?:LandMergeV1}>;
/** 🔬️ One entry the read-back could not confirm: `unreadable` when every attempt failed to read it, `diverged` when it holds bytes that neither are the landed ones nor keep every landed hunk. */
export type LandVerifyProblemV1=Readonly<{path:string;kind:"unreadable"|"diverged";reason:string}>;
const waitSync=(milliseconds:number):void=>{if(milliseconds>0)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,milliseconds);};

const observe=(root:string,path:string):string=>{
 try{const file=resolve(root,path),info=statSync(file),bytes=landLiveBytesV1(file);return `${landHashV1(bytes).slice(0,12)} ${bytes.length} B, inode ${info.ino}, mtime ${info.mtime.toISOString()}, read ${new Date().toISOString()}`;}catch(error){return String((error as NodeJS.ErrnoException).code??(error as Error).message);}
};
/** 🔁️ Reads a landed changeset back while the landing locks are held and names every entry that is not confirmed. A read error or other bytes are read again `verify.attempts` times (the replica and the fleet touch the live tree at any moment, and an unreadable file is not a changed file); bytes that differ at the end still count as landed when the three-way merge of the bytes before the landing, the landed bytes and the live bytes has no conflict and equals the live bytes, which is exactly an edit of someone else in other hunks on top of the landing.
 * @see ./🧪️tests/🟦️.ts */
export function landVerifyAppliedV1(root:string,changeset:LandChangesetV1,ports:LandVerifyPortsV1={},limits:LandPolicyV1=rules):readonly LandVerifyProblemV1[]{
 const read=ports.read??(path=>landReadLiveBytesV1(resolve(root,path))),sleep=ports.sleep??waitSync,merge=ports.merge??landMergeGitV1,rows:LandVerifyProblemV1[]=[];
 for(const entry of changeset.entries){
  let problem:LandVerifyProblemV1|undefined;
  for(let attempt=0;attempt<limits.verify.attempts;attempt++){
   if(attempt>0)sleep(limits.verify.backoffMilliseconds*attempt);
   problem=undefined;
   let live:Uint8Array|null;
   try{live=read(entry.path);}catch(error){problem={path:entry.path,kind:"unreadable",reason:String((error as NodeJS.ErrnoException).code??(error as Error).message).slice(0,limits.limits.diagnosticCharacters)};continue;}
   if((live===null?null:landHashV1(live))===entry.after)break;
   problem={path:entry.path,kind:"diverged",reason:observe(root,entry.path)};
   const ours=changeset.bytes.get(entry.path),before=entry.op==="write"&&live!==null&&ours!==undefined?(ports.before?.(entry.path)??new Uint8Array()):undefined;
   if(before!==undefined&&ours!==undefined&&live!==null){
    const merged=merge(before,ours,live);
    if(merged!==undefined&&merged.conflicts===0&&landHashV1(merged.merged)===landHashV1(live)){problem=undefined;break;}
   }
  }
  if(problem!==undefined)rows.push(problem);
 }
 return Object.freeze(rows);
}

/** 📜️ The refusal of a failed read-back: the typed text of the first problem. */
export function landVerifyRefusalV1(problems:readonly LandVerifyProblemV1[]):ReturnType<typeof refuseLandV1>{
 const first=problems[0]!;
 return first.kind==="unreadable"?refuseLandV1("failed","apply.verify-unreadable",{path:problems.map(row=>row.path).join(", "),reason:first.reason}):refuseLandV1("failed","apply.verify-failed",{path:problems.map(row=>row.path).join(", "),observed:first.reason});
}

/** 📚️ The bytes a path held before the landing, read from the rollback point `id`; `null` when the path did not exist. */
export const landRollbackBeforeV1=(cacheDirectory:string,id:string)=>(path:string):Uint8Array|null=>{const file=join(cacheDirectory,"rollback",id,"before",path);return existsSync(file)?landLiveBytesV1(file):null;};

/** 📍️ Records the rollback point of a changeset before it is applied: the manifest and the previous bytes of every path that exists. */
export function landRecordRollbackV1(root:string,changeset:LandChangesetV1,cacheDirectory:string,atMs:number):string{
 const id=changeset.stage.id+"-"+new Date(atMs).toISOString().replace(/[-:]/gu,"").replace(/\..*/u,"")+"-"+createHash("sha256").update(changeset.entries.map(entry=>entry.path+entry.after).join("|")).digest("hex").slice(0,6),directory=join(cacheDirectory,"rollback",id);
 for(const entry of changeset.entries){const live=landReadLiveBytesV1(resolve(root,entry.path));if(live!==null)writeAtomic(join(directory,"before",entry.path),live);}
 const point:LandRollbackPointV1={version:1,id,lane:changeset.stage.lane,title:changeset.stage.title,atMs,entries:changeset.entries};
 writeAtomic(join(directory,"rollback.json"),JSON.stringify(point,null,1));
 return id;
}

/** ↩️ Builds the changeset that undoes a landing; it refuses when a landed file changed afterwards. */
export function landRollbackChangesetV1(root:string,cacheDirectory:string,id:string,limits:LandPolicyV1=rules):LandChangesetV1{
 const directory=join(cacheDirectory,"rollback",id),file=join(directory,"rollback.json");
 if(!/^[A-Za-z0-9._-]+$/u.test(id)||!existsSync(file))throw refuseLandV1("missing","rollback.unknown",{id});
 const point=readJson(file) as LandRollbackPointV1,problems=validateLandDocumentV1("RollbackPoint",point);
 if(problems.length)throw refuseLandV1("invalid","stage.invalid",{directory,details:problems.slice(0,3).join("; ")});
 const entries:LandEntryV1[]=[],bytes=new Map<string,Uint8Array>();
 for(const entry of point.entries){
  if(liveHash(root,entry.path)!==entry.after)throw refuseLandV1("stale","rollback.diverged",{path:entry.path});
  const before=join(directory,"before",entry.path);
  if(existsSync(before)){const content=landLiveBytesV1(before);entries.push({path:entry.path,op:"write",base:entry.after,after:landHashV1(content),area:entry.area});bytes.set(entry.path,content);}
  else entries.push({path:entry.path,op:"delete",base:entry.after,after:null,area:entry.area});
 }
 return Object.freeze({stage:{version:1,id:"rollback-"+id.slice(0,50),lane:point.lane,title:"Rollback of "+point.title,bases:{},deletes:[]},entries:Object.freeze(entries),bytes});
}

/** 🔐️ The held landing locks; release them right after the atomic write. */
export type LandLocksV1=Readonly<{areas:readonly string[];release:()=>void;heldMilliseconds:()=>number}>;

/** 🔒️ Takes `landing.lock.<area>` for every area in alphabetical order (no deadlock) with an owner file; a held lock is waited for up to the policy time and queued in `landing.queue.<area>`, a lock older than the stale age is reported and never stolen. */
export async function landLockV1(lockRoot:string,areas:readonly string[],owner:string,ports:Readonly<{now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;signal?:AbortSignal;notice?:(key:"lock.waiting",values:Record<string,string|number>)=>void}>={},limits:LandPolicyV1=rules):Promise<LandLocksV1>{
 const now=ports.now??Date.now,sleep=ports.sleep??((milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds))),taken:string[]=[],directory=(area:string)=>join(lockRoot,limits.locks.directoryPrefix+area),release=():void=>{for(const area of taken.splice(0).reverse())rmSync(directory(area),{recursive:true,force:true});};
 let took=0;
 try{
  for(const area of [...new Set(areas)].sort()){
   const begin=now();let queued=false;
   for(;;){
    if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");
    try{mkdirSync(directory(area));writeFileSync(join(directory(area),limits.locks.ownerFile),owner+" "+new Date(now()).toTimeString().slice(0,8)+"\n");taken.push(area);break;}
    catch(error){
     if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;
     let holder="?",age=0;
     try{holder=landLiveTextV1(join(directory(area),limits.locks.ownerFile)).trim();age=now()-statSync(directory(area)).mtimeMs;}catch{}
     if(age>limits.locks.staleMinutes*60000)throw refuseLandV1("stale","lock.stale",{area,owner:holder,minutes:limits.locks.staleMinutes});
     if(!queued){appendFileSync(join(lockRoot,limits.locks.queuePrefix+area),owner+" "+new Date(now()).toTimeString().slice(0,8)+" waiting for "+holder+"\n");queued=true;}
     if(now()-begin>=limits.locks.waitMilliseconds)throw refuseLandV1("refused","lock.busy",{area,owner:holder});
     ports.notice?.("lock.waiting",{area,owner:holder,seconds:Math.round((now()-begin)/1000)});
     await sleep(limits.locks.pollMilliseconds,ports.signal);
    }
   }
  }
  took=now();
 }catch(error){release();throw error;}
 return {areas:Object.freeze([...taken]),release,heldMilliseconds:()=>now()-took};
}

/** 🗒️ Appends the landing entry to the landings file (append-only, never a rewrite). */
export function landAppendLandingV1(root:string,wave:string,changeset:LandChangesetV1,summary:Readonly<{rollback:string;areas:readonly string[];gates:readonly string[];heldMilliseconds:number;atMs:number;note?:string}>,limits:LandPolicyV1=rules):string{
 const file=resolve(root,limits.locks.root,limits.landings.file),stamp=new Date(summary.atMs),time=String(stamp.getHours()).padStart(2,"0")+":"+String(stamp.getMinutes()).padStart(2,"0"),paths=changeset.entries.map(entry=>(entry.op==="delete"?"-":entry.base===null?"+":"~")+entry.path.split("/").slice(-3).join("/"));
 const text=`\n## ${wave} ${changeset.stage.lane}: ${changeset.stage.title||changeset.stage.id}\n- ${time} local, landed by \`repo land\` (id ${changeset.stage.id}); locks ${summary.areas.join(", ")} held ${summary.heldMilliseconds} ms for the atomic apply. Files (${paths.length}; + new, ~ changed, - deleted): ${paths.join(", ")}. Gates: ${summary.gates.join(", ")}. Rollback point \`${summary.rollback}\` (\`repo land rollback ${summary.rollback}\`).${summary.note===undefined?"":" "+summary.note+"."}\n`;
 appendFileSync(file,text);
 return file;
}

/** 🪞️ The live hash of one path, for tests and gates (`null` when the file is missing). */
export const landLiveHashV1=liveHash;

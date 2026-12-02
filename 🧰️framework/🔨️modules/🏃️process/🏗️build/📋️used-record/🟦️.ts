import {existsSync,mkdirSync,readFileSync,realpathSync,renameSync,writeFileSync} from "node:fs";
import {basename,dirname,extname,isAbsolute,join,relative,resolve,sep} from "node:path";

/** 📋️ The name of the environment variable that names the file a frozen command records the files it used in; set by the snapshot run, absent otherwise. */
export const USED_RECORD_ENVIRONMENT_V1="SEMIO_SOURCE_SNAPSHOT_USED";

const hidden=new Set(["node_modules","target",".cache",".git"]);
const bytes=(left:string,right:string):number=>Buffer.compare(Buffer.from(left),Buffer.from(right));

/** 🧭️ The checkout-relative path (`/`) of an absolute path below `root`, or nothing for a path outside it or below a folder no snapshot copies (`node_modules`, `target`, `.cache`, `.git`). */
export function usedRelativeV1(root:string,path:string):string|undefined{
 for(const base of new Set([root,(()=>{try{return realpathSync(root);}catch{return root;}})()])){
  const part=relative(base,path);
  if(part===""||part.startsWith("..")||isAbsolute(part))continue;
  const segments=part.split(sep);
  return segments.some(segment=>hidden.has(segment))?undefined:segments.join("/");
 }
 return undefined;
}

/** 🔖️ Reads the record of used files (`{version:1,paths}`); nothing when there is none or it is malformed. */
export function readUsedRecordV1(file:string):readonly string[]|undefined{
 try{const value=JSON.parse(readFileSync(file,"utf8"));return value?.version===1&&Array.isArray(value.paths)&&value.paths.every((path:unknown)=>typeof path==="string"&&path!==""&&!path.includes("\\"))?value.paths as string[]:undefined;}catch{return undefined;}
}

/** ✍️ Adds checkout-relative paths to the record named in `environment`, merged and sorted by UTF-8 bytes, written atomically; false outside a frozen run. */
export function recordUsedV1(environment:Readonly<Record<string,string|undefined>>,paths:Iterable<string>):boolean{
 const file=environment[USED_RECORD_ENVIRONMENT_V1];
 if(file===undefined)return false;
 const known=new Set(readUsedRecordV1(file)??[]);
 for(const path of paths)known.add(path);
 mkdirSync(dirname(file),{recursive:true});
 const temporary=`${file}.${process.pid}.tmp`;
 writeFileSync(temporary,JSON.stringify({version:1,paths:[...known].sort(bytes)}));
 renameSync(temporary,file);
 return true;
}

/** 📥️ Records absolute paths a command consumed (the sources of its dep-info claims, the files of the compiler's list) as checkout-relative paths below `root`; the others are dropped. Returns how many were recorded. */
export function recordUsedAbsoluteV1(environment:Readonly<Record<string,string|undefined>>,root:string,paths:Iterable<string>):number{
 if(environment[USED_RECORD_ENVIRONMENT_V1]===undefined)return 0;
 const relativePaths=new Set<string>();
 for(const path of paths){const inside=usedRelativeV1(root,path);if(inside!==undefined)relativePaths.add(inside);}
 return relativePaths.size&&recordUsedV1(environment,relativePaths)?relativePaths.size:0;
}

/** 🧾️ The sources a Makefile-style dep-info file (rustc's `.d`) names as inputs: every path after the colon of each rule (`\\ ` escapes a space, a trailing backslash continues the rule); the targets before the colon are not inputs. Sorted by UTF-8 bytes. */
export function depInfoSourcesV1(text:string):readonly string[]{
 const sources=new Set<string>();
 for(const line of text.replace(/\\\r?\n/gu," ").split(/\r?\n/u)){
  const colon=line.search(/:(?:\s|$)/u);
  if(colon<0)continue;
  for(const part of line.slice(colon+1).replace(/\\ /gu,"\u0000").split(/\s+/u))if(part!=="")sources.add(part.replace(/\u0000/gu," "));
 }
 return [...sources].sort(bytes);
}

/** 🗂️ The dep-info files that belong to the outputs of one compiler unit: a `.d` output itself, or beside any other output the file with the same stem (a library `libx-1a2b.rlib` has `x-1a2b.d`, a binary `x-1a2b` has `x-1a2b.d`). Only files that exist. */
export function depInfoFilesOfV1(filenames:readonly string[]):readonly string[]{
 const found=new Set<string>();
 for(const file of filenames){
  if(extname(file)===".d"){if(existsSync(file))found.add(file);continue;}
  const stem=basename(file,extname(file));
  for(const name of new Set([stem,stem.replace(/^lib/u,"")])){const candidate=join(dirname(file),name+".d");if(existsSync(candidate))found.add(candidate);}
 }
 return [...found].sort(bytes);
}

/** 📥️ Records the sources of the dep-info of every unit a compiler run produced, built or fresh (dep-info exists for both): paths relative to `cwd` (cargo runs rustc there) or absolute, kept when below `root`. Returns how many were recorded; a missing or unreadable `.d` is skipped. */
export function recordDepInfoUsedV1(environment:Readonly<Record<string,string|undefined>>,root:string,cwd:string,units:Iterable<readonly string[]>):number{
 if(environment[USED_RECORD_ENVIRONMENT_V1]===undefined)return 0;
 const sources=new Set<string>(),read=new Set<string>();
 for(const filenames of units)for(const info of depInfoFilesOfV1(filenames)){
  if(read.has(info))continue;
  read.add(info);
  let text:string;try{text=readFileSync(info,"utf8");}catch{continue;}
  for(const source of depInfoSourcesV1(text))sources.add(resolve(cwd,source));
 }
 return recordUsedAbsoluteV1(environment,root,sources);
}

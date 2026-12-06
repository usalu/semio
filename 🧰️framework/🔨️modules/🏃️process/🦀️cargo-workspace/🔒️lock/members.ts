import {lstatSync} from "node:fs";
import {join,posix} from "node:path";
import {GlobV1} from "../../../../📦️packages/🟦️typescript/⚙️runtime/🌐️glob/🟦️.ts";

type CargoWorkspaceMembershipV1=Readonly<{members?:unknown;exclude?:unknown}>;
const entries=(value:unknown):readonly string[]=>Array.isArray(value)?value.filter((entry):entry is string=>typeof entry==="string"):[];
const within=(value:string):boolean=>value!==".."&&!value.startsWith("../")&&!posix.isAbsolute(value)&&!value.includes("\\")&&!/^[A-Za-z]:/u.test(value);
const separators=(value:string):string=>process.platform==="win32"?value.replaceAll("\\","/"):value;
const wildcard=/[*?\[]/u;

/** 🧶 Collects physical manifests selected by Cargo workspace declarations. */
export function cargoLockMemberManifestsV1(root:string,directory:string,workspace:CargoWorkspaceMembershipV1,inventory?:readonly string[]):readonly string[]{
 const base=posix.normalize(directory);
 if(!within(base))return [];
 const excludes=entries(workspace.exclude).map(path=>posix.join(base,separators(path)).replace(/\/$/u,""));
 const literal=new Set<string>(),patterns:{glob:GlobV1;prefix:string}[]=[];
 for(const raw of entries(workspace.members)){
  const declared=separators(raw);
  if(posix.isAbsolute(declared)||/^[A-Za-z]:/u.test(declared))continue;
  const member=posix.join(base,declared).replace(/\/$/u,"");
  if(!within(member))continue;
  if(wildcard.test(declared)){
   const local=posix.relative(base,member),inside=within(local);
   const pattern=(inside?local:member).replace(/\[[^\]]*\]|[{}!\\]/gu,token=>token.startsWith("[")?token:"\\"+token);
   patterns.push({glob:new GlobV1(pattern+"/Cargo.toml"),prefix:inside&&base!=="."?base+"/":""});
  }else literal.add(posix.join(member,"Cargo.toml"));
 }
 const named=new Set(literal);
 const selected=(file:string)=>!excludes.some(path=>path==="."||file.startsWith(path+"/"));
 if(inventory!==undefined){
  if(patterns.length)for(const file of inventory)if(patterns.some(({glob,prefix})=>file.startsWith(prefix)&&glob.match(file.slice(prefix.length)))&&selected(file))named.add(file);
 }else for(const {glob,prefix} of patterns){
  for(const path of glob.scanSync({cwd:join(root,prefix),onlyFiles:true,dot:true,followSymlinks:false})){
   const file=prefix+separators(path);
   if(selected(file))named.add(file);
  }
 }
 return [...named].filter(file=>{
  if(!within(file))return false;
  let path=root;
  try{
   const parts=file.split("/");
   for(const directory of parts.slice(0,-1)){path=join(path,directory);if(!lstatSync(path,{throwIfNoEntry:false})?.isDirectory())return false;}
   return lstatSync(join(path,parts[parts.length-1]!),{throwIfNoEntry:false})?.isFile()??false;
  }catch(error){if((error as NodeJS.ErrnoException).code==="ENOTDIR")return false;throw error;}
 }).sort();
}

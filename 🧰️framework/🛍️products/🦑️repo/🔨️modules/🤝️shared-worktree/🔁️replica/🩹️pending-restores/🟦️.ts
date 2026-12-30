import {closeSync,fsyncSync,mkdirSync,openSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const fileOf=(root:string):string=>join(root,".cache","f","pending-restores.json");
const pathPattern=new RegExp(schema.properties.paths.items.pattern,"u");
let serial=0;

function pathsV1(value:unknown):string[]{
 if(typeof value!=="object"||value===null||Array.isArray(value))throw new Error("Invalid pending restores");
 const row=value as Record<string,unknown>;
 if(row.version!==1||Object.keys(row).length!==2||!Array.isArray(row.paths)||row.paths.some(path=>typeof path!=="string"||!pathPattern.test(path))||new Set(row.paths).size!==row.paths.length)throw new Error("Invalid pending restores");
 return row.paths as string[];
}

/** 📥️ Reads the durable pending restore paths, refusing malformed records. */
export function pendingRestoresV1(root:string):string[]{
 try{return pathsV1(JSON.parse(readFileSync(fileOf(root),"utf8")));}
 catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return [];throw error;}
}

/** 💾️ Atomically records the exact pending restore set in the replica's ignored local state. */
export function keepPendingRestoresV1(root:string,paths:ReadonlySet<string>):void{
 const record={version:1,paths:[...paths].sort()};pathsV1(record);
 const file=fileOf(root),directory=dirname(file),temporary=`${file}.${process.pid}.${serial++}.tmp`;
 mkdirSync(directory,{recursive:true});
 let handle:number|undefined;
 try{
  handle=openSync(temporary,"wx");writeFileSync(handle,JSON.stringify(record));fsyncSync(handle);closeSync(handle);handle=undefined;
  renameSync(temporary,file);
  if(process.platform==="win32"){const installed=openSync(file,"r+");try{fsyncSync(installed);}finally{closeSync(installed);}}
  try{const dir=openSync(directory,"r");try{fsyncSync(dir);}finally{closeSync(dir);}}catch(error){if(!["EINVAL","ENOTSUP","EOPNOTSUPP","EISDIR","EPERM","EACCES","EBADF"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
 }finally{if(handle!==undefined)closeSync(handle);rmSync(temporary,{force:true});}
}

/** ✅️ Forgets one restore only after its worktree durability barrier and its updated record succeed. */
export async function completePendingRestoreV1(root:string,paths:Set<string>,path:string,settle:()=>Promise<void>):Promise<boolean>{
 if(!paths.has(path))return false;
 await settle();
 if(!paths.has(path))return false;
 const remaining=new Set(paths);remaining.delete(path);
 keepPendingRestoresV1(root,remaining);paths.delete(path);
 return true;
}

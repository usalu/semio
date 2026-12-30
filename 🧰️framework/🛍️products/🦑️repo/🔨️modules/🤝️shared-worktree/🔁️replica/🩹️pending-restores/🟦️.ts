import {createHash,randomBytes} from "node:crypto";
import {closeSync,fsyncSync,fstatSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,realpathSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";

import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const pathPattern=new RegExp(schema.properties.rows.propertyNames.pattern,"u"),hashPattern=new RegExp(schema.properties.rows.additionalProperties.pattern,"u");
let serial=0;
const recordPath=(root:string):string=>join(root,".cache","f","pending-restores.json");
const valid=(path:string):boolean=>pathPattern.test(path);
const rowsOf=(root:string):Record<string,string>=>{
 try{const value:unknown=JSON.parse(readFileSync(recordPath(root),"utf8"));if(!value||typeof value!=="object"||(value as {version?:unknown}).version!==1)return {};const rows=(value as {rows?:unknown}).rows;if(!rows||typeof rows!=="object"||Array.isArray(rows))return {};return Object.fromEntries(Object.entries(rows).filter(([path,hash])=>valid(path)&&typeof hash==="string"&&hashPattern.test(hash)));}catch{return {};}
};
const hashAt=(root:string,path:string):string|undefined=>{
 if(!valid(path))return undefined;
 let fd:number|undefined;
 try{const base=realpathSync(root),file=join(base,...path.split("/")),real=realpathSync(file),rel=relative(base,real);if(!rel||rel===".."||rel.startsWith(".."+sep)||isAbsolute(rel))return undefined;const before=lstatSync(file,{bigint:true});if(!before.isFile()||before.isSymbolicLink())return undefined;fd=openSync(file,"r");const opened=fstatSync(fd,{bigint:true}),same=(a:typeof before,b:typeof before):boolean=>a.dev===b.dev&&a.ino===b.ino&&a.size===b.size&&a.mtimeNs===b.mtimeNs&&a.ctimeNs===b.ctimeNs;if(!same(before,opened))return undefined;const hash=createHash("sha256"),buffer=Buffer.allocUnsafe(65536);let length:number;while((length=readSync(fd,buffer,0,buffer.length,null))>0)hash.update(buffer.subarray(0,length));if(!same(opened,fstatSync(fd,{bigint:true}))||!same(opened,lstatSync(file,{bigint:true})))return undefined;return hash.digest("hex");}catch{return undefined;}finally{if(fd!==undefined)closeSync(fd);}
};

/** 💾️ Atomically records the pending restore orders with the bytes held when each was issued in the replica's ignored local state. */
export function keepPendingRestoresV1(root:string,paths:ReadonlySet<string>):void{
 const previous=rowsOf(root),rows:Record<string,string>={};
 for(const path of [...paths].sort()){if(!valid(path))throw Error("Finite relative restore path required");const hash=Object.hasOwn(previous,path)?previous[path]:hashAt(root,path);if(hash!==undefined)rows[path]=hash;}
 const file=recordPath(root),directory=dirname(file),temporary=`${file}.${process.pid}.${serial++}.tmp`;
 mkdirSync(directory,{recursive:true});
 let handle:number|undefined;
 try{
  handle=openSync(temporary,"wx");writeFileSync(handle,JSON.stringify({version:1,rows}));fsyncSync(handle);closeSync(handle);handle=undefined;
  renameSync(temporary,file);
  if(process.platform==="win32"){const installed=openSync(file,"r+");try{fsyncSync(installed);}finally{closeSync(installed);}}
  try{const dir=openSync(directory,"r");try{fsyncSync(dir);}finally{closeSync(dir);}}catch(error){if(!["EINVAL","ENOTSUP","EOPNOTSUPP","EISDIR","EPERM","EACCES","EBADF"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
 }finally{if(handle!==undefined)closeSync(handle);rmSync(temporary,{force:true});}
}

/** 🪃️ Resumes only orders whose held file still has the recorded bytes. */
export function pendingRestoresV1(root:string):string[]{const rows=rowsOf(root),paths=Object.entries(rows).filter(([path,hash])=>hashAt(root,path)===hash).map(([path])=>path).sort();if(paths.length!==Object.keys(rows).length)keepPendingRestoresV1(root,new Set(paths));return paths;}

/** 🪪️ Checks that an ordered restore still names the bytes it was allowed to replace. */
export function pendingRestoreMatchesV1(root:string,path:string):boolean{const hash=rowsOf(root)[path];return hash!==undefined&&hashAt(root,path)===hash;}

/** ✅️ Forgets one restore only after its worktree durability barrier and its updated record succeed. */
export async function completePendingRestoreV1(root:string,paths:Set<string>,path:string,settle:()=>Promise<void>):Promise<boolean>{
 if(!paths.has(path))return false;
 await settle();
 if(!paths.has(path))return false;
 const remaining=new Set(paths);remaining.delete(path);
 keepPendingRestoresV1(root,remaining);paths.delete(path);
 return true;
}

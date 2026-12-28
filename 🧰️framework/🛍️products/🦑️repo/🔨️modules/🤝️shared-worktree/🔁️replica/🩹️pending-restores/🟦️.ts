import {createHash,randomBytes} from "node:crypto";
import {closeSync,fsyncSync,fstatSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,realpathSync,renameSync,unlinkSync,writeFileSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";

const recordPath=(root:string):string=>join(root,".cache","f","pending-restores.json");
const valid=(path:string):boolean=>path.length>0&&!isAbsolute(path)&&!path.includes("\\")&&path.split("/").every(part=>part!==""&&part!=="."&&part!=="..");
const rowsOf=(root:string):Record<string,string>=>{
 try{const value:unknown=JSON.parse(readFileSync(recordPath(root),"utf8"));if(!value||typeof value!=="object"||(value as {version?:unknown}).version!==1)return {};const rows=(value as {rows?:unknown}).rows;if(!rows||typeof rows!=="object"||Array.isArray(rows))return {};return Object.fromEntries(Object.entries(rows).filter(([path,hash])=>valid(path)&&typeof hash==="string"&&/^[a-f0-9]{64}$/.test(hash)));}catch{return {};}
};
const hashAt=(root:string,path:string):string|undefined=>{
 if(!valid(path))return undefined;
 let fd:number|undefined;
 try{const base=realpathSync(root),file=join(base,...path.split("/")),real=realpathSync(file),rel=relative(base,real);if(!rel||rel===".."||rel.startsWith(".."+sep)||isAbsolute(rel))return undefined;const before=lstatSync(file,{bigint:true});if(!before.isFile()||before.isSymbolicLink())return undefined;fd=openSync(file,"r");const opened=fstatSync(fd,{bigint:true}),same=(a:typeof before,b:typeof before):boolean=>a.dev===b.dev&&a.ino===b.ino&&a.size===b.size&&a.mtimeNs===b.mtimeNs&&a.ctimeNs===b.ctimeNs;if(!same(before,opened))return undefined;const hash=createHash("sha256"),buffer=Buffer.allocUnsafe(65536);let length:number;while((length=readSync(fd,buffer,0,buffer.length,null))>0)hash.update(buffer.subarray(0,length));if(!same(opened,fstatSync(fd,{bigint:true}))||!same(opened,lstatSync(file,{bigint:true})))return undefined;return hash.digest("hex");}catch{return undefined;}finally{if(fd!==undefined)closeSync(fd);}
};

/** 🩹️ Records pending restore orders with the bytes held when each order was issued. */
export function keepPendingRestoresV1(root:string,paths:ReadonlySet<string>):void{
 const previous=rowsOf(root),rows:Record<string,string>={};for(const path of [...paths].sort()){if(!valid(path))throw Error("Finite relative restore path required");const hash=Object.hasOwn(previous,path)?previous[path]:hashAt(root,path);if(hash!==undefined)rows[path]=hash;}
 const file=recordPath(root);mkdirSync(dirname(file),{recursive:true});const temporary=file+"."+randomBytes(12).toString("hex")+".tmp";try{const fd=openSync(temporary,"wx");try{writeFileSync(fd,JSON.stringify({version:1,rows}));fsyncSync(fd);}finally{closeSync(fd);}renameSync(temporary,file);try{const directory=openSync(dirname(file),"r");try{fsyncSync(directory);}finally{closeSync(directory);}}catch{}}finally{try{unlinkSync(temporary);}catch{}}
}

/** 🪃️ Resumes only orders whose held file still has the recorded bytes. */
export function pendingRestoresV1(root:string):string[]{const rows=rowsOf(root),paths=Object.entries(rows).filter(([path,hash])=>hashAt(root,path)===hash).map(([path])=>path).sort();if(paths.length!==Object.keys(rows).length)keepPendingRestoresV1(root,new Set(paths));return paths;}

/** 🪪️ Checks that an ordered restore still names the bytes it was allowed to replace. */
export function pendingRestoreMatchesV1(root:string,path:string):boolean{const hash=rowsOf(root)[path];return hash!==undefined&&hashAt(root,path)===hash;}

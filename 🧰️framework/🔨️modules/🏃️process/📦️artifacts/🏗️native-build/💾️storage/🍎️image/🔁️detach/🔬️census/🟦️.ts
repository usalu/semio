import {createRequire} from "node:module";

/** 🔬️ The processes that hold one file, asked of the system itself: `undefined` when the system cannot answer, so that the caller asks another way and never reads silence as free. */
export type NativeImageFileCensusV1=(path:string)=>readonly number[]|undefined;

const LIBRARY="/usr/lib/libproc.dylib",ALL_PROCESSES=1,WITHOUT_EVENT_ONLY=2,SPARE=64;

type ListPidsPathV1=(type:number,info:number,path:Uint8Array,flags:number,buffer:Int32Array|null,size:number)=>number;
let system:ListPidsPathV1|null|undefined;

const load=():ListPidsPathV1|null=>{
 if(process.platform!=="darwin"||process.versions.bun===undefined)return null;
 try{
  const ffi=createRequire(import.meta.url)("bun:ffi") as {dlopen(path:string,symbols:Readonly<Record<string,Readonly<{args:readonly string[];returns:string}>>>):{symbols:Record<string,unknown>}};
  return ffi.dlopen(LIBRARY,{proc_listpidspath:{args:["u32","u32","ptr","u32","ptr","i32"],returns:"i32"}}).symbols.proc_listpidspath as ListPidsPathV1;
 }catch{return null;}
};

/** 🍎️ `proc_listpidspath` of macOS: every process that has the file open or mapped. It looks at this one file, never at the mounts of the machine, so a network volume that stopped answering does not slow it.
 * @see https://github.com/apple-oss-distributions/xnu/blob/main/libsyscall/wrappers/libproc/libproc.h
 * @see ./🧪️tests/🟦️.ts */
export const nativeImageSystemCensusV1:NativeImageFileCensusV1=path=>{
 const list=system===undefined?(system=load()):system;
 if(list===null)return undefined;
 const name=new TextEncoder().encode(path+"\0"),needed=list(ALL_PROCESSES,0,name,WITHOUT_EVENT_ONLY,null,0);
 if(needed<0)return undefined;
 const pids=new Int32Array(needed/4+SPARE),written=list(ALL_PROCESSES,0,name,WITHOUT_EVENT_ONLY,pids,pids.byteLength);
 if(written<0||written>=pids.byteLength)return undefined;
 return Object.freeze([...new Set(pids.subarray(0,written/4))].filter(pid=>pid>0).sort((left,right)=>left-right));
};

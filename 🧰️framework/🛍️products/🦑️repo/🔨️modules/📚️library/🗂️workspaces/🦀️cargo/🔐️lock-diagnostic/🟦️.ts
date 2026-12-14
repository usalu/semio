import {isAbsolute,relative,resolve,sep} from "node:path";

export type CargoLockFailurePhaseV1="selection-heal"|"membership-heal"|"refresh";
export type CargoLockFailureContextV1=Readonly<{phase:CargoLockFailurePhaseV1;compilerStore:"unverified";frames:readonly string[]}>;

/** 🔎️ Projects only bounded workspace-relative source locations; an environment never proves store authority. */
export function cargoLockFailureContextV1(root:string,stack:string,phase:CargoLockFailurePhaseV1):CargoLockFailureContextV1{
 const frames:string[]=[];
 for(const line of stack.slice(0,16384).split("\n")){
  const match=/(?:file:\/\/)?((?:[A-Za-z]:)?[\\/][^\n()]*?\.ts):(\d{1,7}):(\d{1,7})(?:\)|$)/u.exec(line);if(!match)continue;
  const path=match[1]!;if(path.split(/[\\/]/u).includes(".."))continue;
  const local=relative(resolve(root),resolve(path));if(!local||isAbsolute(local)||local===".."||local.startsWith(".."+sep)||local.length>200||/[\x00-\x1f\x7f]/u.test(local))continue;
  frames.push(local.split(sep).join("/")+":"+match[2]+":"+match[3]);if(frames.length===8)break;
 }
 return Object.freeze({phase,compilerStore:"unverified",frames:Object.freeze(frames)});
}

/** 🧾️ Reports routing facts on failure while preserving the original exception. */
export async function withCargoLockFailureContextV1<T>(root:string,stack:string,phase:CargoLockFailurePhaseV1,body:()=>Promise<T>,report:(context:CargoLockFailureContextV1)=>void):Promise<T>{
 try{return await body();}catch(error){try{report(cargoLockFailureContextV1(root,stack,phase));}catch{}throw error;}
}

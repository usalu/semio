import assert from "node:assert/strict";
import {releaseRunId} from "./release-run-cut";
/** 🪪 Requires the exact launched process and a complete terminal Repo record. */
export function proveHeldLockRecordV1(input:Readonly<{id:string;pid:number;exit:number;record:any;args:readonly string[];log:string}>){
 const {id,pid,exit,record,args,log}=input;
 assert.match(id,releaseRunId);assert(Number.isSafeInteger(pid)&&pid>0);assert(Number.isSafeInteger(exit)&&exit>=0);
 const command=new TextDecoder().decode(Buffer.from(["repo",...args].join(" ")).subarray(0,200),{stream:true});
 assert.equal(record.id,id);assert.equal(record.pid,pid);assert.equal(record.command,command);assert.equal(record.exitCode,exit);
 assert(Number.isSafeInteger(record.startedAtMs)&&Number.isSafeInteger(record.finishedAtMs)&&record.startedAtMs<=record.finishedAtMs);
 assert(exit===0?record.state==="finished":["failed","cancelled"].includes(record.state));
 if(record.capture)for(const stream of ["stdout","stderr"])assert.equal(record.capture[stream]?.completeness,"complete");
 const missing=[...new Set([...log.matchAll(/no matching package named [`']([A-Za-z0-9_-]+)[`']/gu)].map(match=>match[1]!))];
 return Object.freeze({id,pid,state:record.state as string,exitCode:exit,startedAtMs:record.startedAtMs as number,finishedAtMs:record.finishedAtMs as number,classification:exit===0?"success":missing.length===1?"missing-index":"terminal-failure",...exit!==0&&missing.length===1?{missingPackage:missing[0]}:{}});
}

/** 🛑 Settles a started child and its output pumps before propagating a transport failure. */
export async function awaitHeldChildV1(child:Readonly<{exited:Promise<number>;kill:(signal:"SIGINT")=>unknown}>,pumps:readonly Promise<void>[]):Promise<number>{
 try{const [exit]=await Promise.all([child.exited,...pumps]);return exit as number}catch(error){try{child.kill("SIGINT")}catch{}await Promise.allSettled([child.exited,...pumps]);throw error}
}

import {createMcpModelCopyStoreV1} from "../🟦️.ts";
import {acquireResourceLease} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

const[root,source,exitAt]=process.argv.slice(2) as [string,string,string];
let published=0;
const signal=new AbortController().signal;
const control={signal,remainingMilliseconds:()=>null,publish:async()=>{if(++published===Number(exitAt))process.exit(3);},yieldContinuation:async()=>{}};
const store=createMcpModelCopyStoreV1(root,{lease:acquireResourceLease,space:()=>({free:2**50,capacity:2**40}),report:line=>process.stderr.write(line)});
const copies=await store.take([{pluginId:"writer",root:source,files:["📦️component.wasm","🔣️.json"],recheck:async()=>{}}],control);
process.exit(copies?0:2);

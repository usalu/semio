import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import ts from "typescript";
import {Database} from "bun:sqlite";

test("Hub cut holder retains its supplied snapshot scope until termination",async()=>{
 const source=readFileSync(new URL("./capture-hub-cut.ts",import.meta.url),"utf8"),code=ts.transpileModule(source.replace(/^import .*;\n/gmu,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const handlers=new Map<string,()=>void>(),lines:string[]=[],digest="a".repeat(64),root="/held/"+digest.slice(0,12),received:{workspace?:string;signal?:AbortSignal;omitGeneratedOutputLinks?:boolean}={},pid=123;
 let scoped=false;
 const processPort={argv:["bun","script"],pid,cwd:()=>"/workspace",once:(name:string,fn:()=>void)=>handlers.set(name,fn),removeListener:(name:string)=>handlers.delete(name)};
 const capture=async(options:typeof received,body:(value:unknown)=>Promise<void>)=>{Object.assign(received,options);scoped=true;try{await body({id:digest.slice(0,12),digest,root});}finally{scoped=false;}};
 const delay=(_ms:number,_value:unknown,{signal}:{signal:AbortSignal})=>new Promise<void>((_done,reject)=>signal.addEventListener("abort",()=>reject(Error("aborted")),{once:true}));
 const AsyncFunction=Object.getPrototypeOf(async()=>{}).constructor,run=new AsyncFunction("process","console","resolve","delay","withCheckoutSnapshotV1","AbortController",code)(processPort,{log:(line:string)=>lines.push(line)},resolve,delay,capture,AbortController);
 await Promise.resolve();
 expect(scoped).toBe(true);expect(received.workspace).toBe("/workspace");expect(received.omitGeneratedOutputLinks).toBe(true);expect(received.signal?.aborted).toBe(false);expect(lines).toHaveLength(1);
 const row=JSON.parse(lines[0]!),db=new Database(":memory:");try{const expected=db.query("SELECT length(?1)=64 AND substr(?1,1,12)=?2 AS ok").get(row.digest,row.id) as {ok:number};expect(expected.ok).toBe(1);expect(row).toEqual({held:true,pid,id:digest.slice(0,12),digest,root});}finally{db.close();}
 handlers.get("SIGTERM")!();await run;expect(scoped).toBe(false);expect(handlers.size).toBe(0);
});

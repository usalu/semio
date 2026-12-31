import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {createUnthrottledTimeoutV1,type TimerWorkerV1} from "../../../⏳️async/🪃️continuation/🟦️.ts";
import rows from "../🧫️fixtures/poll-worker.json" with {type:"json"};

test("mounted poll uses the worker timer and retires abort listeners",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("poll.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find((item):item is import("typescript").FunctionDeclaration=>ts.isFunctionDeclaration(item)&&item.name?.text==="nextArchivePollTurnV1");if(!node)throw Error("actual poll owner required");
 const db=new Database(":memory:"),originalSet=globalThis.setTimeout;
 try{for(const row of rows){
  const posted:{id:number;ms:number}[]=[],worker:TimerWorkerV1={postMessage:message=>posted.push(message),onmessage:null,onerror:null},timeout=createUnthrottledTimeoutV1(()=>worker);let hostCalls=0;
  globalThis.setTimeout=((_run:()=>void,_delay:number)=>{hostCalls++;return 1;}) as typeof setTimeout;
  const pause=(ms:number)=>new Promise<void>(resolve=>{timeout(resolve,ms);});
  const run=new Function("unthrottledTimeout","unthrottledPause","archivePollPauseMsV1",ts.transpileModule(node.getText(tree).replace(/^export\s/u,"")+";return nextArchivePollTurnV1",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText)(timeout,pause,(advanced:boolean)=>advanced?0:32) as (advanced:boolean,signal?:AbortSignal,observed?:boolean)=>Promise<void>;
  const controller=new AbortController(),signal=controller.signal,add=signal.addEventListener.bind(signal),remove=signal.removeEventListener.bind(signal),listeners=new Set<EventListenerOrEventListenerObject>();
  signal.addEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:unknown)=>{if(type==="abort")listeners.add(listener);add(type,listener,options as AddEventListenerOptions);}) as typeof signal.addEventListener;
  signal.removeEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:unknown)=>{if(type==="abort")listeners.delete(listener);remove(type,listener,options as EventListenerOptions);}) as typeof signal.removeEventListener;
  if(row.preaborted)controller.abort();let completions=0;const pending=run(row.advanced,signal,row.observed).then(()=>{completions++;});
  const expected=db.query("select case when ?1=1 and ?2=0 then 0 else 1 end posted, case when ?1=0 and ?2=0 then 1 else 0 end listeners").get(Number(row.preaborted),Number(row.observed)) as {posted:number;listeners:number};
  expect(hostCalls,row.id).toBe(0);expect(posted.length,row.id).toBe(expected.posted);expect(listeners.size,row.id).toBe(expected.listeners);if(posted.length)expect(posted[0]!.ms).toBe(row.delay);
  if(row.abort)controller.abort();if(posted.length)worker.onmessage!({data:posted[0]!.id});await pending;await Promise.resolve();expect(completions).toBe(1);expect(listeners.size).toBe(0);
  if(posted.length)worker.onmessage!({data:posted[0]!.id});await Promise.resolve();expect(completions).toBe(1);
 }}finally{globalThis.setTimeout=originalSet;db.close();}
});

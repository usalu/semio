/** 🐍️ Contract: `repo dependencies ensure` synchronizes the Python environment only while it is missing, `sync --all` always, and neither a scoped sync nor a lock refresh ever; the rows are language-agnostic data.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {ensureMissingPythonV1,pythonSyncDueV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

for(const row of fixture.rows)test("python sync due: "+row.name,()=>{
 expect(pythonSyncDueV1(row.mode as "sync"|"lock"|"ensure",{kind:row.selection as "all"|"scope"},row.missing)).toBe(row.due);
});

for(const row of fixture.ensureCapacity)test("python ensure admission: "+row.name,async()=>{
 const signal=new AbortController(),events:string[]=[];
 let missing=row.before,outcome="ok";
 try{
  await ensureMissingPythonV1(
   ()=>{events.push("check");signal.signal.throwIfAborted();},
   async()=>{events.push("inspect");await Promise.resolve();return missing;},
   async run=>{
    events.push(row.grant);
    if(row.grant==="refused")throw new Error("refused");
    await Promise.resolve();
    if(row.grant==="cancelled"||row.grant==="cancel-at-grant")signal.abort(new Error("cancelled"));
    if(row.grant==="cancelled")signal.signal.throwIfAborted();
    missing=row.after;
    await run();
   },
   async()=>{events.push("sync");},
  );
 }catch(error){outcome=(error as Error).message;}
 expect({events,outcome}).toEqual({events:row.trace,outcome:row.outcome});
});

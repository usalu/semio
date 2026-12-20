import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔁️refresh.json";
import {McpCatalogStaleV1,createMcpCatalogRefreshV1} from "../🟦️.ts";
import {FileObservationErrorV1,type FileObservationRefusalV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import physicalCases from "./physical-refusals.json";

test.each(cases)("catalog retry requires a stale receipt: $name",async row=>{
 using db=new Database(":memory:");
 const expected=!!(db.query("select ?1 and ?2=0 as ok").get(+row.stale,row.status) as {ok:number}).ok;
 expect(expected).toBe(row.accepted);
 const signal=new AbortController().signal;let checks=0,stages=0;
 const refresh=createMcpCatalogRefreshV1(async()=>{stages++;return row.status},signal);
 const attempt=refresh(async()=>{if(++checks===1)throw row.stale?new McpCatalogStaleV1():Error("foreign");return "verified"},signal);
 if(expected)expect(await attempt).toBe("verified");else await expect(attempt).rejects.toThrow();
 expect(stages).toBe(row.stale?1:0);
});

test("concurrent stale requests share a refresh and cancellation is independent",async()=>{
 const owner=new AbortController(),first=new AbortController(),second=new AbortController();let finish!:(status:number)=>void,stages=0;
 const refresh=createMcpCatalogRefreshV1(()=>{stages++;return new Promise<number>(resolve=>{finish=resolve})},owner.signal);
 const make=()=>{let calls=0;return async()=>{if(++calls===1)throw new McpCatalogStaleV1();return calls}};
 const a=refresh(make(),first.signal),b=refresh(make(),second.signal);await Promise.resolve();await Promise.resolve();first.abort(Error("cancelled"));await expect(a).rejects.toThrow("cancelled");finish(0);expect(await b).toBe(2);expect(stages).toBe(1);
});

test("cancellation while inspecting cannot admit a publisher",async()=>{
 const controller=new AbortController();let finish!:(value:string)=>void;
 const refresh=createMcpCatalogRefreshV1(async()=>0,new AbortController().signal);
 const pending=refresh(()=>new Promise<string>(resolve=>{finish=resolve}),controller.signal);
 controller.abort(Error("cancelled"));finish("publisher");await expect(pending).rejects.toThrow("cancelled");
});

test("only a typed physical replacement requests a fresh catalog observation",async()=>{
 using db=new Database(":memory:");
 for(const {code,retry} of physicalCases){
  expect(Boolean((db.query("select ? = 'changed' as retry").get(code) as {retry:number}).retry)).toBe(retry);
  let checks=0,stages=0;const signal=new AbortController().signal;
  const refresh=createMcpCatalogRefreshV1(async()=>{stages++;return 0},signal);
  const result=refresh(async()=>{if(++checks===1)throw new FileObservationErrorV1(code as FileObservationRefusalV1,"/catalog/🧾️receipt.json");return "verified"},signal);
  if(retry)expect(await result).toBe("verified");else await expect(result).rejects.toMatchObject({code});
  expect(stages).toBe(Number(retry));expect(checks).toBe(retry?2:1);
 }
});

test("cancellation wins over a simultaneous physical change",async()=>{
 const owner=new AbortController(),request=new AbortController(),reason=Error("stopped");let stages=0;
 const refresh=createMcpCatalogRefreshV1(async()=>{stages++;return 0},owner.signal);
 const pending=refresh(async()=>{request.abort(reason);throw new FileObservationErrorV1("changed","/catalog/🧾️receipt.json");},request.signal);
 await expect(pending).rejects.toBe(reason);expect(stages).toBe(0);
});

test("a post-refresh physical replacement is re-observed without restaging",async()=>{
 let checks=0,stages=0;const signal=new AbortController().signal;
 const refresh=createMcpCatalogRefreshV1(async()=>{stages++;return 0},signal);
 const result=await refresh(async()=>{checks++;if(checks===1)throw new McpCatalogStaleV1();if(checks===2)throw new FileObservationErrorV1("changed","/catalog/🧾️receipt.json");return "verified"},signal);
 expect(result).toBe("verified");expect(checks).toBe(3);expect(stages).toBe(1);
});

test("repeated physical replacement is bounded",async()=>{
 let checks=0;const signal=new AbortController().signal;
 const refresh=createMcpCatalogRefreshV1(async()=>0,signal);
 await expect(refresh(async()=>{checks++;throw new FileObservationErrorV1("changed","/catalog/🧾️receipt.json");},signal)).rejects.toMatchObject({code:"changed"});
 expect(checks).toBe(3);
});

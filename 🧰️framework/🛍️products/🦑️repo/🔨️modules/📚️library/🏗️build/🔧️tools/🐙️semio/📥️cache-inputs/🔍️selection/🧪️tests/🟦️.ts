import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {once} from "node:events";
import {createInterface} from "node:readline";
import {semioSelectFilesV1} from "../../../🟦️.ts";
import {decodeCacheSelectionV1,encodeCacheSelectionInventoryV1} from "../🟦️.ts";
import schema from "../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

test("retained Semio file selection agrees with the neutral portable cases",()=>{
 const inventory=[...fixture.paths].sort();
 for(const row of fixture.cases){
  const retained=semioSelectFilesV1(inventory,row.include,row.exclude);
  if(row.selected!==null)expect(retained,row.name).toEqual(row.selected);
 }
});


const executable=process.env.SEMIO_TEST_SELECTION_WORKER;
if(executable)test("native cache selection anchors one inventory and defers the whole unsupported query",async()=>{
 const policy=schema.definitions.Port.const,inventory=[...fixture.paths].sort(),controller=new AbortController();
 const signal=controller.signal,input=await encodeCacheSelectionInventoryV1(inventory,signal);
 expect(input).toBeDefined();
 const child=spawn(executable,[policy.argument],{stdio:["pipe","pipe","pipe"],signal});
 const exit=once(child,"exit"),lines=createInterface({input:child.stdout})[Symbol.asyncIterator]();
 const response=async()=>JSON.parse((await lines.next()).value);
 const send=(line:string)=>new Promise<void>((resolve,reject)=>child.stdin.write(line,error=>error?reject(error):resolve()));
 try{
  expect((await lines.next()).value).toBe(policy.ready);
  await send(input!);
  expect(await response()).toEqual({version:1,kind:"ready"});
  for(const row of fixture.cases){
   await send(JSON.stringify({version:1,kind:"query",include:row.include,exclude:row.exclude})+"\n");
   const result=await response();
   if(row.selected===null)expect(result,row.name).toEqual({version:1,kind:"defer"});
   else expect(decodeCacheSelectionV1(inventory,result.indices),row.name).toEqual(semioSelectFilesV1(inventory,row.include,row.exclude));
  }
  await send('{"version":1,"kind":"finish"}\n');child.stdin.end();
  expect(await exit).toEqual([0,null]);
 }finally{if(child.exitCode===null&&child.signalCode===null)child.kill();}
 expect(()=>decodeCacheSelectionV1(inventory,"ffff")).toThrow();
 expect(()=>decodeCacheSelectionV1(inventory,"FG01")).toThrow();
 expect(await encodeCacheSelectionInventoryV1(["x","a"],signal)).toBeUndefined();
 expect(await encodeCacheSelectionInventoryV1(["x","x"],signal)).toBeUndefined();
 controller.abort(Error("selection stopped"));
 await expect(encodeCacheSelectionInventoryV1(inventory,signal)).rejects.toThrow("selection stopped");
});

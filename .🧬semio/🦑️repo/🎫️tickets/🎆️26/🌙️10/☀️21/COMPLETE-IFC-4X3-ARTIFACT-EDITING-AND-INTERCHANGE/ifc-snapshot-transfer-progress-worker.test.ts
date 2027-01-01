/** 🧪 Verifies that a real IFC worker announces the packing phase before transferring the snapshot. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Worker} from "node:worker_threads";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

test("the built native worker announces snapshot packing before the header",async()=>{
 const root=resolve(process.env.IFC_POC_TEST_DIR??"");
 const files=await readPinnedStandaloneIfcSite(root,process.env.IFC_POC_TEST_MANIFEST??"");
 const source=files.get("wall.ifc")!.toString("utf8");
 const worker=new Worker(new URL("./ifc-deferred-edition-thread.ts",import.meta.url),{
  workerData:{workerUrl:pathToFileURL(resolve(root,"edition-worker.js")).href},
 });
 try{
  const report=await new Promise<Array<{completed:number;total:number}>>((accept,reject)=>{
   const completed:Array<{completed:number;total:number}>=[];
   worker.on("error",reject);
   worker.on("message",result=>{
    if(result.kind==="progress"&&result.phase==="snapshot-planning")completed.push({completed:result.completed,total:result.total});
    if(result.kind==="ifc4x3-header")accept(completed);
    if(result.kind==="error"||result.kind==="ifc4x3-error")reject(Error(result.message));
   });
   worker.postMessage({kind:"ifc4x3-preview",source});
  });
  expect(report[0]).toEqual({completed:0,total:0});
  expect(report.every((phase,i)=>phase.total===0&&(!i||phase.completed>report[i-1]!.completed))).toBe(true);
 }finally{await worker.terminate();}
},15000);

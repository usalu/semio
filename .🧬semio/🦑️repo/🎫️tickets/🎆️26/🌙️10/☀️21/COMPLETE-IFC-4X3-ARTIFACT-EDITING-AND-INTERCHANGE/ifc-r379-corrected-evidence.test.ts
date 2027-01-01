/** 🛂 Exercises complete managed correction accounting and refusal boundaries. */
import {expect,test} from "bun:test";
import {basename} from "node:path";
import {integratedEvidenceSlices,integratedPin,integratedPlan} from "./ifc-integrated-release-evidence.ts";
import {correctionSlices,correctedFiles,correctionHeadings,correctionSource} from "./ifc-r379-texture-slice.ts";
import {parseCorrectedReleaseEvidence} from "./ifc-r379-corrected-evidence.ts";

const registry="a".repeat(64),wrong="Texture transform unsupported",timeout="TimeoutError: waitForFunction: Timeout 15000ms exceeded.";
const record={state:"failed",exitCode:1,command:"ifc-integrated-sweep --run"};
const source=await correctionSource();
const rerun={state:"finished",exitCode:0,command:"ifc-r379-texture-slice "+source};
function output(paths:string[],index:number,corrected=false){
 const entry=correctionSlices.find(item=>item.index===index);
 const log=["bun test v1.2.0"];
 correctionHeadings(paths).forEach((heading,at)=>{
  log.push(heading);
  const target=entry&&heading.endsWith("/"+(corrected?entry.updated:entry.old)+":");
  if(target&&!corrected){
   if(index===25)log.push(timeout,"log: []","      at open (/test/ifc-authored-solid-app-browser.test.ts:13:13)",
    "      at /test/ifc-authored-solid-app-browser.test.ts:58:10");
   else log.push("error: expect(received).toContain(expected)","",'Expected to contain: "'+wrong+'"',
    'Received: "Type geometry · #43 · 2 diagnostics · Pixel texture · Stored colors · Solid verification omitted"');
   log.push("(fail) "+entry.stale+" [3ms]");
  }else log.push("(pass) "+(target?entry.replacement:"case "+at)+" [3ms]");
 });
 const fail=entry&&!corrected?1:0;
 if(fail&&index===0)log.push("1 test failed:","(fail) "+entry!.stale+" [3ms]");
 log.push((paths.length-fail)+" pass",fail+" fail",paths.length+" expect() calls","Ran "+paths.length+" tests across "+paths.length+" files. [1s]");
 return log.join("\n");
}
const outcomes=integratedEvidenceSlices.map(({files},index)=>{
 const fail=correctionSlices.some(row=>row.index===index),count=fail?0:files.length;
 return {index,exit:fail?1:0,cases:count,assertions:count};
});
const uniqueFiles=new Set(integratedEvidenceSlices.flatMap(row=>row.files)).size;
const original=integratedEvidenceSlices.map((slice,index)=>output(slice.files,index)+"\n"+JSON.stringify({
 slice:index+"/"+integratedEvidenceSlices.length,candidate:slice.candidate,registry,manifestSha256:integratedPin,
 files:slice.files.map(path=>basename(path)),...(slice.engine?{engine:slice.engine}:{}),...outcomes[index],
})).join("\n")+"\n"+JSON.stringify({mode:"--run",registry,manifestSha256:integratedPin,plan:integratedPlan,uniqueFiles,outcomes});
const corrected=correctionSlices.map(entry=>{
 const files=correctedFiles(entry);
 return output(files,entry.index,true)+"\n"+JSON.stringify({
  correction:"r379-texture-slice",index:entry.index,registry,manifest:integratedPin,source,files:files.map(path=>basename(path)),
  cases:files.length,assertions:files.length,
 });
}).join("\n");
const parse=(a=original,b=corrected,receipt=rerun)=>parseCorrectedReleaseEvidence(record,a,registry,receipt,b);

test("replaces all three complete slices for the observed historical failures",async()=>{
 const files=integratedEvidenceSlices.reduce((sum,row)=>sum+row.files.length,0);
 expect(await parse()).toEqual({uniqueFiles,files,cases:files,assertions:files});
});
test("rejects other failures, altered tests, unpinned evidence and missing slices",async()=>{
 await expect(parse(original.replace(wrong,"other"))).rejects.toThrow();
 await expect(parse(original.replace(timeout,"other timeout"))).rejects.toThrow();
 await expect(parse(original.replace("test.ts:58:10","test.ts:33:10"))).rejects.toThrow();
 await expect(parse(original,corrected.replace("case 0","different case"))).rejects.toThrow();
 await expect(parse(original,corrected,{...rerun,command:"other"})).rejects.toThrow();
 await expect(parse(original,corrected.replace(integratedPin,"0".repeat(64)))).rejects.toThrow();
 await expect(parse(original,corrected.replace(correctionSlices[0]!.replacement,"different proof"))).rejects.toThrow();
 await expect(parse(original.replace('"index":1,"exit":0','"index":1,"exit":1'))).rejects.toThrow();
 await expect(parse(original,corrected.split("\n").slice(0,-1).join("\n"))).rejects.toThrow();
});

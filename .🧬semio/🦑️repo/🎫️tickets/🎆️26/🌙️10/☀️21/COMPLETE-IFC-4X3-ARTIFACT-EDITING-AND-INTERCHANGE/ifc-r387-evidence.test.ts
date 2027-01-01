/** 🛂 Exercises strict R387 qualification receipt accounting. */
import {expect,test} from "bun:test";
import {basename} from "node:path";
import {r387Files,r387Heading,r387Pin,r387Plan,r387Slices} from "./ifc-r387-browser-sweep.ts";
import {parseR387Evidence} from "./ifc-r387-evidence.ts";

const registry="a".repeat(64),record={state:"finished",exitCode:0,command:"ifc-r387-browser-sweep --run"};
const outcomes=r387Slices.map((row,index)=>({index,exit:0,cases:row.files.length,assertions:row.files.length}));
const files=outcomes.reduce((sum,row)=>sum+row.cases,0);
const log=r387Slices.map((row,index)=>["bun test v1.4.2",
 ...row.files.flatMap(path=>[r387Heading(path),"(pass) complete "+basename(path)+" [2ms]"]),
 row.files.length+" pass","0 fail",row.files.length+" expect() calls",
 "Ran "+row.files.length+" tests across "+row.files.length+" files. [1s]",
 JSON.stringify({slice:row.name,registry,manifestSha256:r387Pin,files:row.files.map(path=>basename(path)),...outcomes[index]}),
].join("\n")).join("\n")+"\n"+JSON.stringify({mode:"--run",registry,manifestSha256:r387Pin,plan:r387Plan,uniqueFiles:r387Files,outcomes});

test("credits every exact succeeding file and slice with terminal accounting",()=>{
 expect(parseR387Evidence(record,log,registry)).toEqual({uniqueFiles:r387Files,files,cases:files,assertions:files});
});
test("rejects replacement, missing, failed, skipped or off-pin evidence",()=>{
 expect(()=>parseR387Evidence(record,log.replace("(pass)","(skip)"),registry)).toThrow();
 expect(()=>parseR387Evidence(record,log.replace(r387Pin,"b".repeat(64)),registry)).toThrow();
 expect(()=>parseR387Evidence(record,log.replace('"index":1,"exit":0','"index":1,"exit":1'),registry)).toThrow();
 expect(()=>parseR387Evidence(record,log.replace(/^\{"slice":[^\n]+$/mu,""),registry)).toThrow();
 expect(()=>parseR387Evidence({...record,state:"failed",exitCode:1},log,registry)).toThrow();
});

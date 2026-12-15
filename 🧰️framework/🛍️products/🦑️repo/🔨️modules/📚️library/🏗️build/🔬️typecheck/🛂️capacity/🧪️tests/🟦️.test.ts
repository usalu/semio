import {mkdtempSync} from "node:fs";
import {tmpdir} from "node:os";
import {isAbsolute,join} from "node:path";
import {test,expect} from "bun:test";
import fixture from "./🔣️.json" with {type:"json"};
import {withTypecheckCompilerCapacityV1,typecheckSelectionFilesV1} from "../🟦️.ts";
import {writeFileSync} from "node:fs";
import policy from "../../🔣️.json" with {type:"json"};

test("compiler grant reaches only the child and is released on every outcome",async()=>{
 let releases=0;
 const preempt=new AbortController();
 const hold=async(options:any,body:any)=>{expect(isAbsolute(options.directory)).toBe(true);expect(options.request.fixedMegabytes).toBe(fixture.expectedMegabytes);try{return await body({environment:{SEMIO_HOST_CAPACITY_GRANT:fixture.grant},preempted:preempt.signal});}finally{releases++;}};
 const original={EXISTING:"yes",SEMIO_HOST_CAPACITY_DIRECTORY:mkdtempSync(join(tmpdir(),"typecheck-capacity-"))},stop=new AbortController();
 await withTypecheckCompilerCapacityV1(original,undefined,async(environment,signal)=>{expect(environment.SEMIO_HOST_CAPACITY_GRANT).toBe(fixture.grant);expect(signal.aborted).toBe(false);},hold);
 expect(original.EXISTING).toBe("yes");
 await expect(withTypecheckCompilerCapacityV1(original,undefined,async()=>{throw Error("child failed");},hold)).rejects.toThrow("child failed");
 await withTypecheckCompilerCapacityV1(original,stop.signal,async(_environment,signal)=>{stop.abort();expect(signal.aborted).toBe(true);},hold);
 await withTypecheckCompilerCapacityV1(original,undefined,async(_environment,signal)=>{preempt.abort();expect(signal.aborted).toBe(true);},hold);
 await expect(withTypecheckCompilerCapacityV1(original,stop.signal,async()=>{},hold)).rejects.toBeDefined();
 expect(releases).toBe(4);
});

test("caller cancellation while waiting for capacity prevents the compiler from starting",async()=>{
 const stop=new AbortController();
 let starts=0;
 const wait=async(options:any)=>{stop.abort(Error("stop during admission"));options.control.signal.throwIfAborted();throw Error("missing original cancellation");};
 await expect(withTypecheckCompilerCapacityV1({},stop.signal,async()=>{starts++;},wait)).rejects.toThrow("stop during admission");
 expect(starts).toBe(0);
});

test("a small selection asks the machine queue for a small reservation, a large one for the cold gate default, each in its own learned class",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"typecheck-capacity-")),seen:{files:number|undefined;megabytes:number;lineage:string}[]=[];
 const hold=async(options:any,body:any)=>{seen.push({files:undefined,megabytes:options.request.fixedMegabytes,lineage:"x"});return body({environment:{},preempted:undefined});};
 for(const count of [1,policy.compiler.small.maximumFiles,policy.compiler.small.maximumFiles+1,undefined])await withTypecheckCompilerCapacityV1({SEMIO_HOST_CAPACITY_DIRECTORY:directory},undefined,async()=>{},hold,count);
 expect(seen.map(row=>row.megabytes)).toEqual([policy.compiler.small.megabytes,policy.compiler.small.megabytes,fixture.expectedMegabytes,fixture.expectedMegabytes]);
});

test("the selected files of a configuration are counted from its own files list, never guessed",()=>{
 const directory=mkdtempSync(join(tmpdir(),"typecheck-selection-"));
 const write=(name:string,text:string)=>{const path=join(directory,name);writeFileSync(path,text);return path;};
 expect(typecheckSelectionFilesV1(write("a.json",JSON.stringify({files:["a","b","c"],include:[]})))).toBe(3);
 expect(typecheckSelectionFilesV1(write("b.json",JSON.stringify({include:["x/**/*"]})))).toBeUndefined();
 expect(typecheckSelectionFilesV1(write("c.json","not json"))).toBeUndefined();
 expect(typecheckSelectionFilesV1(join(directory,"absent.json"))).toBeUndefined();
});

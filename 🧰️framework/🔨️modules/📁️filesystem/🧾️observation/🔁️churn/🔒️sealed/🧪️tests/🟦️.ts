import {expect,test} from "bun:test";
import {concurrentEditWireV1} from "../../🟦️.ts";
import {enterSealedPhaseV1,runSealedPhaseV1,sealedPhaseV1} from "../🟦️.ts";
import {runWithStaleReexecV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🔄️reexec/🟨️.mjs";

const edit=()=>concurrentEditWireV1("bytes","/w/Cargo.lock","edited");
test("an edit escaping the sealed phase reruns the phase on the same inputs and reports the drift once at the end",async()=>{
 const lines:string[]=[],runs:number[]=[];
 const value=await runSealedPhaseV1(async rerun=>{runs.push(rerun);if(rerun<2)throw edit();return "built";},{environment:{SEMIO_LANGUAGE:"en"},report:line=>lines.push(line)});
 expect(value).toBe("built");expect(runs).toEqual([0,1,2]);
 expect(lines).toHaveLength(3);expect(lines[0]).toContain("/w/Cargo.lock");expect(lines[2]).toContain("2 time(s)");
 const german=[];await runSealedPhaseV1(async rerun=>{if(rerun<1)throw edit();},{environment:{SEMIO_LANGUAGE:"de"},report:line=>german.push(line)});
 expect(german[0]).toContain("versiegelten");
 expect(sealedPhaseV1()).toBe(false);
});
test("a failure that is no edit, and an exhausted budget, are the phase's failure",async()=>{
 await expect(runSealedPhaseV1(async()=>{throw new Error("compile error");},{report:()=>{}})).rejects.toThrow("compile error");
 let runs=0;await expect(runSealedPhaseV1(async()=>{runs++;throw edit();},{report:()=>{}})).rejects.toBeDefined();expect(runs).toBe(9);
});
test("inside the sealed phase the restart wrapper never restarts the command on an edit; outside it does",async()=>{
 const options=(launched:string[])=>({outermost:true,write:()=>{},sleep:async()=>{},launch:async()=>{launched.push("launch");return 0;},environment:{},argv:["repo","run","x"],execPath:"repo",execArgv:[]});
 const outside:string[]=[],inside:string[]=[];
 await runWithStaleReexecV1(async()=>{throw edit();},options(outside)).catch(()=>{});
 expect(outside).toEqual(["launch"]);
 const leave=enterSealedPhaseV1();
 try{await expect(runWithStaleReexecV1(async()=>{throw edit();},options(inside))).rejects.toBeDefined();}finally{leave();}
 expect(inside).toEqual([]);
});

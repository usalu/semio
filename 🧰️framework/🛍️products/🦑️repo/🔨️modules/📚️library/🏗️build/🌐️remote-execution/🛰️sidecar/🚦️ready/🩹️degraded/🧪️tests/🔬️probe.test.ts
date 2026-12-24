import {expect,test} from "bun:test";
import {createReadyProbesV1,readyProbeFaultV1} from "../🔬️probe/🟦️.ts";

/** 🔬️ A probe round answers per capability and is repeated only after ten minutes. */
test("a probe round names the broken capability and is cached",async()=>{
 let now=0,calls=0;
 const read=createReadyProbesV1({root:".",environment:{},repo:()=>"/bin/repo",now:()=>now,run:async(program,args)=>{calls++;return args[0]==="metadata"?"registry not mounted":null;}});
 expect(read()).toBeUndefined();await Bun.sleep(5);
 expect(read()).toEqual({cargo:"cargo metadata: registry not mounted",tools:null,run:null});
 const after=calls;now=599_999;read();await Bun.sleep(5);expect(calls).toBe(after);
 now=600_000;read();await Bun.sleep(5);expect(calls).toBeGreaterThan(after);
});

test("a probe fault is the last line that names an error",()=>{
 expect(readyProbeFaultV1("error: process didn't exit successfully\n--- stderr\n  error: refused\n  run it through the launcher\n","x")).toBe("error: refused");
 expect(readyProbeFaultV1("command not found\n\n","x")).toBe("command not found");
 expect(readyProbeFaultV1("","x")).toBe("x");
});

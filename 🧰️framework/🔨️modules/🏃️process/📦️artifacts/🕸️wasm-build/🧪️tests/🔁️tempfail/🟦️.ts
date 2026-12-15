/** 🔁️ Contract: the owned wasm Cargo command classifies its failure by the typed admission-tempfail evidence of its output, counts the units it started and no admission refused as progress, and leaves every other failure unchanged.
 * @see ../../../🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts */
import {test,expect} from "bun:test";
import * as wasm from "../../🟦️.ts";
import {finishedUnitsV1,isCargoAdmissionTempfailEvidenceV1} from "../../../🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";

const run=(lines:string[])=>withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:wasm-tempfail",maximumElapsedMilliseconds:30000},{},Date.now()),async invocation=>{
 const control=createIssuedResourceControlV1(invocation,"test:wasm-tempfail",0);let failure:unknown;const before=finishedUnitsV1();
 try{await wasm.runWasmBuildCommandV1(process.execPath,["-e",`process.stderr.write(${JSON.stringify(lines.join("\n")+"\n")});process.exitCode=1;`],{cwd:process.cwd(),environment:process.env,label:"wasm-tempfail",signal:control.signal,control});}catch(error){failure=error;}
 return {failure,progress:finishedUnitsV1()-before};
});
const waited=["   Compiling cfg-if v1.0.5","   Compiling kurbo v0.13.1","[unit-cache] [admission-tempfail] NOT RUN (capacity, retry later): parent memory wait limit reached for kurbo, not a compile error, after 128 s","error: could not compile `kurbo` (lib)"];

test("a wasm build that ended only on a unit that waited too long is a typed tempfail and reports the units that did compile",async()=>{
 const {failure,progress}=await run(waited);
 expect(isCargoAdmissionTempfailEvidenceV1((failure as Error).cause)).toBe(true);expect(progress).toBe(1);
});

test("a compile error beside a waiting unit stays the original failure",async()=>{
 const {failure}=await run([...waited,"error[E0425]: cannot find value `x` in this scope"]);
 expect(failure).toBeDefined();expect(isCargoAdmissionTempfailEvidenceV1((failure as Error).cause)).toBe(false);
});

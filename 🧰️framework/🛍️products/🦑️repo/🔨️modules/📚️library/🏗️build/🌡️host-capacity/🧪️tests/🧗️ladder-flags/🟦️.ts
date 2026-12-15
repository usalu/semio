/** 🧗️ Contract: `repo capacity run --class=<interactive|batch|speculative>` names the class of the run and `--pausable` declares that a speculative run may be stopped with SIGSTOP instead of cancelled; `critical` and unknown names are refused, never guessed.
 * @see ../../⌨️command/🟦️.ts (`prepareCapacityRunV1`)
 * @see ../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧗️ladder/🟦️.ts */
import{expect,test}from"bun:test";
import{BUILD_HOST_CAPACITY_POLICY_V1}from"../../🟦️.ts";
import{prepareCapacityRunV1}from"../../⌨️command/🟦️.ts";

const context={environment:{SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv,unitHistory:undefined},prepare=(head:readonly string[])=>prepareCapacityRunV1(head,["true"],context as never,BUILD_HOST_CAPACITY_POLICY_V1,()=>"same-request-id");

test("a run names its class and declares itself pausable",async()=>{
 const speculative=await prepare(["--memory=1024","--class=speculative","--pausable"]);
 expect(speculative.request.priority).toBe("speculative");
 expect(speculative.request.pausable).toBe(true);
 const plain=await prepare(["--memory=1024"]);
 expect(plain.request.priority).toBe("batch");
 expect(plain.request.pausable).toBeUndefined();
 expect((await prepare(["--memory=1024","--class=interactive"])).request.priority).toBe("interactive");
});

test("critical and unknown class names are refused",async()=>{
 for(const name of ["critical","urgent",""])await expect(prepare(["--memory=1024",`--class=${name}`])).rejects.toBeDefined();
});

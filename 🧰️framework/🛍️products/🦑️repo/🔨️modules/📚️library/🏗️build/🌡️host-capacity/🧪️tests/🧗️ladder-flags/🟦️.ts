/** 🧗️ Contract: `repo capacity run --class=<interactive|batch|speculative>` names the class of the run and `--pausable` declares that a speculative run may be stopped with SIGSTOP instead of cancelled; `critical` and unknown names are refused, never guessed.
 * @see ../../⌨️command/🟦️.ts (`prepareCapacityRunV1`)
 * @see ../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧗️ladder/🟦️.ts */
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import cases from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🧪️tests/class-flags.json" with {type:"json"};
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

test("elastic publication keeps an exact speculative booking and never upgrades other classes",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query<{allowed:number},[number,number]>("SELECT ?1 AND ?2 AS allowed");
 for(const row of cases.filter(row=>row.args.includes("--elastic"))){
  const flags=row.args.slice(0,row.args.indexOf("--"));
  const allowed=Boolean(oracle.get(Number(flags.includes("--memory=2048")),Number(flags.includes("--class=speculative")))!.allowed);
  if(!allowed){await expect(prepare(flags),row.name).rejects.toThrow("explicit speculative command memory reservation");continue;}
  const {request}=await prepare(flags);
  expect(request.priority,row.name).toBe("speculative");
  expect(request.elastic,row.name).toBe(true);
  expect(request.minimumMegabytes,row.name).toBe(2048);
  expect(request.perJobMegabytes,row.name).toBe(2048);
 }
});

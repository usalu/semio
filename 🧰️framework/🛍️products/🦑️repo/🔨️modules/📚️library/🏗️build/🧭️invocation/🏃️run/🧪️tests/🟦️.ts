/** 🚨️ Contract: the last line of a failed planned run names the first failing task and its first error line in both languages, and only without a failure points to the output above.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{runFailureTextV1,withPlanHandoffV1}from"../🟦️.ts";
import{PLAN_HANDOFF_V1}from"../../🛰️plan/🟦️.ts";

const plan={scoped:{tasks:[1,2,3]},stale:["a:b"]};

test("a failed run names its first failing task and first error line instead of pointing to the output",()=>{
 const failure={kind:"cargo",task:"semio-a",line:"x.rs:1:2: error[E0308]: mismatched types"};
 const english=runFailureTextV1(["run","a:b"],plan,"failed",undefined,"en",failure),german=runFailureTextV1(["run","a:b"],plan,"failed",undefined,"de",failure);
 expect(english).toContain("First failure (rustc) in semio-a: x.rs:1:2: error[E0308]: mismatched types");expect(english).not.toContain("output above");
 expect(german).toContain("Erster Fehler (rustc) in semio-a: x.rs:1:2: error[E0308]: mismatched types");expect(german).not.toContain("Ausgabe darüber");
});

test("a failed run without a recognised failure keeps the pointer to the output",()=>{
 expect(runFailureTextV1(["run","a:b"],plan,"failed",undefined,"en")).toContain("the cause is in the output above");
 expect(runFailureTextV1(["run","a:b"],plan,"failed",undefined,"de")).toContain("die Ursache steht in der Ausgabe darüber");
});

test("a planned child receives its own handoff without changing the enclosing environment",async()=>{
 const base={PATH:"/fixture",[PLAN_HANDOFF_V1]:"outer"},plan={handoff:{path:"/fixture/plan.json",hash:"a".repeat(64),size:42}};
 await withPlanHandoffV1(base,plan,async child=>{
  expect(JSON.parse(child[PLAN_HANDOFF_V1]!)).toEqual(plan.handoff);expect(base[PLAN_HANDOFF_V1]).toBe("outer");
  await expect(withPlanHandoffV1(child,{handoff:{path:"/fixture/nested.json",hash:"b".repeat(64),size:7}},async nested=>{expect(JSON.parse(nested[PLAN_HANDOFF_V1]!).size).toBe(7);throw Error("child failed");})).rejects.toThrow("child failed");
  expect(JSON.parse(child[PLAN_HANDOFF_V1]!).size).toBe(42);
 });
 expect(base[PLAN_HANDOFF_V1]).toBe("outer");
});

test("issued captured-command environment retains the verified handoff",async()=>{
 const routing=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),{implementationProcessEnvironmentV1}=await import("../../../📥️source/🔏️closure/🚪️command/🟦️.ts");
 const envelope=routing.createScriptProcessEnvelope({version:1,owner:"fixture:plan",maximumElapsedMilliseconds:600000},{fixture:"plan"},Date.now()),plan={handoff:{path:"/fixture/plan.json",hash:"c".repeat(64),size:11}};
 await routing.withScriptProcessEnvelope(envelope,async owner=>routing.withIssuedResourceControlV1(owner,"fixture:child",0,async control=>{
  const base=routing.scriptInvocationEnvironment(owner,{PATH:"/fixture"});
  await withPlanHandoffV1(base,plan,async scoped=>{
   const child=implementationProcessEnvironmentV1(["run","fixture:build"],routing.scriptResourceProcessEnvironmentV1(control,scoped),scoped);
   expect(JSON.parse(child[PLAN_HANDOFF_V1]!)).toEqual(plan.handoff);expect(base[PLAN_HANDOFF_V1]).toBeUndefined();
  });
 }));
});

test("the handed-off slice remains subject to byte and digest verification",async()=>{
 const {mkdtempSync,writeFileSync,rmSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path"),{createHash}=await import("node:crypto"),{readSliceV1}=await import("../../🛰️plan/🟦️.ts");
 const directory=mkdtempSync(join(tmpdir(),"plan-handoff-")),path=join(directory,"slice.json"),bytes=JSON.stringify({graph:{fixture:true}}),handoff={path,size:Buffer.byteLength(bytes),hash:createHash("sha256").update(bytes).digest("hex")};
 try{writeFileSync(path,bytes);await withPlanHandoffV1({}, {handoff},async environment=>{const parsed=JSON.parse(environment[PLAN_HANDOFF_V1]!);expect(readSliceV1(parsed)).toEqual({graph:{fixture:true}});writeFileSync(path,JSON.stringify({graph:{fixture:false}}));expect(()=>readSliceV1(parsed)).toThrow();});}
 finally{rmSync(directory,{recursive:true,force:true});}
});

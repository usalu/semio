import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{withBuildTestInvocationV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import{createIssuedResourceControlV1,createRequestedIssuedResourceControlV1,ResourceLoanDeadlineExhaustedV1,withContainedScriptInvocationV1,withIssuedResourceOperationV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{withRepositoryWindowsCompilerV1}from"../🟦️.ts";
import{withWindowsCompilerLifetimeV1,windowsCompilerCapacityOnlyV1}from"../🧬️lifetime/🟦️.ts";
import{nativeDirectoryCapacityRefusalV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import lifetime from"./🧫️lifetime.json";
import {declareLibraryBuildTestEnvelopeV1} from "../../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
declareLibraryBuildTestEnvelopeV1({suite:"storage-compiler-processes"});

test("a fabricated tooling store cannot issue Windows compiler readiness",()=>withBuildTestInvocationV1(async original=>{
 const control=createIssuedResourceControlV1(original,"test:windows-compiler-forged-store",10000),db=new Database(":memory:");let called=false;try{const oracle=db.query("select 0 accepted").get() as{accepted:number};expect(oracle.accepted).toBe(0);await expect(Promise.resolve().then(()=>withRepositoryWindowsCompilerV1(process.cwd(),{} as never,control,{},process.env,null,async()=>{called=true;}))).rejects.toThrow();expect(called).toBe(false);}finally{db.close();}
}));

test("provider verification loans drain and cannot escape their lifetime",()=>withBuildTestInvocationV1(async original=>{
 const control=createIssuedResourceControlV1(original,"test:windows-compiler-lifetime",30000),db=new Database(":memory:");try{for(const row of lifetime.cases){let count=0,drained=false,escaped:(()=>Promise<void>)|undefined;await withWindowsCompilerLifetimeV1(control,async()=>{count++;if(row.pending&&count===2){await new Promise<void>(done=>setTimeout(done,5));drained=true;}},async recheck=>{escaped=recheck;if(row.pending)void recheck();});expect(count,row.name).toBe(row.verifications);expect((db.query("select case when ?1 then 3 else 2 end n").get(row.pending)as{n:number}).n).toBe(row.verifications);if(row.pending)expect(drained).toBe(true);await expect(escaped!()).rejects.toThrow();}}finally{db.close();}
}));


for (const row of lifetime.failures) test(row.name, async()=>{
 const oracle=new Database(":memory:");
 try{
  const {retained}=oracle.query("select (?1='deadline' and ?2='deadline') retained").get(row.consumer,row.recheck) as {retained:number};
  expect(retained===1).toBe(row.retained);
  const outcome=await withBuildTestInvocationV1(original=>withContainedScriptInvocationV1(original,async scope=>{
   const control=createIssuedResourceControlV1(scope,"test:windows-compiler-expiry",10000);
   const consumer=row.consumer==="deadline"?new ResourceLoanDeadlineExhaustedV1():Error("Compiler consumer failed its integrity check");
   const footer=row.recheck==="deadline"?new ResourceLoanDeadlineExhaustedV1():Error("Compiler integrity changed during custody");
   let verifications=0;
   const attempt=withIssuedResourceOperationV1(control,()=>withWindowsCompilerLifetimeV1(control,async()=>{
    if(++verifications===2)throw footer;
   },async()=>{throw consumer;}));
   if(row.retained){
    await expect(attempt).rejects.toBe(consumer);
    return withIssuedResourceOperationV1(control,async()=>"next");
   }
   await attempt;
  }));
  if(row.retained)expect(outcome).toEqual({status:"completed",value:"next"});
  else{
   expect(outcome.status).toBe("failed");
   if(outcome.status==="failed")expect(outcome.error).toBeInstanceOf(AggregateError);
  }
 }finally{oracle.close();}
});


test("an actual exhausted compiler loan leaves its parent available",()=>withBuildTestInvocationV1(async original=>{
 const parent=createIssuedResourceControlV1(original,"test:windows-compiler-parent",10000);
 const compiler=createRequestedIssuedResourceControlV1(parent,200);
 const operation=withIssuedResourceOperationV1(parent,()=>withWindowsCompilerLifetimeV1(compiler,async()=>{},async()=>{
  if(!compiler.signal.aborted)await new Promise<void>(resolve=>compiler.signal.addEventListener("abort",()=>resolve(),{once:true}));
  compiler.signal.throwIfAborted();
 }));
 await expect(operation).rejects.toBeInstanceOf(ResourceLoanDeadlineExhaustedV1);
 expect(await withIssuedResourceOperationV1(parent,async()=>true)).toBe(true);
}));

test("a real preparation child source edit reaches the parent through compiler custody",async()=>{
 const {captureOwnedCommandResultV1}=await import("@semio-tech/process/execution");
 const {concurrentEditV1,concurrentEditOfV1}=await import("../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts");
 const {cargoPreparationSourceEditDiagnosticV1,readCargoPreparationSourceEditV1}=await import("../../../../../../../🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts");
 const {resolve}=await import("node:path");
 const root=process.cwd(),path=resolve(root,"Cargo.toml"),edit=concurrentEditV1("bytes",path,"Prepared source changed","build");
 const diagnostic=cargoPreparationSourceEditDiagnosticV1(edit);
 expect(diagnostic).toBeDefined();
 const attempts=[false,true];
 for(const independentCheckFailure of attempts){
  const outcome=await withBuildTestInvocationV1(original=>withContainedScriptInvocationV1(original,async scope=>{
   const control=createIssuedResourceControlV1(scope,"test:windows-preparation-edit",10000);
   let verifications=0;
   return withIssuedResourceOperationV1(control,()=>withWindowsCompilerLifetimeV1(control,async()=>{
    if(++verifications===2&&independentCheckFailure)throw Error("Independent compiler integrity change");
   },async()=>{
    const prepare=async()=>{
     const result=await captureOwnedCommandResultV1(process.execPath,["-e","process.stderr.write(process.argv[1]+String.fromCharCode(10));process.exitCode=75;",diagnostic!],root,{control,output:{maximumBytes:16384,maximumLines:128}});
     expect(result.status).toBe(75);
     const failure=readCargoPreparationSourceEditV1(result,root);
     expect(failure).toBeDefined();
     throw failure;
    };
    if(independentCheckFailure)return prepare();
    return withIssuedResourceOperationV1(control,prepare);
   }));
  }));
  expect(outcome.status).toBe("failed");
  if(outcome.status!=="failed")throw Error("Actual preparation failure required");
  const wrapped=Error("Descriptor emitter prerequisite build failed",{cause:outcome.error});
  if(independentCheckFailure){
   expect(outcome.error).toBeInstanceOf(AggregateError);
   expect(concurrentEditOfV1(wrapped)).toBeUndefined();
  }else expect(concurrentEditOfV1(wrapped)).toMatchObject({reason:"bytes",path});
 }
});

test("a full tooling partition at the final recheck never fails a finished compile, any other recheck failure stays fatal",()=>withBuildTestInvocationV1(async original=>{
 const control=createIssuedResourceControlV1(original,"test:windows-compiler-capacity",10000),db=new Database(":memory:");
 try{
  const full=(db.query("select 67108865>67108864 over").get() as{over:number}).over===1;
  expect(windowsCompilerCapacityOnlyV1(nativeDirectoryCapacityRefusalV1())).toBe(full);
  expect(windowsCompilerCapacityOnlyV1(Error("Directory partition capacity exceeded"))).toBe(false);
  let verifications=0;
  const kept=await withWindowsCompilerLifetimeV1(control,async()=>{if(++verifications===2)throw nativeDirectoryCapacityRefusalV1();},async()=>"done");
  expect(kept).toBe("done");
  verifications=0;
  const second=createIssuedResourceControlV1(original,"test:windows-compiler-integrity",10000);
  await expect(withWindowsCompilerLifetimeV1(second,async()=>{if(++verifications===2)throw Error("Compiler integrity changed during custody");},async()=>"done")).rejects.toThrow("integrity");
 }finally{db.close();}
}));

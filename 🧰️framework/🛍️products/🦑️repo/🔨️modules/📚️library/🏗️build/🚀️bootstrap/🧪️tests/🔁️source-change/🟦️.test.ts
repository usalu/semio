import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./retry.fixture.json" with {type:"json"};
import schema from "./retry.schema.json" with {type:"json"};
import {BuildBootstrapSourceChangedErrorV1,withBuildBootstrapSourceRetriesV1} from "../../🔁️source-change/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1,withIssuedResourceOperationV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

test("tracked bootstrap attempts retry only source changes after draining",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);const db=new Database(":memory:");
 try{for(const row of cases){
  const envelope=createScriptProcessEnvelope({version:1,owner:"bootstrap:retry-test",maximumElapsedMilliseconds:0},{},Date.now()),unexpected=Error("unexpected"),events:string[]=[];let attempts=0,result="completed";
  await withScriptProcessEnvelope(envelope,async invocation=>{
   const control=createIssuedResourceControlV1(invocation,"bootstrap:retry-test",0);
   try{const value=await withBuildBootstrapSourceRetriesV1(control,row.restarts,async child=>{
    const n=++attempts;events.push("start:"+n);
    const pending=withIssuedResourceOperationV1(child,async()=>{await new Promise(resolve=>setTimeout(resolve,2));events.push("drain:"+n);});
    void pending.catch(()=>{});
    await withIssuedResourceOperationV1(child,async()=>{if(n<=row.failures)throw row.kind==="source"?new BuildBootstrapSourceChangedErrorV1():unexpected;});
    await pending;return "ready";
   });expect(value).toBe("ready");}catch(error){result=error instanceof BuildBootstrapSourceChangedErrorV1?"source":error===unexpected?"unexpected":"other";}
   await withIssuedResourceOperationV1(control,async()=>events.push("open"));
  });
  const oracle=db.query("select case when ?1='unexpected' then 1 else min(?2+1,?3+1) end attempts, case when ?1='unexpected' then 'unexpected' when ?2>?3 then 'source' else 'completed' end result").get(row.kind,row.failures,row.restarts) as {attempts:number;result:string};
  expect({attempts,result}).toEqual(oracle);expect({attempts,result}).toEqual({attempts:row.attempts,result:row.result});expect(events).toEqual([...Array(attempts)].flatMap((_,i)=>["start:"+(i+1),"drain:"+(i+1)]).concat("open"));
 }}finally{db.close();}
});


test("the bootstrap exports the exact retry refusal and cancellation is never retried",async()=>{
 const owner=await import("../../🟦️.ts");expect(owner.BuildBootstrapSourceChangedErrorV1).toBe(BuildBootstrapSourceChangedErrorV1);expect(typeof owner.ensureBuildEnvironmentV1).toBe("function");
 const controller=new AbortController(),failure=Error("cancelled"),envelope=createScriptProcessEnvelope({version:1,owner:"bootstrap:cancel-test",maximumElapsedMilliseconds:0},{},Date.now());let attempts=0;
 await expect(withScriptProcessEnvelope(envelope,async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"bootstrap:cancel-test",0,controller.signal);
  await withBuildBootstrapSourceRetriesV1(control,3,async child=>{attempts++;controller.abort(failure);await withIssuedResourceOperationV1(child,async()=>{});});
 })).rejects.toBe(failure);expect(attempts).toBe(1);
});


test("the live bootstrap routes each attempt and installer through the contained control",async()=>{
 const ts=(await import("typescript")).default,fs=await import("node:fs"),file=ts.createSourceFile("bootstrap.ts",fs.readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),functions=new Map(file.statements.filter(ts.isFunctionDeclaration).filter(node=>node.name).map(node=>[node.name!.text,node.getText(file)]));
 expect(functions.get("ensureBuildEnvironmentV1")).toContain("SourceOwnerBootstrapProtocol.const.sourceChangeRestarts");expect(functions.get("ensureBuildEnvironmentV1")).toContain("control=>ensureBuildEnvironmentAttemptV1(requested,invocation,control,install,publish,requestedScope)");expect(functions.get("ensureBuildEnvironmentAttemptV1")).toContain("await install(root,invocation,phaseControl,recheck)");
});

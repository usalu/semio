import{test,expect}from"bun:test";
import{declareBuildTestEnvelopeV1}from"../../../../../🧪️testing/📥️invocation/🟦️.ts";
import{mkdtempSync,readFileSync}from"node:fs";
import{join}from"node:path";
import{withCompilerCapacityConsumptionV1}from"../../../../../🏗️build/🎟️capacity/🪆️scope/🤲️consumption/🟦️.ts";
import{withCompilerWorkspaceSharedWriteV1}from"../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts";
import{withRetainedComponentWriterV1}from"../../../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🪢️writer-retry/🟦️.ts";
import{artifacts,stubCargo,stubWorkspace,runStub}from"../🎭️stub/🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};
declareBuildTestEnvelopeV1({owner:"test:component-admission-retry",maximumElapsedMilliseconds:180000,capabilities:{artifacts:true}});
test("component driver resets an admission-only attempt in the same writer lane",async()=>{
 const root=mkdtempSync(join(artifacts,"ar-")),cargo=stubCargo(root),pass=stubWorkspace(root,"app",["retry-a"],"prototype"),writers:string[]=[],attempts:number[]=[];
 const outcome=await runStub(root,{version:1,passes:[pass]},cargo,{verifyStageWriters:true,workspaceBytes:32*1024**2,capacityFactory:(held,control)=>compile=>withRetainedComponentWriterV1({signal:control.signal,check:()=>control.signal.throwIfAborted(),wait:async()=>{},report:()=>{},withWriter:body=>withCompilerWorkspaceSharedWriteV1(held.storage,artifacts,control,writer=>{writers.push(held.storage.backing.root);return body(writer);}),attempt:writer=>{attempts.push(attempts.length+1);return withCompilerCapacityConsumptionV1({request:{kind:"exact",parallelism:1},directory:artifacts,control:writer,environment:process.env},(facts,cpu)=>compile(facts,cpu,undefined,writer));}})},"admission-once");
 const calls=readFileSync(cargo.calls,"utf8").trim().split("\n").map(line=>JSON.parse(line)).filter(row=>row.pid);
 expect(calls).toHaveLength(fixture.expectedAttempts);expect(attempts).toEqual([1,2]);expect(writers).toHaveLength(1);expect(outcome.staged).toEqual(fixture.components);
},180000);

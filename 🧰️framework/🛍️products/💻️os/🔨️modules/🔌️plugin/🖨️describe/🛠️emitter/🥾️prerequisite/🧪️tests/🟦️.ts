import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import ts from "typescript";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import authored from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🔣️policy.json";
import {checkHoldAndWaitV1,checkLeaseOrderV1,classifyLeaseResourceV1,leaseOrderPolicyV1,readLeaseOrderPolicyV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🟦️.ts";
import {staleDescriptorEmitterInputsV1} from "../../🌡️freshness/🟦️.ts";
import {concurrentEditOfV1,concurrentEditV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {retainFreshDescriptorEmitterWithV1,descriptorEmitterPrerequisiteResourceV1,ensureFreshDescriptorEmitterWithV1,type DescriptorEmitterPrerequisitePortsV1,type DescriptorEmitterStateV1} from "../🟦️.ts";

import pinCases from "./🔣️pin-cases.json" with {type:"json"};
import validationCases from "./🔣️validation-cases.json" with {type:"json"};

const ABC="ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

/** 🧪️ A scripted emitter whose state each inspection pops, counting publications and recording the order of events. */
function scripted(states:readonly DescriptorEmitterStateV1[],publish:()=>Promise<void>=async()=>{},build:()=>Promise<void>=async()=>{}){
 const events:string[]=[],queue=[...states];
 const ports:DescriptorEmitterPrerequisitePortsV1={
  inspect:async()=>{events.push("inspect");return queue.length>1?queue.shift()!:queue[0]!;},
  publish:async publishing=>{events.push("build");await build();await publishing(async()=>{events.push("publish");await publish();});},
  serialize:async body=>{events.push("lock");try{return await body();}finally{events.push("unlock");}},
  report:line=>{events.push("report:"+line.split(";")[0]!);},
 };
 return {ports,events};
}

test("a fresh emitter is left alone without taking the publication lock",async()=>{
 const {ports,events}=scripted([{kind:"fresh"}]);
 expect(await ensureFreshDescriptorEmitterWithV1(ports)).toBe("fresh");
 expect(events).toEqual(["inspect"]);
});

test.each([
 [{kind:"stale",changed:2,first:"src/a.rs"} as const,/Descriptor emitter is stale \(2 changed source file\(s\), first: src\/a\.rs\).*Deskriptor-Emitter ist veraltet \(2 geänderte/su],
 [{kind:"missing"} as const,/not published.*nicht veröffentlicht/su],
 [{kind:"unreadable",reason:"bad receipt"} as const,/unusable \(bad receipt\).*unbrauchbar \(bad receipt\)/su],
])("a %o emitter is republished under the lock, after inspection released its reader",async(state,message)=>{
 const lines:string[]=[],{ports,events}=scripted([state]);
 expect(await ensureFreshDescriptorEmitterWithV1({...ports,report:line=>lines.push(line)})).toBe("built");
 expect(events).toEqual(["inspect","build","lock","inspect","publish","unlock"]);
 expect(lines.join("\n")).toMatch(message);
});

test("a concurrent caller that finds the emitter republished while it waited builds nothing",async()=>{
 const {ports,events}=scripted([{kind:"stale",changed:1,first:"x"},{kind:"fresh"}]);
 expect(await ensureFreshDescriptorEmitterWithV1(ports)).toBe("fresh");
 expect(events).toEqual(["inspect","report:Descriptor emitter is stale (1 changed source file(s), first: x)","build","lock","inspect","unlock"]);
});

test("several concurrent builds republish exactly once through one serializing lock",async()=>{
 let published=false,publications=0,chain=Promise.resolve();
 const make=():DescriptorEmitterPrerequisitePortsV1=>({
  inspect:async()=>published?{kind:"fresh"}:{kind:"stale",changed:1,first:"x"},
  publish:async publishing=>{await new Promise(done=>setTimeout(done,10));await publishing(async()=>{publications++;await new Promise(done=>setTimeout(done,20));published=true;});},
  serialize:body=>{const run=chain.then(body);chain=run.then(()=>undefined,()=>undefined);return run;},
  report:()=>{},
 });
 const outcomes=await Promise.all([1,2,3,4].map(()=>ensureFreshDescriptorEmitterWithV1(make())));
 expect(publications).toBe(1);
 expect(outcomes.filter(outcome=>outcome==="built")).toHaveLength(1);
});

test("a failed rebuild is a clear bilingual error naming the build target, keeping its cause",async()=>{
 const cause=new Error("linker exploded"),{ports}=scripted([{kind:"missing"}],async()=>{throw cause;});
 const error=await ensureFreshDescriptorEmitterWithV1(ports).then(()=>undefined,failure=>failure as Error);
 expect(error?.message).toMatch(/Descriptor emitter prerequisite build failed: linker exploded\. Run "repo run @semio-tech\/os-plugin-describe-rs:build".*Voraussetzungs-Build des Deskriptor-Emitters ist fehlgeschlagen: linker exploded\./su);
 expect(error?.cause).toBe(cause);
});

test("cancellation during the rebuild propagates unwrapped",async()=>{
 const controller=new AbortController(),{ports}=scripted([{kind:"missing"}],async()=>{controller.abort(new Error("cancelled by dev"));throw new Error("child killed");});
 await expect(ensureFreshDescriptorEmitterWithV1({...ports,signal:controller.signal})).rejects.toThrow("cancelled by dev");
});

test("the publication lock is a tools singleton ranked before the store and artifact custody it then takes",()=>{
 const policy=leaseOrderPolicyV1({}),rank=(resource:string)=>classifyLeaseResourceV1(policy,resource).rank;
 const resource=descriptorEmitterPrerequisiteResourceV1({mode:"prototype",platform:"darwin"});
 expect(resource).toBe("tools:descriptor-emitter:prototype:darwin");
 expect(rank(resource)).toBe(2);
 expect(rank(resource)).toBeLessThan(rank("artifact:descriptor-emitter"));
 expect(rank(resource)).toBeLessThan(rank("repo:compiler-writer:x"));
 expect(descriptorEmitterPrerequisiteResourceV1({mode:"release",platform:"linux"})).not.toBe(resource);
});

test("independent oracle: the stale decision flips exactly when a hashed source changes",async()=>{
 const root=mkdtempSync(join(tmpdir(),"emitter-prereq-")),db=new Database(":memory:");
 try{
  const file=join(root,"a.rs"),receipt=JSON.stringify({strings:[file],inputs:[[0,"file",ABC]]});
  writeFileSync(file,"abc");
  expect(createHash("sha256").update("abc").digest("hex")).toBe(ABC);
  const decide=async()=>{const {stale}=await staleDescriptorEmitterInputsV1(receipt,root);return stale.length?{kind:"stale",changed:stale.length,first:stale[0]!}:{kind:"fresh"};};
  const {ports,events}=scripted([await decide()]);
  expect(await ensureFreshDescriptorEmitterWithV1(ports)).toBe("fresh");
  writeFileSync(file,"abd");
  const verdict=db.query("select case when ?1=?2 then 'fresh' else 'stale' end as kind").get(ABC,createHash("sha256").update("abd").digest("hex")) as {kind:string};
  expect(verdict.kind).toBe("stale");
  const second=scripted([await decide()]);
  expect(await ensureFreshDescriptorEmitterWithV1(second.ports)).toBe("built");
  expect(events).toEqual(["inspect"]);
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("the registry fetch runs before the tool singleton is taken, never under it",async()=>{
 const {ports,events}=scripted([{kind:"missing"}],async()=>{},async()=>{events.push("registry-fetch");});
 await ensureFreshDescriptorEmitterWithV1(ports);
 expect(events.indexOf("registry-fetch")).toBeGreaterThan(-1);
 expect(events.indexOf("registry-fetch")).toBeLessThan(events.indexOf("lock"));
 expect(events.indexOf("unlock")).toBe(events.length-1);
});

test("the enforced policy refuses exactly the order the build no longer produces: a tool singleton held while the registry fetch lease is awaited",()=>{
 const live=readLeaseOrderPolicyV1(authored),directory="/w/.cache/b/l/m/data",singleton=descriptorEmitterPrerequisiteResourceV1({mode:"prototype",platform:"linux"}),fetch="cargo:registry-fetch:/w/.cache/b/r/m/cargo/home:-";
 const held=(resource:string)=>[{directory,resource,mode:"exclusive" as const,atMs:1,task:1}],request=(resource:string)=>({directory,resource,mode:"exclusive" as const,nonblocking:false});
 expect(classifyLeaseResourceV1(live,singleton).id).toBe("tool-singleton");
 expect(classifyLeaseResourceV1(live,fetch).id).toBe("registry-fetch");
 expect(checkLeaseOrderV1(live,held(fetch),request(singleton))?.kind).toBe("out-of-order");
 expect(checkHoldAndWaitV1(live,held(singleton),request(fetch),176000)?.kind).toBe("hold-and-wait");
 expect(checkHoldAndWaitV1(live,[],request(fetch),176000)).toBeUndefined();
});

test("a failed prerequisite build names every child of an aggregate failure and its cause chain",async()=>{
 const {descriptorEmitterBuildFailureV1}=await import("../🟦️.ts");
 const root=new Error("EBUSY: resource busy",{cause:new Error("handle held by scanner")});
 const failure=descriptorEmitterBuildFailureV1(new AggregateError([root,new Error("integrity digest moved")],"headline"));
 expect(failure.message).toContain("headline");
 expect(failure.message).toContain("[1] EBUSY: resource busy <- handle held by scanner");
 expect(failure.message).toContain("[2] integrity digest moved");
 expect(failure.message).toMatch(/Run "repo run .*Deskriptor-Emitters ist fehlgeschlagen/su);
});

test("the Windows compiler lifetime names aggregate children with their cause chains",async()=>{
 const {describeAggregateChildrenV1}=await import("../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🛠️native-compiler/🪟️windows/🧬️lifetime/🟦️.ts");
 const text=describeAggregateChildrenV1([new Error("consumer broke",{cause:new Error("EBUSY")}),"integrity moved"]);
 expect(text).toBe("[1] consumer broke <- EBUSY; [2] integrity moved");
});

test("source-checked emitter handoff never substitutes a replacement",async()=>{
 const db=new Database(":memory:");try{for(const row of pinCases){let ordinary=row.candidate,held=false;const pinned=new Map<string,string>(),events:string[]=[];
  const work=retainFreshDescriptorEmitterWithV1({ensure:async()=>{events.push("ensure");},select:async()=>{held=true;events.push("read");try{return ordinary;}finally{held=false;ordinary=row.replacement;}},retain:async selected=>{expect(held).toBe(false);events.push("retain");if(ordinary!==selected)throw Error("publication changed");pinned.set(selected,ordinary);}});
  const result=await work.then(value=>({value}),()=>({value:undefined})),oracle=db.query("select ? = ? as accepted").get(row.candidate,row.replacement) as {accepted:number};expect(result.value!==undefined,row.id).toBe(Boolean(oracle.accepted));expect(Boolean(oracle.accepted)).toBe(row.accepted);if(row.accepted)expect(pinned.get(result.value!)).toBe(row.candidate);expect(held).toBe(false);expect(events).toEqual(["ensure","read","retain"]);
 }}finally{db.close();}
});

test("prototype handoff validates the actual selected source and retains its exact identity",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("emitter.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="ensureFreshPinnedDescriptorEmitterV1");expect(node).toBeDefined();const code=ts.transpileModule(node!.getText(tree).replace("export function","function"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of validationCases){let held=false,retained=false,ordinary="a";const invocation={},control={signal:new AbortController().signal},tool={sha256:"a",observation:"receipt",control,compilation:{observationSha256:"r",files:new Map(row.index?[["index.json",{sha256:"i"}]]:[])}};
  const bindings={console,process,join,concurrentEditV1,sameCallerCheckoutV1:(_original:unknown,workspace:string)=>workspace==="/workspace",requireIssuedResourceControlInvocationV1:()=>{},readNativeCallerAuthorityV1:()=>({repositoryRoot:"/workspace",original:{buildMode:"prototype"}}),retainFreshDescriptorEmitterWithV1,ensureFreshDescriptorEmitterV1:async()=>{},withDescriptorEmitterV1:async(_w:unknown,_i:unknown,_c:unknown,body:Function)=>{held=true;try{return await body({});}finally{held=false;if(row.replace)ordinary="b";}},inspectDescriptorEmitterWorkspaceV1:async()=>({kind:row.foreign?"foreign":"local"}),withDescriptorEmitterTaskV1:async(_e:unknown,_i:unknown,body:Function)=>body(tool),staleDescriptorEmitterInputsV1:async(_o:unknown,sourceRoot:string)=>{expect(sourceRoot).toBe("/selected");return {stale:row.sourceFresh?[]:["changed"]};},staleDescriptorEmitterCargoInputsV1:async(_r:unknown,sourceRoot:string)=>{expect(sourceRoot).toBe("/selected");return {stale:row.cargoFresh?[]:["Cargo.lock"]};},decodeCargoProvenanceV1:()=>({}),readDescriptorEmitterPinV1:(pin:unknown)=>pin,ensurePinnedDescriptorEmitterV1:async(_w:unknown,_i:unknown,_c:unknown,pin:{binarySha256:string})=>{expect(held).toBe(false);if(pin.binarySha256!==ordinary)throw Error("publication changed");retained=true;}};
  const run=new Function(...Object.keys(bindings),code+";return ensureFreshPinnedDescriptorEmitterV1;")(...Object.values(bindings)),outcome=await run("/workspace",invocation,control,()=>{},"/selected").then(()=>({accepted:true,edit:undefined}),(error:unknown)=>({accepted:false,edit:concurrentEditOfV1(error)})),result=outcome.accepted,oracle=db.query("select ? and ? and not ? and ? and not ? as accepted").get(Number(row.sourceFresh),Number(row.cargoFresh),Number(row.foreign),Number(row.index),Number(row.replace)) as {accepted:number};expect(result,row.id).toBe(Boolean(oracle.accepted));expect(result).toBe(row.accepted);expect(retained).toBe(result);expect(held).toBe(false);expect(outcome.edit?.reason,row.id).toBe(row.editPath?"input":undefined);expect(outcome.edit?.path,row.id).toBe(row.editPath?join("/selected",row.editPath):undefined);
 }}finally{db.close();}
});

test("completion evidence follows the settled operation and omits failed attempts",async()=>{
 const {reportDescriptorEmitterAttemptV1}=await import("../🟦️.ts"), rows:string[]=[], order:string[]=[];
 const run=(result:"built"|"fresh",fail=false)=>reportDescriptorEmitterAttemptV1({attempt:"attempt-1",mode:"prototype",platform:"win32"},line=>{rows.push(line);order.push(JSON.parse(line).stage);},async()=>{order.push("publisher");await Promise.resolve();order.push("settled");if(fail)throw Error("recheck failed");return result;});
 expect(await run("built")).toBe("built");
 expect(order).toEqual(["started","publisher","settled","complete"]);
 expect(JSON.parse(rows[1]!)).toEqual({version:1,kind:"descriptor-emitter-prerequisite",attempt:"attempt-1",mode:"prototype",platform:"win32",stage:"complete",result:"built"});
 rows.length=0;order.length=0;expect(await run("fresh")).toBe("fresh");expect(JSON.parse(rows[1]!).result).toBe("fresh");
 rows.length=0;await expect(run("built",true)).rejects.toThrow("recheck failed");expect(rows.map(line=>JSON.parse(line).stage)).toEqual(["started"]);
});

test("language-neutral completion cases agree with an independent SQL oracle",async()=>{
 const {reportDescriptorEmitterAttemptV1}=await import("../🟦️.ts"),cases=await Bun.file(new URL("./🔣️completion-cases.json",import.meta.url)).json(),db=new Database(":memory:");
 try{for(const row of cases){
  const events:string[]=[],states=row.states.map((kind:string)=>({kind} as DescriptorEmitterStateV1)),{ports}=scripted(states);
  const result=await reportDescriptorEmitterAttemptV1({attempt:row.id,mode:"prototype",platform:"win32"},line=>events.push(line),async()=>{
   const value=await ensureFreshDescriptorEmitterWithV1(ports);
   if(row.failure)throw Error("final recheck");
   return value;
  }).catch(()=>null);
  const oracle=db.query("select case when ? then null when ? = 'fresh' or ? = 'fresh' then 'fresh' else 'built' end as result").get(Number(row.failure),row.states[0],row.states[1]??"") as {result:string|null};
  expect(result,row.id).toBe(oracle.result);expect(result,row.id).toBe(row.result);
  const decoded=events.map(line=>JSON.parse(line));
  expect(decoded.map(value=>value.stage),row.id).toEqual(result?["started","complete"]:["started"]);
  if(result)expect(decoded[1].result,row.id).toBe(result);
 }}finally{db.close();}
});

test("the managed entry point holds no cache custody of its own and reports after the publisher settles",async()=>{
 const {reportDescriptorEmitterAttemptV1}=await import("../🟦️.ts"),source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("emitter.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="ensureFreshDescriptorEmitterV1")!,code=ts.transpileModule(node.getText(tree).replace("export function","function"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,events:string[]=[];
 const bindings={console,process,randomUUID:()=>"issued-attempt",requireIssuedResourceControlInvocationV1:()=>{},readNativeCallerAuthorityV1:()=>({original:{buildMode:"prototype"}}),sameCallerCheckoutV1:()=>true,readDescriptorEmitterIntentV1:()=>({mode:"prototype",platform:"win32"}),descriptorEmitterRequestV1:()=>({}),repositoryCachePartitionRootDataV1:()=>"",reportDescriptorEmitterAttemptV1,machinePathV1:()=>"",requestedCompilerAdmissionControlV1:()=>({}),ensureFreshDescriptorEmitterWithV1:async()=>{events.push("publisher-settled");return "built";}};
 const run=new Function(...Object.keys(bindings),code+";return ensureFreshDescriptorEmitterV1;")(...Object.values(bindings));
 expect(await run("workspace",{}, {},(line:string)=>events.push(JSON.parse(line).stage))).toBe("built");
 expect(events).toEqual(["started","publisher-settled","complete"]);
});

test("the prerequisite is ensured without any storage image mapping held, so the rank-2 tool singleton never waits under rank 7",()=>{
 const live=readLeaseOrderPolicyV1(authored),directory="/w/.cache/b/l/m/data",singleton=descriptorEmitterPrerequisiteResourceV1({mode:"prototype",platform:"darwin"}),mapping="native-storage-mapping:9f12";
 const held=[{directory,resource:mapping,mode:"shared" as const,atMs:1,task:1}],request={directory,resource:singleton,mode:"exclusive" as const,nonblocking:false};
 expect(classifyLeaseResourceV1(live,mapping).id).toBe("image-mapping");
 expect(classifyLeaseResourceV1(live,mapping).rank).toBe(7);
 expect(classifyLeaseResourceV1(live,singleton).rank).toBe(2);
 expect(checkLeaseOrderV1(live,held,request)?.kind).toBe("out-of-order");
 expect(checkLeaseOrderV1(live,[],request)).toBeUndefined();
 const emitter=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("emitter.ts",emitter,ts.ScriptTarget.Latest,true);
 const body=(name:string)=>tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text===name)!.getText(tree);
 expect(body("ensureFreshDescriptorEmitterV1")).not.toContain("withRepositoryCacheStoreV1");
 expect(body("ensureFreshDescriptorEmitterV1")).not.toContain("withRepositoryCompilerStoreV1");
 const driver=readFileSync(new URL("../../../../🏗️build/🧩️driver-stages/🟦️.ts",import.meta.url),"utf8"),run=driver.split("async function runRepositoryComponentDriverV1")[1]!;
 expect(run.indexOf("ensureFreshDescriptorEmitterV1(")).toBeGreaterThan(0);
 expect(run.indexOf("ensureFreshDescriptorEmitterV1(")).toBeLessThan(run.indexOf('withRepositoryCacheStoreV1(repoRoot,"dependencies"'));
});

import contention from "./🧫️fixtures/🥊️contention/🔣️.json" with {type:"json"};
import contentionSchema from "./🧫️fixtures/🥊️contention/🧬️schema/🔣️.json" with {type:"json"};
test("a busy emitter releases the recipe before waiting and rechecks the publication",async()=>{for(const row of contention){let recipe=false,busy=true,fresh=false,builds=0,waits=0;const result=await ensureFreshDescriptorEmitterWithV1({inspect:async()=>fresh?{kind:"fresh"}:{kind:"missing"},report:()=>{},publish:async publish=>{recipe=true;builds++;try{await publish(async()=>{fresh=true;});}finally{recipe=false;}},trySerialize:async body=>{if(busy)return false;await body();return true;},serialize:async body=>{expect(recipe,row.id).toBe(false);waits++;busy=false;if(row.peerPublishes)fresh=true;return body();}});expect(waits,row.id).toBe(1);expect(builds,row.id).toBe(row.builds);expect(result,row.id).toBe(row.result);}});

test("contention fixtures agree with an independent SQL state oracle",()=>{expect(new Ajv({strict:true}).validate(contentionSchema,contention)).toBe(true);const db=new Database(":memory:");try{for(const row of contention){const oracle=db.query("select case when ?1 then 1 else 2 end builds, case when ?1 then 'fresh' else 'built' end result").get(Number(row.peerPublishes));expect({builds:row.builds,result:row.result}).toEqual(oracle);}}finally{db.close();}});

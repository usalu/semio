import ts from"typescript";
import fixtureSchema from"./🧬️schema/🔣️.json";
import{physicalSourceOriginV1}from"../../../../../../../../../🏗️build/📥️inputs/🔏️revision/🟨️.mjs";
import{Database}from"bun:sqlite";
import{descriptorDriftV1}from"../../../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧷️descriptor/🟦️.ts";
import{readFileSync}from"node:fs";
import{join}from"node:path";
import{test,expect}from"bun:test";
import Ajv from"ajv";
import{ClosureRetirementWindowExpiredV1,IncompleteClosureRefusalV1,closureCaptureWithinBudgetV1,closureRetirementWindowDueV1}from"../../🟦️.ts";
import storage from"../../../../../../../../../🏗️build/📥️inputs/💾️storage/🧬️schema/🔣️.json"with{type:"json"};
import headroomSchema from"../../../🧬️schema/🔣️.json"with{type:"json"};
import protocol from"../../🧬️schema/🔣️.json"with{type:"json"};
import cases from"./🧫️cases.json"with{type:"json"};
import{loadProductFunctionsV1}from"@semio-tech/process/testing/extracted-function";
import{validateJsonSchemaSubset}from"@semio-tech/schema-validator-ts";
import{closureReadStartupWitnessV1,closureReadInputFramesV1,closureReadReplyCreditV1,closureReadDeferredV1,closureReadCohortAdmitsV1}from"../../📡️session/🟨️.mjs";
import inputSchema from"../../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/📥️capture/📥️input/🧬️schema/🔣️json/🟦️.ts";
import{runtimeCommandNameV1}from"../../../../../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import {refuseCachingV1} from "../../../../../../../../📖️texts/🟦️.ts";
Object.assign(globalThis,{refuseCachingV1});

const policy=storage.definitions.OptionalQuota.definitions.DefaultPolicy.const,sources=new URL("../../🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as ImportMeta&{semioPhysicalSourceURL?:string}).semioPhysicalSourceURL));

test("the retirement window is a required, finite policy key and the corpus uses the declared value",()=>{
 expect(policy.retirementWindowMilliseconds).toBe(cases.windowMilliseconds);
 const validate=new Ajv({strict:false}).compile(storage.definitions.OptionalQuota.definitions.OptionalQuotaPolicy);
 expect(validate(policy)).toBe(true);
 const{retirementWindowMilliseconds:_,...without}=policy;
 expect(validate(without)).toBe(false);
 expect(validate({...policy,retirementWindowMilliseconds:0})).toBe(false);
 expect(validate({...policy,retirementWindowMilliseconds:60001})).toBe(false);
 expect(validate({...policy,retirementWindowMilliseconds:1.5})).toBe(false);
},60000);

test("the window is due after at least one step once the declared time elapsed, equal to an independent SQLite computation",()=>{
 const database=new Database(":memory:");
 try{
  for(const row of cases.window){
   const actual=closureRetirementWindowDueV1(row.startedMs,row.nowMs,row.iterations,cases.windowMilliseconds),oracle=database.query("SELECT (?1>0 AND ?2-?3>=?4) AS due").get(row.iterations,row.nowMs,row.startedMs,cases.windowMilliseconds)as{due:number};
   expect(actual,row.id).toBe(row.due);expect(Boolean(oracle.due),row.id).toBe(row.due);
  }
 }finally{database.close();}
},60000);

test("an expired capture stops before mutation and returns a partial result",async()=>{
 const tree=ts.createSourceFile("closures.ts",readFileSync(sources,"utf8"),ts.ScriptTarget.Latest,true),take=(name:string)=>{const node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text===name);if(!node)throw Error(name);return node.getText(tree);},Expired=class extends Error{},image={},control={},custody={kind:"kernel-ex",control},proof={live:true,image,custody,control,captureDeadline:0,operations:0,work:{operations:0}},clock={now:()=>cases.windowMilliseconds},db=new Database(":memory:");let changed=0,now=0;
 const check=Function("requireNativePlatformImageWriterV1","checkResourceLeaseControl","performance","ClosureRetirementWindowExpiredV1","P",ts.transpileModule(take("check"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return check")(()=>{},()=>{},clock,Expired,protocol.definitions.Protocol.const);
 const run=Function("requireNativePlatformImageWriterV1","schema","validateJsonSchemaSubset","protectedGroupsV1","Date","performance","optionalPolicy","checkResourceLeaseControl","closureRetirementWindowDueV1","captureClosureProof","IncompleteClosureRefusalV1","ClosureRetirementWindowExpiredV1","annotateRetirementFailureV1",ts.transpileModule(take("retireOptionalGroupsHeadroomV1"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return retireOptionalGroupsHeadroomV1")(()=>{},protocol,()=>[],new WeakMap(),{now:()=>now},{now:()=>now},storage.definitions.OptionalQuota,()=>{},closureRetirementWindowDueV1,async(_image:unknown,_custody:unknown,deadline:number)=>{proof.captureDeadline=deadline;now=deadline;check(proof);changed++;},IncompleteClosureRefusalV1,Expired,(error:unknown)=>error);
 try{const result=await run(image,custody,{minimumAvailableBytes:1}),oracle=db.query("select ?1>=?2 expired").get(now,proof.captureDeadline)as{expired:number};expect(Boolean(oracle.expired)).toBe(true);expect(result).toEqual({retiredBytes:0,retiredFiles:0,partial:true});expect(changed).toBe(0);expect(proof.operations).toBe(0);}finally{db.close();}
},60000);

test("zero-progress expiry refreshes the floor and never loops",async()=>{
 const source=readFileSync(new URL("../../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("headroom.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="recoverBuildGraphImageHeadroomHeldV1");if(!node)throw Error("Actual headroom owner required");
 const db=new Database(":memory:");try{for(const spaceAfter of[0,10]){let space=0,calls=0;const image={root:"image",recheck:async()=>{}},control={publish:async()=>{},yieldContinuation:async()=>{}},ports={requireNativePlatformImageWriterV1:()=>{},readBuildGraphHeadroomRequestV1:(value:unknown)=>value,checkResourceLeaseControl:()=>{},available:async()=>space,retireBuildGraphClosureHeadroomV1:async()=>({retiredBytes:0,retiredFiles:0}),validateJsonSchemaSubset:()=>[],schema:headroomSchema,protocol:headroomSchema.definitions.Protocol.const,inventoryV1:()=>[],selectedPublicationScopeV1:()=>undefined,retireOrphanSelectedAdmissionsV1:async()=>({bytes:0,files:0}),leaf:()=>{throw Object.assign(Error("missing"),{code:"ENOENT"});},join,Buffer},run=Function(...Object.keys(ports),ts.transpileModule(node.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return recoverBuildGraphImageHeadroomHeldV1")(...Object.values(ports));let outcome="ok",message="";try{await run(image,{kind:"kernel-ex",control},{minimumAvailableBytes:10},async()=>{calls++;space=spaceAfter;return{retiredBytes:0,retiredFiles:0,partial:true};});}catch(error){outcome="refused";message=String((error as Error).message);}const expected=db.query("select case when ?1>=10 then 'ok' else 'refused' end outcome").get(spaceAfter)as{outcome:string};expect(outcome).toBe(expected.outcome);if(outcome==="refused")expect(message).toStartWith("Authenticated graph cache cannot fund required physical headroom:");expect(calls).toBe(1);}}finally{db.close();}
},60000);

test("every capture is charged against the proof cap on its own, where the old cumulative budget would fail a long retirement",()=>{
 const database=new Database(":memory:"),cap=cases.budget.maximumProofBytes;
 expect(protocol.definitions.Protocol.const.maximumProofBytes).toBe(cap);
 try{
  for(const row of cases.budget.captures){
   const perCapture=!closureCaptureWithinBudgetV1(row.bytes,cap),cumulative=row.bytes.reduce((sum,value)=>sum+value,0)>cap||row.bytes.some(value=>value<0);
   database.exec("DROP TABLE IF EXISTS capture;CREATE TABLE capture(bytes INTEGER)");
   for(const bytes of row.bytes)database.query("INSERT INTO capture VALUES(?)").run(bytes);
   const oracle=database.query("SELECT COUNT(*) FILTER(WHERE bytes>?1 OR bytes<0)>0 AS each,COALESCE(SUM(bytes),0)>?1 OR COUNT(*) FILTER(WHERE bytes<0)>0 AS total FROM capture").get(cap)as{each:number;total:number};
   expect(perCapture,row.id).toBe(row.perCaptureFails);expect(Boolean(oracle.each),row.id).toBe(row.perCaptureFails);
   expect(cumulative,row.id).toBe(row.cumulativeFails);expect(Boolean(oracle.total),row.id).toBe(row.cumulativeFails);
  }
 }finally{database.close();}
 expect(closureCaptureWithinBudgetV1([1.5])).toBe(false);
 expect(closureCaptureWithinBudgetV1([])).toBe(true);
},60000);

test("retirement windows preserve current control and exact primary failures",async()=>{
 expect(new Ajv({strict:true}).validate(fixtureSchema,cases)).toBe(true);
 const tree=ts.createSourceFile("closures.ts",readFileSync(sources,"utf8"),ts.ScriptTarget.Latest,true),take=(name:string)=>{const row=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text===name);if(!row)throw Error("Actual retirement owner required: "+name);return row.getText(tree).replace(/^export /u,"");},compile=(code:string,ports:Record<string,unknown>,answer:string)=>Function(...Object.keys(ports),ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText+";return "+answer)(...Object.values(ports)),annotate=compile(take("annotateRetirementFailureV1"),{},"annotateRetirementFailureV1"),make=(kind:string):unknown=>{const error=Error("primary");if(kind==="frozen")return Object.freeze(error);if(kind==="sealed")return Object.seal(error);if(kind==="getter"){Object.defineProperty(error,"cause",{get(){throw Error("secondary");}});return error;}if(kind==="proxy")return new Proxy(error,{getOwnPropertyDescriptor(){throw Error("secondary");},defineProperty(){throw Error("secondary");}});if(kind==="existing"){Object.defineProperty(error,"cause",{value:Object.freeze({existing:true})});return error;}return kind==="undefined"?undefined:kind==="false"?false:kind==="null"?null:kind==="zero"?0:kind==="empty"?"":error;},db=new Database(":memory:");
 try{
  for(const row of cases.primary){const primary=make(row.kind),actual=annotate(primary,"graph-group-retirement-failed",7,2),oracle=db.query("select ?1='error' attached").get(row.kind)as{attached:number};expect(Object.is(actual,primary),row.id).toBe(true);expect(Boolean(oracle.attached)).toBe(row.attached);if(row.attached){const cause=Object.getOwnPropertyDescriptor(actual as object,"cause")?.value;expect(cause).toEqual({version:1,kind:"graph-group-retirement-failed",retiredBytes:7,retiredFiles:2});expect(Object.isFrozen(cause)).toBe(true);}if(row.kind==="existing")expect(Object.getOwnPropertyDescriptor(primary as object,"cause")?.value).toEqual({existing:true});}
  for(const row of cases.boundary){const primary=make(row.kind),image=Object.freeze({root:"controlled"}),custody=Object.freeze({kind:"kernel-ex",control:{}}),token={},proof={intents:new Map(),live:true};let now=0,stopped=false,captures=0,invalidations=0;
   const run=compile(take("retireOptionalGroupsHeadroomV1"),{requireNativePlatformImageWriterV1:(actualImage:unknown,actualCustody:unknown)=>{expect(actualImage).toBe(image);expect(actualCustody).toBe(custody);},schema:protocol,validateJsonSchemaSubset:()=>[],optionalPolicy:storage.definitions.OptionalQuota,protectedGroupsV1:new WeakMap(),ClosureRetirementWindowExpiredV1:class extends Error{},checkResourceLeaseControl:(control:unknown)=>{expect(control).toBe(custody.control);if(stopped&&!row.liveControl)throw primary;},nativeImageFreshSpaceV1:async()=>({bavail:0,bsize:1}),closureRetirementWindowDueV1,Date:{now:()=>now},captureClosureProof:async()=>{captures++;return token;},closureProof:(actual:unknown)=>{expect(actual).toBe(token);return proof;},liveOptionalBytes:()=>0,invalidateGroup:async()=>{invalidations++;stopped=true;now=cases.windowMilliseconds;proof.live=false;return true;},annotateRetirementFailureV1:annotate},"retireOptionalGroupsHeadroomV1");
   let failed=false,failure:unknown,result:any;try{result=await run(image,custody,{minimumAvailableBytes:1});}catch(error){failed=true;failure=error;}
   const oracle=db.query("select ?1 partial").get(Number(row.liveControl))as{partial:number};expect(Boolean(oracle.partial)).toBe(row.partial);expect(!failed,row.id).toBe(row.partial);if(failed)expect(Object.is(failure,primary),row.id).toBe(true);else expect(result).toEqual({retiredBytes:0,retiredFiles:0,partial:true});expect(captures).toBe(1);expect(invalidations).toBe(1);
  }
 }finally{db.close();}
},60000);

test("a retained leaf linking a missing leaf skips the optional retirement with a bilingual refusal and keeps everything, while any other failure stays fatal",async()=>{
 const tree=ts.createSourceFile("closures.ts",readFileSync(sources,"utf8"),ts.ScriptTarget.Latest,true),row=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="retireOptionalGroupsHeadroomV1");if(!row)throw Error("Actual retirement owner required");
 const code=row.getText(tree).replace(/^export /u,""),image=Object.freeze({root:"controlled"}),custody=Object.freeze({kind:"kernel-ex",control:{}});
 const run=(failure:unknown)=>Function("requireNativePlatformImageWriterV1","schema","validateJsonSchemaSubset","optionalPolicy","checkResourceLeaseControl","nativeImageFreshSpaceV1","closureRetirementWindowDueV1","Date","captureClosureProof","IncompleteClosureRefusalV1","annotateRetirementFailureV1","protectedGroupsV1","ClosureRetirementWindowExpiredV1",ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText+";return retireOptionalGroupsHeadroomV1")(()=>{},protocol,()=>[],storage.definitions.OptionalQuota,()=>{},async()=>({bavail:0,bsize:1}),()=>false,{now:()=>0},async()=>{throw failure;},IncompleteClosureRefusalV1,(error:unknown)=>error,new WeakMap(),class extends Error{});
 const dangling="/image/inference/contexts/g/mr/pk-1-"+"e".repeat(16)+".idx",result=await run(new IncompleteClosureRefusalV1(dangling))(image,custody,{minimumAvailableBytes:1});
 expect(result.retiredBytes).toBe(0);expect(result.retiredFiles).toBe(0);expect(result.partial).toBeUndefined();expect(result.refusal.en).toContain(dangling);expect(result.refusal.de).toContain(dangling);expect(result.refusal.en).not.toBe(result.refusal.de);
 const other=Error("Authenticated closure record index required");await expect(run(other)(image,custody,{minimumAvailableBytes:1})).rejects.toBe(other);
 expect(new Ajv({strict:true}).compile({definitions:headroomSchema.definitions,$ref:"#/definitions/OptionalRetirement"})(result)).toBe(true);expect(new IncompleteClosureRefusalV1(dangling).message).toBe("Complete retained closure publication required");
},60000);

test("a directory whose only changed stamp field is its ctime is metadata noise, every other stamp field still counts",()=>{
 const tree=ts.createSourceFile("closures.ts",readFileSync(sources,"utf8"),ts.ScriptTarget.Latest,true),row=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="metadataOnlyDriftV1");if(!row)throw Error("Actual drift owner required");
 const drift=Function("descriptorDriftV1",ts.transpileModule(row.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText+";return metadataOnlyDriftV1")(descriptorDriftV1)as(before:string,after:string)=>boolean,base=[1,20,16877,2,64,1000,2000];
 const at=(index:number,value:number)=>base.map((part,place)=>place===index?value:part).join(":");
 expect(drift(base.join(":"),at(6,3000))).toBe(true);expect(drift(base.join(":"),base.join(":"))).toBe(false);
 for(const index of[0,1,2,3,4,5])expect(drift(base.join(":"),at(index,base[index]!+1)),String(index)).toBe(false);
 expect(drift("a:b","a:c")).toBe(false);
 const db=new Database(":memory:");try{const oracle=db.query("select substr(?1,1,length(?1)-length(?3)-1)=substr(?2,1,length(?2)-length(?4)-1) and ?3<>?4 same").get(base.join(":"),at(6,3000),"2000","3000")as{same:number};expect(Boolean(oracle.same)).toBe(true);}finally{db.close();}
});

test("an expired retirement window carries a bilingual message and its own name, never an empty failure",()=>{
 const error=new ClosureRetirementWindowExpiredV1(),[en,de]=error.message.split(" / ");
 expect(error).toBeInstanceOf(Error);expect(error.name).toBe("ClosureRetirementWindowExpiredV1");
 expect(en?.length).toBeGreaterThan(0);expect(de?.length).toBeGreaterThan(0);expect(en).not.toBe(de);
});

test("an expiry thrown by a cohort callback ends the worker body quietly and reaches the driver as the same instance",async()=>{
 const session=new URL("../../📡️session/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as ImportMeta&{semioPhysicalSourceURL?:string}).semioPhysicalSourceURL)),digest="f".repeat(64),P=protocol.definitions.Protocol.const,S=protocol.definitions.ReadSessionProtocol.const,I=inputSchema.definitions.Policy.const;
 for(const expected of[true,false]){
  const thrown=new ClosureRetirementWindowExpiredV1(),events:string[]=[],control={};let bodyFailure:unknown,queue:(string|null)[]=[];
  const ports={createRenewableIssuedResourceControlV1:(actual:unknown)=>actual,runtimeCommandNameV1,P,S,I,schema:protocol,Buffer,process,validateJsonSchemaSubset,closureReadStartupWitnessV1,closureReadInputFramesV1,closureReadReplyCreditV1,closureReadDeferredV1,closureReadCohortAdmitsV1,prepareClosureReadSourceV1:async()=>({argv:["captured"],bootstrap:"BOOT\n",digest}),withOwnedCommandChannelV1:async(_exe:unknown,_args:unknown,_cwd:unknown,_options:unknown,body:(channel:{pid:number})=>Promise<void>)=>{try{await body({pid:1});}catch(error){bodyFailure=error;throw error;}return{capture:{status:1,signal:null,stderr:""}};},writeOwnedCommandChannelV1:async()=>{if(!queue.length)queue.push(JSON.stringify({version:1,source:digest}));},readOwnedCommandChannelLineV1:async()=>queue.shift()??null,readOwnedCommandChannelDiagnosticsV1:()=>"",readOwnedCommandChannelTerminalV1:async()=>({status:1,signal:null}),closeOwnedCommandChannelV1:async()=>{events.push("close");return{status:1,signal:null};}};
  const run=(await loadProductFunctionsV1(session,["runClosureReadCohortsV1"],ports)).runClosureReadCohortsV1;
  let failure:unknown;try{await run([[{path:"/image/a",bytes:1}]],"worker","/image",control,async()=>{throw thrown;},async()=>{throw Error("Acceptance must not run");},async()=>{},expected?(error:unknown)=>error instanceof ClosureRetirementWindowExpiredV1:undefined);}catch(error){failure=error;}
  expect(String(failure),String(expected)).toBe(String(thrown));expect(Object.is(failure,thrown)).toBe(true);
  expect(bodyFailure===undefined).toBe(expected);
  expect(events.includes("close")).toBe(expected);
 }
},60000);

test("an expiry rejected by a cohort callback becomes a partial retirement result through the actual driver",async()=>{
 const tree=ts.createSourceFile("closures.ts",readFileSync(sources,"utf8"),ts.ScriptTarget.Latest,true),row=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="retireOptionalGroupsHeadroomV1");if(!row)throw Error("Actual retirement owner required");
 const image=Object.freeze({root:"controlled"}),custody=Object.freeze({kind:"kernel-ex",control:{}}),run=Function("requireNativePlatformImageWriterV1","schema","validateJsonSchemaSubset","optionalPolicy","checkResourceLeaseControl","nativeImageFreshSpaceV1","closureRetirementWindowDueV1","Date","captureClosureProof","IncompleteClosureRefusalV1","annotateRetirementFailureV1","protectedGroupsV1","ClosureRetirementWindowExpiredV1",ts.transpileModule(row.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText+";return retireOptionalGroupsHeadroomV1")(()=>{},protocol,()=>[],storage.definitions.OptionalQuota,()=>{},async()=>({bavail:0,bsize:1}),()=>false,{now:()=>0},async()=>{throw new ClosureRetirementWindowExpiredV1();},IncompleteClosureRefusalV1,(error:unknown)=>error,new WeakMap(),ClosureRetirementWindowExpiredV1);
 expect(await run(image,custody,{minimumAvailableBytes:1})).toEqual({retiredBytes:0,retiredFiles:0,partial:true});
},60000);

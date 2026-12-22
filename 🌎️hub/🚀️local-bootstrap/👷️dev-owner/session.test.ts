import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./session.fixture.json";
import schema from "./session.schema.json";
import {DevLocalHubScript} from "./🟦️.ts";

const source=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("owner.ts",source,ts.ScriptTarget.Latest,true);
const declaration=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="withRetainedDevHubSessionV1");
if(!declaration)throw Error("Retained session owner missing");
const code=ts.transpileModule(declaration.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
const host={},run={},phase={},control={},events:string[]=[];let mismatch=false,cancelled=false,publicationChanged=false,publicationMissing=false,publicationReads=0;
const expected={profileId:fixture.publication.profileId,generationId:fixture.publication.generation,bundleSha256:fixture.publication.bundleSha256,currentSha256:fixture.publication.pointerSha256,sourceCutDigest:fixture.sourceDigest,bundlePath:"/bundle",publicationRevision:"1"};
const broker={record:{runId:fixture.runId,hubOrigin:fixture.origin,profiles:[fixture.profileId]}};
const receipt={version:1,pid:42,runId:fixture.runId,origin:fixture.origin,sourceDigest:fixture.sourceDigest,binaryPath:"/test/hub",dataRoot:fixture.directory};
const api=new Function("withLocalSessionBrokerV1","withReadyRetainedHubReceiptV1","LOCAL_HUB_DEVELOPMENT_PROFILES","LOCAL_HUB_ADMINISTRATOR_PROFILE","LOCAL_ADMIN_CAPABILITY_FILE","join","validateJsonSchemaSubset","sessionSchema","trustedBootstrapCurrent","requireRetainedHubPublicationV1","checkResourceLeaseControl",code+";return withRetainedDevHubSessionV1")((r:unknown,p:unknown,s:unknown,a:unknown,body:Function)=>{expect(r).toBe(run);events.push("broker-enter");return Promise.resolve().then(()=>body(broker)).finally(()=>events.push("broker-exit"));},(h:unknown,r:unknown,p:unknown,e:unknown,body:Function)=>{expect(e).toBe(expected);expect([h,r,p]).toEqual([host,run,phase]);events.push("source-enter");return Promise.resolve().then(()=>{if(cancelled)throw Error("cancelled");return body(mismatch?{...receipt,runId:"0".repeat(32)}:receipt,control,fixture.sourceRoot);}).finally(()=>events.push("source-exit"));},[{profileId:fixture.profileId}],{profileId:"admin"},"admin.json",join,(_schema:unknown,value:unknown)=>new Ajv().validate(schema,value)?[]:["invalid"],schema,()=>({profileId:fixture.publication.profileId,sourceCutDigest:publicationMissing?undefined:fixture.sourceDigest,generationId:fixture.publication.generation,bundleSha256:fixture.publication.bundleSha256,currentSha256:publicationChanged&&publicationReads++>=0?"0".repeat(64):fixture.publication.pointerSha256}),(_root:unknown,e:unknown,digest:string)=>{expect(e).toBe(expected);if(publicationMissing||digest!==fixture.sourceDigest)throw Error("Exact retained Hub publication required");return expected;},()=>{if(cancelled)throw Error("cancelled");});

test("the actual Hub owner exposes a scoped retained session and refuses a missing consumer",async()=>{
 expect(typeof DevLocalHubScript.prototype.withRetainedSession).toBe("function");
 await expect(DevLocalHubScript.prototype.withRetainedSession.call({} as DevLocalHubScript,[],undefined as never)).rejects.toThrow("Actual retained Hub session consumer required");
});

test("retained session is consumed inside live broker and source scopes",async()=>{
 events.length=0;const actual=await api(host,run,phase,fixture.origin,fixture.publication.profileId,expected,async(session:unknown,c:unknown)=>{expect(c).toBe(control);events.push("body");return session;});
 expect(new Ajv().validate(schema,actual)).toBe(true);expect(actual).toEqual(fixture);expect(events).toEqual(["broker-enter","source-enter","body","source-exit","broker-exit"]);
});
test("mismatched broker, cancellation and callback failure close both scopes",async()=>{
 for(const mode of ["mismatch","cancelled","failure"]){events.length=0;mismatch=mode==="mismatch";cancelled=mode==="cancelled";
  await expect(api(host,run,phase,fixture.origin,fixture.publication.profileId,expected,async()=>{events.push("body");throw Error("failure");})).rejects.toThrow();
  expect(events.at(-2)).toBe("source-exit");expect(events.at(-1)).toBe("broker-exit");if(mode!=="failure")expect(events).not.toContain("body");
 }mismatch=false;cancelled=false;
});

test("owner settles the live Hub on completion, refusal and cancellation",async()=>{
 const statement=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="settleDevLocalHubV1");if(!statement)throw Error("Hub settlement owner missing");
 const compiled=ts.transpileModule(statement.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 for(const mode of ["complete","refuse","cancel"]){
  const steps:string[]=[],child={child:{exitCode:null,signalCode:null}};let pending:Promise<unknown>|undefined;
  const settle=new Function("finishLocalHub",compiled+";return settleDevLocalHubV1")(async(actual:unknown)=>{expect(actual).toBe(child);steps.push("finish");});
  const result=settle(child,async()=>{steps.push("body");if(mode!=="complete")throw Error(mode);return "done";},()=>{steps.push("stop");pending=Promise.resolve();},()=>pending);
  if(mode==="complete")expect(await result).toBe("done");else await expect(result).rejects.toThrow(mode);
  expect(steps).toEqual(["body","stop","finish"]);
 }
});

test("host/run guard rejects foreign or closed custody",()=>{
 const owner=readFileSync(new URL("../🏃️execution/🟦️.ts",import.meta.url),"utf8"),parsed=ts.createSourceFile("execution.ts",owner,ts.ScriptTarget.Latest,true),statement=parsed.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="requireLocalHubRunHostV1");
 if(!statement)throw Error("Host run guard missing");const compiled=ts.transpileModule(statement.getText(parsed).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const host={},run={},scope={},runs=new Map([[run,{host:scope}]]);let closed=false;
 const check=new Function("requireLocalHubHostV1","requireLocalHubRunV1","localHubRunsV1",compiled+";return requireLocalHubRunHostV1")((value:unknown)=>{if(value!==host)throw Error("foreign host");return scope;},(value:unknown)=>{if(value!==run||closed)throw Error("closed run");},runs);
 expect(()=>check(host,run)).not.toThrow();expect(()=>check({},run)).toThrow();runs.set(run,{host:{}});expect(()=>check(host,run)).toThrow();runs.set(run,{host:scope});closed=true;expect(()=>check(host,run)).toThrow();
});

test("production publication completes before independent Hub session",()=>{
 const owner=tree.statements.find(row=>ts.isClassDeclaration(row)&&row.name?.text==="DevLocalHubScript");if(!owner)throw Error("Hub owner missing");
 const text=owner.getText(tree),publish=text.indexOf("await withRetainedMaterializedTrustedCatalogBundleV1"),serve=text.indexOf("return serveQualified(host,context,context.control,published)",publish);expect(publish).toBeGreaterThan(-1);expect(serve).toBeGreaterThan(publish);
});

test("development owner exposes an in-child retained session callback",()=>{
 const owner=tree.statements.find(row=>ts.isClassDeclaration(row)&&row.name?.text==="DevLocalHubScript");if(!owner)throw Error("Hub owner missing");
 const text=owner.getText(tree);expect(text).toContain("withRetainedSession<T>");expect(text).toContain('SEMIO_RETAINED_HUB_CHILD!=="1"');expect(text).toContain("consume(session,control)");
});

test("owner surfaces both body and settlement failures",async()=>{
 const statement=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="settleDevLocalHubV1");if(!statement)throw Error("Hub settlement owner missing");
 const compiled=ts.transpileModule(statement.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;let stopped=false;
 const settle=new Function("finishLocalHub",compiled+";return settleDevLocalHubV1")(async()=>{throw Error("cleanup");});
 try{await settle({child:{exitCode:null,signalCode:null}},async()=>{throw Error("body");},()=>{stopped=true;},()=>undefined);throw Error("missing failure");}
 catch(error){expect(error).toBeInstanceOf(AggregateError);expect((error as AggregateError).errors.map((e:Error)=>e.message)).toEqual(["body","cleanup"]);}
 expect(stopped).toBe(true);
});

test("actual owner refuses a callback without an exact retained child request",async()=>{
 const {DevLocalHubScript}=await import("./🟦️.ts");const owner=Object.create(DevLocalHubScript.prototype);let called=false;
 await expect(owner.withRetainedSession(["http://127.0.0.1:8789","--source-cut"],async()=>{called=true;})).rejects.toThrow("exact retained Hub child");
 expect(called).toBe(false);
});

test("actual session boundary refuses fabricated run authority",async()=>{
 const {withRetainedDevHubSessionV1}=await import("./🟦️.ts");let called=false;
 expect(()=>withRetainedDevHubSessionV1({} as never,{} as never,{} as never,"http://127.0.0.1:8789",fixture.catalogProfileId,expected,async()=>{called=true;})).toThrow("Actual live local Hub child required");
 expect(called).toBe(false);
});

test("session refuses a publication changed during the callback",async()=>{
 events.length=0;publicationChanged=true;publicationReads=0;
 try{await expect(api(host,run,phase,fixture.origin,fixture.publication.profileId,expected,async()=>{events.push("body");})).rejects.toThrow();expect(events).toContain("body");expect(events.at(-1)).toBe("broker-exit");}
 finally{publicationChanged=false;publicationReads=0;}
});

test("session refuses a publication without the held source binding",async()=>{
 events.length=0;publicationMissing=true;
 try{await expect(api(host,run,phase,fixture.origin,fixture.publication.profileId,expected,async()=>{events.push("body");})).rejects.toThrow("Exact retained Hub publication required");expect(events).not.toContain("body");expect(events.at(-1)).toBe("broker-exit");}
 finally{publicationMissing=false;}
});

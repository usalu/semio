import {test,expect} from "bun:test";
import {readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import ts from "typescript";
/** 📖️ The collaboration e2e module and the child folders it is split into, read as one text. */
function collabE2eSource():string{const directory=join(process.cwd(),"🌎️hub/🧪️tests/🤝️dev-collaboration");return[join(directory,"🟦️.ts"),...readdirSync(directory,{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>join(directory,entry.name,"🟦️.ts"))].map(file=>readFileSync(file,"utf8")).join("\n");}
const readerPath="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🟦️.ts";
test("neutral Hub Host binary reader carries actual incoming phase without root regrant",()=>{
 const source=readFileSync(join(process.cwd(),readerPath),"utf8"),tree=ts.createSourceFile(readerPath,source,ts.ScriptTarget.Latest,true),owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRepositoryPublishedCargoExecutableV1");if(!owner||!ts.isFunctionDeclaration(owner))throw Error("Actual published reader owner required");expect(owner.parameters.map(row=>row.name.getText(tree))).toEqual(["manifest","name","workspace","mode","invocation","phaseControl","body","options"]);expect(owner.parameters[7]?.initializer?.getText(tree)).toBe("{}");for(const required of ["requireCheckoutSnapshotRootV1(snapshot,root)","holdCheckoutSnapshotV1(root,id)","publishedCargoSourceOwnerV1(snapshot,source)"])expect(owner.getText(tree)).toContain(required);expect(owner.getText(tree)).not.toContain("scriptCompilerAdmissionControlV1(");expect(owner.getText(tree)).toContain("requireIssuedResourceControlInvocationV1(phaseControl,invocation)");expect(owner.getText(tree)).toContain("body({path:executable,receipt,environment:store.environment},control)");
});

test("neutral Hub Host actual start refuses raw executable and free temporary allocation",()=>{
 const path="🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts",source=readFileSync(join(process.cwd(),path),"utf8"),tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true),owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="startLocalHub");if(!owner||!ts.isFunctionDeclaration(owner))throw Error("Actual local Hub start owner required");expect(owner.parameters.map(row=>row.name.getText(tree))).toEqual(["host","profiles","options"]);expect(owner.getText(tree)).not.toContain("options.binaryPath");expect(owner.getText(tree)).not.toContain("allocateLocalHubRunRoot");expect(owner.getText(tree)).toContain("requireLocalHubHostV1(host)");
});

import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "../🧬️schema/🔣️.json";
import corpus from "./🔣️.json";
import {advanceLocalHubHostStateV1,LocalHubHostLedgerV1,captureLocalHubStartV1,localHubHostPolicyV1,type LocalHubHostStateV1,type LocalHubHostEventV1} from "../🟦️.ts";
test("neutral Hub Host finite lifecycle traces agree with independent SQLite and Ajv",()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:"),policy=localHubHostPolicyV1();db.exec("CREATE TABLE state(phase TEXT,runs INTEGER,pending INTEGER,births INTEGER); INSERT INTO state VALUES('open',0,0,0)");try{for(const row of corpus.cases){expect(validate({version:1,events:row.events})).toBe(true);db.exec("UPDATE state SET phase='open',runs=0,pending=0,births=0");let state:LocalHubHostStateV1=Object.freeze({phase:"open",runs:0,pending:0,births:0}),accepted=true,independent=true;for(const event of row.events){try{state=advanceLocalHubHostStateV1(state,event as LocalHubHostEventV1);}catch{accepted=false;}const changed=db.query("UPDATE state SET runs=runs+CASE ?1 WHEN 'run-start' THEN 1 WHEN 'run-close' THEN -1 ELSE 0 END,pending=pending+CASE ?1 WHEN 'accept' THEN 1 WHEN 'settle' THEN -1 ELSE 0 END,births=births+CASE ?1 WHEN 'run-start' THEN 1 ELSE 0 END,phase=CASE ?1 WHEN 'stop' THEN 'closing' WHEN 'close' THEN 'closed' ELSE phase END WHERE phase!='closed' AND CASE ?1 WHEN 'run-start' THEN phase='open' AND runs<?2 AND births<?3 WHEN 'run-close' THEN runs>0 WHEN 'accept' THEN phase='open' AND pending<?4 WHEN 'settle' THEN pending>0 WHEN 'stop' THEN 1 WHEN 'close' THEN phase='closing' AND runs=0 AND pending=0 ELSE 0 END RETURNING *").get(event,policy.maximumActiveRuns,policy.maximumRunBirths,policy.maximumPendingOperations);if(!changed)independent=false;if(!accepted||!independent)break;}expect(accepted).toBe(row.accepted);expect(independent).toBe(row.accepted);if(accepted)expect(db.query("SELECT * FROM state").get()).toEqual(state);}}finally{db.close();}
});
test("neutral Hub Host accepted work closes births and joins descendant success and undefined",async()=>{
 const ledger=new LocalHubHostLedgerV1();let release!:()=>void,entered=false,finished=false;const barrier=new Promise<void>(done=>release=done);const accepted=ledger.run(async()=>{entered=true;await barrier;return ledger.run(async()=>{finished=true;return 7;});});await Promise.resolve();expect(entered).toBe(true);ledger.stop();expect(()=>ledger.run(async()=>0)).toThrow();let drained=false;const close=ledger.drain().then(()=>{drained=true;});await Promise.resolve();expect(drained).toBe(false);release();expect(await accepted).toBe(7);await close;expect(finished).toBe(true);ledger.close();expect(()=>ledger.run(async()=>0)).toThrow();
 const failure=new LocalHubHostLedgerV1(),marker=undefined;void failure.run(async()=>{throw marker;});await Promise.resolve();let failed=false,cause:unknown=7;try{await failure.drain();}catch(error){failed=true;cause=error;}expect(failed).toBe(true);expect(cause).toBeUndefined();failure.close();
 const reentrant=new LocalHubHostLedgerV1();await expect(reentrant.run(async()=>reentrant.drain())).rejects.toThrow("own operation");await expect(reentrant.drain()).rejects.toThrow("own operation");reentrant.close();
});
test("neutral Hub Host captures closed profiles without caller mutation or accessors",()=>{
 const profiles=[{profileId:"one",subject:"subject",displayName:"One",allowedClientClasses:["native" as const]}],options={port:7621,capture:true},captured=captureLocalHubStartV1(profiles,options);profiles[0]!.subject="changed";options.port=1;expect(captured.profiles[0]?.subject).toBe("subject");expect(captured.options.port).toBe(7621);expect(Object.isFrozen(captured.profiles[0])).toBe(true);let touched=false;const optionsWithGetter=Object.defineProperty({},"capture",{enumerable:true,get(){touched=true;return true;}});expect(()=>captureLocalHubStartV1(profiles,optionsWithGetter)).toThrow();expect(touched).toBe(false);const foreign={...options,binaryPath:"/foreign"};expect(()=>captureLocalHubStartV1(profiles,foreign)).toThrow();
});

import {PassThrough} from "node:stream";
import {LocalFrameReader} from "../../📡️framing/🟦️.ts";
test("neutral Hub Host framing retains exact terminal refusal for late reads",async()=>{const db=new Database(":memory:");try{for(const [event,expected]of([["end","EOF"],["close","closed"],["error","failed"]]as const)){const pipe=new PassThrough(),reader=new LocalFrameReader(pipe);if(event==="end")pipe.end();else if(event==="close")pipe.destroy();else pipe.destroy(Error("native endpoint failure"));await new Promise<void>(done=>setImmediate(done));expect((db.query("SELECT CASE ? WHEN 'end' THEN 'EOF' WHEN 'close' THEN 'closed' ELSE 'failed' END result").get(event)as{result:string}).result).toBe(expected);await expect(reader.read(5)).rejects.toThrow(expected);}}finally{db.close();}});

import {startLocalHub,finishLocalHub,withLocalHubHostTaskV1,type LocalHubHostV1,type LocalHubRun} from "../../🏃️execution/🟦️.ts";
test("neutral Hub Host copied paths and forged handles refuse before touching caller DATA",()=>{let touched=false;const profiles=Object.defineProperty([],"0",{get(){touched=true;throw Error("foreign getter");}}),host=Object.freeze({})as LocalHubHostV1;expect(()=>startLocalHub(host,profiles)).toThrow("Actual live local Hub Host required");expect(()=>finishLocalHub({}as LocalHubRun)).toThrow("Actual local Hub child required");expect(touched).toBe(false);});

test("neutral Hub Host actual Vitest launch keeps private Host out of worker transport",()=>{const source=readFileSync(join(process.cwd(),"🌎️hub/📦️packages/🟦️typescript/📜️script.ts"),"utf8"),tree=ts.createSourceFile("hub-script.ts",source,ts.ScriptTarget.Latest,true),owner=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==="BackendE2eScript");if(!owner)throw Error("Actual backend test owner required");expect(owner.getText(tree)).toContain("runHubVitestV1(");for(const free of["OS_HUB_BINARY","HUB_E2E_WRITER_PROBE","runVitest(","claimHubBackend("])expect(owner.getText(tree)).not.toContain(free);});

test("neutral Hub Host gated consumers retain actual factory and catalog callbacks",()=>{for(const path of["🌎️hub/🧪️tests/🤝️two-client-document/🟦️.ts","🌎️hub/🧪️tests/📈️document-growth/🟦️.ts"]){const source=readFileSync(join(process.cwd(),path),"utf8");for(const name of["receiveScriptProcessInvocation(","withBuiltLocalHubHostV1(","withMaterializedTrustedCatalogBundleV1(host,"])expect(source,path).toContain(name);for(const free of["spawnSync(","cpSync(","tmpdir(","OS_HUB_TRUSTED_CATALOG_SOURCE","OS_HUB_BINARY","HUB_E2E_WRITER_PROBE","HUB_E2E_RECEIPT"])expect(source,path).not.toContain(free);}});

test("neutral Hub Host retains physical owners through canonical and child drainage",()=>{const source=readFileSync(join(process.cwd(),"🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts"),"utf8"),start=source.indexOf("async function withLocalHubHostStorageV1"),end=source.indexOf("export function withLocalHubHostCandidateV1",start),owner=source.slice(start,end);expect(owner).toContain("held.bodySettled=true");expect(owner.indexOf("held.bodySettled=true")).toBeLessThan(owner.indexOf("held.live=false"));expect(owner).toContain("value=await withRequestedIssuedResourceControlV1(sink.control,0,");});

test("neutral Hub Host readiness consumes bounded response before JSON decoding",()=>{const source=readFileSync(join(process.cwd(),"🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts"),"utf8"),start=source.indexOf("async function waitForLocalHubReadinessV1"),end=source.indexOf("export async function waitForChildExit",start),owner=source.slice(start,end);expect(owner).not.toContain("response.json()");expect(owner).toContain("readLocalHubReadinessV1(response,scope.control)");});
test("development Hub produces its executable before retaining persistent state",()=>{
 const workspace=process.cwd();
 const owner=readFileSync(join(workspace,"🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts"),"utf8");
 for(const required of["withBuiltLocalHubHostV1(","developmentState:true","withMaterializedTrustedCatalogBundleV1(","waitForLocalHubExitV1("])expect(owner).toContain(required);
 for(const free of["spawn(","mkdirSync(","hubDevBinaryPath(","options.binaryPath"])expect(owner).not.toContain(free);
 const source=readFileSync(join(workspace,"🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts"),"utf8");
 const build=source.slice(source.indexOf("export async function withBuiltLocalHubHostV1"),source.indexOf("export function withCapturedLocalHubHostV1"));
 const reader=build.indexOf("withRepositoryPublishedCargoExecutableV1(snapshotOnly?sourceManifest:manifest");
 expect(reader).toBeGreaterThanOrEqual(0);
 expect(build.indexOf("withRepositoryDevelopmentStateV1(")).toBeGreaterThan(reader);
 expect(build).toContain("withDevelopmentLocalHubHostStorageV1(");
});

test("development Hub checks selected descriptors before building or borrowing its host",()=>{
 const source=readFileSync(join(process.cwd(),"🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts"),"utf8");
 const preflight=source.indexOf("trustedBootstrapPreflightDescriptorsV1(this.repoRoot,selection)");
 expect(preflight).toBeGreaterThan(source.indexOf("trustedBootstrapSelectPackages(packages)"));
 expect(preflight).toBeLessThan(source.indexOf("withBuiltLocalHubHostV1(this.invocation"));
 expect(preflight).toBeLessThan(source.indexOf("scriptCompilerAdmissionControlV1(this.invocation"));
});

test("private development Hub verifies its snapshot source under the published reader",()=>{
 const owner=readFileSync(join(process.cwd(),"🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts"),"utf8");
 expect(owner).toContain("snapshotSources:true");
 const source=readFileSync(join(process.cwd(),"🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts"),"utf8");
 const build=source.slice(source.indexOf("export async function withBuiltLocalHubHostV1"),source.indexOf("export function withCapturedLocalHubHostV1"));
 expect(build).toContain("withCheckoutSnapshotV1(");
 expect(build).toContain("producer:\"artifact\",invocation,control:attemptControl");
 expect(build).toContain("liveSourceOrigin:{workspace,control:attemptControl}");
 expect(build).toContain("view.owner!==owner");
 expect(build).toContain("withContainedIssuedResourceControlV1(control,attemptControl=>build(snapshot.root,attemptControl))");
 const producer=build.indexOf("await buildAdmittedCargoArtifactsV1(sourceManifest");
 const reader=build.indexOf("withRepositoryPublishedCargoExecutableV1(snapshotOnly?sourceManifest:manifest");
 expect(build).toContain("invocation,readPhase,async(artifact,control)=>");
 expect(build).toContain("snapshotOnly?{sourceRoot}:undefined");
 expect(build).toContain("withRepositoryDevelopmentStateV1(invocation,attemptControl,(state,statePhase)=>read(statePhase,state))");
 expect(build).toContain(":read(attemptControl)");
 const recheck=build.indexOf("await recheckCargoLiveOriginV1(expected.liveOrigin,control,expected.observationSha256)");
 expect(producer).toBeGreaterThanOrEqual(0);
 expect(reader).toBeGreaterThan(producer);
 expect(recheck).toBeGreaterThan(reader);
 expect(recheck).toBeLessThan(build.indexOf("withLocalHubHostStorageV1("));
 expect(build).toContain("await holdCheckoutSnapshotV1(workspace,id)");
 expect(build).toContain("await requireCheckoutSnapshotRootV1(source,workspace);await holdCheckoutSnapshotV1(workspace,id);const receipt=await requireCheckoutSnapshotRootV1(source,workspace);retainedSource=captureLocalHubRetainedSourceV1({root:source,digest:receipt.digest});return build(source)");
 expect(build).toContain("return build(source)");
});

test("Hub commands that always build a trusted catalog issue release compiler authority",async()=>{
 const workspace=process.cwd();
 const {resolveBuildInvocationV1}=await import(join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🟦️.ts"));
 for(const target of ["local-hub-owner","trusted-catalog-bootstrap","dev-collaboration"]){
  const args=["run",`os-hub:${target}`];
  expect(resolveBuildInvocationV1(workspace,args,{}).env.SEMIO_BUILD_MODE,target).toBe("release");
  expect(()=>resolveBuildInvocationV1(workspace,args,{SEMIO_BUILD_MODE:"prototype"})).toThrow("Conflicting build modes");
 }
});

test("neutral Hub Host broker consumes private run DATA and joins server and accepted tail",()=>{const source=readFileSync(join(process.cwd(),"🌎️hub/🚀️local-bootstrap/🔐️credential-issuance/🟦️.ts"),"utf8");expect(source).toContain("export function withLocalSessionBrokerV1");expect(source).not.toContain("export function startLocalSessionBroker");expect(source).toContain("await server?.stop(true)");expect(source).toContain("await ledger.drain()");expect(source).toContain("dataDir=context.dataRoot");});
test("neutral Hub Host built executable binds producer output to the current reader",()=>{const source=readFileSync(join(process.cwd(),"🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts"),"utf8"),start=source.indexOf("export async function withBuiltLocalHubHostV1"),end=source.indexOf("/**",start+5),body=source.slice(start,end);expect(body).toContain("stagedSha256");expect(body).toContain("artifact.receipt.digest!==expected.digest");expect(body).toContain("artifact.receipt.permissions!==expected.permissions");});

import {readHubVitestRequestV1} from "../../../🧪️testing/🎛️run/🟦️.ts";
import runnerSchema from "../../../🧪️testing/🎛️run/🧬️schema/🔣️.json";
import {advanceLocalHubReadinessProgressV1,type LocalHubReadinessProgressV1} from "../🟦️.ts";
test("neutral Hub Host closed Vitest DATA and readiness schedules match independent Ajv and SQLite",()=>{const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(runnerSchema);try{for(const row of[{version:1,level:"quick",scenario:"unit",backend:null,arguments:[]},{version:1,level:"long",scenario:"document-growth",backend:"sqlite",arguments:["--reporter=dot"]}]){expect(validate(row)).toBe(true);expect(JSON.stringify(readHubVitestRequestV1(row))).toBe(JSON.stringify(row));expect((db.query("SELECT json_extract(?,'$.scenario') scenario,json_array_length(json_extract(?,'$.arguments')) count").get(JSON.stringify(row),JSON.stringify(row))as{scenario:string;count:number}).scenario).toBe(row.scenario);}for(const arguments_ of[["../escape"],["--outputFile=/foreign"],["--reporter=/foreign"],["a".repeat(513)]])expect(()=>readHubVitestRequestV1({version:1,level:"quick",scenario:"unit",backend:null,arguments:arguments_})).toThrow();let touched=false;expect(()=>readHubVitestRequestV1(Object.defineProperty({},"version",{get(){touched=true;return 1;}}))).toThrow();expect(touched).toBe(false);const raw={version:1,level:"quick",scenario:"unit",backend:null,arguments:["selection"]},snapshot=readHubVitestRequestV1(raw);raw.arguments[0]="changed";expect(snapshot.arguments).toEqual(["selection"]);
 let previous:LocalHubReadinessProgressV1|null=null;for(const[row,expected]of[[["loading",0],true],[["loading-2",150],true],[["loading-2",349],true],[["loading-2",350],false]]as const){const[observation,now]=row,independent=previous===null||previous.observation!==observation||(db.query("SELECT ?-? < 200 ok").get(now,previous.observedAt)as{ok:number}).ok===1;let accepted=true;try{previous=advanceLocalHubReadinessProgressV1(previous,observation,now,200);}catch{accepted=false;}expect(accepted).toBe(expected);expect(independent).toBe(expected);}
 }finally{db.close();}});

test("neutral Hub Host backup and shutdown use nested actual Host custody without raw roots",()=>{const source=readFileSync(join(process.cwd(),"🌎️hub/🧪️testing/💾️backup-restore/🟦️.ts"),"utf8");for(const required of["withLocalHubHostCandidateV1(","withLocalHubHostTaskV1(","captureOwnedCommandResultV1(","stopLocalHubV1("])expect(source).toContain(required);for(const free of["spawnSync(","mkdtempSync(","hubSeedTrustedCatalog(","options.binaryPath","options.catalogRoot","run.child.kill(","catch(() => undefined)"])expect(source).not.toContain(free);});

import {readHubDrillRequestV1} from "../../../🧪️testing/💾️backup-restore/🎛️request/🟦️.ts";
import drillSchema from "../../../🧪️testing/💾️backup-restore/🧬️schema/🔣️.json";
test("neutral Hub Host drill DATA has finite independent schema and arithmetic bounds",()=>{const validate=new Ajv({strict:true}).compile(drillSchema),db=new Database(":memory:");try{for(const[edits,rounds,accepted]of[[1,1,true],[8192,16,true],[8193,1,false],[1,17,false],[0,1,false]]as const){const value={version:1,kind:"note",edits,rounds,heavyKinds:[]},sql=(db.query("SELECT ? BETWEEN 1 AND 8192 AND ? BETWEEN 1 AND 16 ok").get(edits,rounds)as{ok:number}).ok===1;expect(validate(value)).toBe(accepted);expect(sql).toBe(accepted);let actual=true;try{readHubDrillRequestV1(value);}catch{actual=false;}expect(actual).toBe(accepted);}expect(()=>readHubDrillRequestV1({version:1,kind:"note",edits:1,rounds:1,heavyKinds:[],binaryPath:"/foreign"})).toThrow();}finally{db.close();}});
test("neutral Hub Host imported policy mutation cannot widen private limits",()=>{const policy=localHubHostPolicyV1(),before=schema.definitions.Policy.const.maximumPendingOperations;try{schema.definitions.Policy.const.maximumPendingOperations=999;expect(policy.maximumPendingOperations).toBe(32);expect(Object.isFrozen(policy)).toBe(true);}finally{schema.definitions.Policy.const.maximumPendingOperations=before;}});

test("neutral Hub Host finite ledger refuses pressure before body birth and joins accepted siblings",async()=>{const ledger=new LocalHubHostLedgerV1();let release!:()=>void,births=0;const barrier=new Promise<void>(done=>release=done),tasks=Array.from({length:localHubHostPolicyV1().maximumPendingOperations},()=>ledger.run(async()=>{births++;await barrier;}));expect(()=>ledger.run(async()=>{births++;})).toThrow("bounded");await Promise.resolve();expect(births).toBe(32);ledger.stop();release();await Promise.all(tasks);await ledger.drain();ledger.close();expect(births).toBe(32);});
test("neutral Hub Host collaboration fixed child owner joins born descendants before releasing Host",()=>{const source=collabE2eSource();expect(source).toContain("owner.ledger.run(()=>withLocalHubHostTaskV1(");expect(source).toContain("await scope.ledger.drain()");expect(source).toContain("await finishCollabDevServerV1(server)");expect(source).toContain("await scope.terminal");expect(source).not.toContain("spawnDaemon(");expect(source).not.toContain("devHubCatalogBootstrapPublisherV1(");});

test("neutral Hub Host joins its bounded child cleanup concurrently without extending grace",()=>{const source=readFileSync(join(process.cwd(),"🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts"),"utf8"),start=source.indexOf("async function withLocalHubHostStorageV1"),end=source.indexOf("export function withLocalHubHostCandidateV1",start),owner=source.slice(start,end);expect(owner).toContain("Promise.allSettled([...scope.closing.values()])");expect(owner.indexOf("beginLocalHubHostCloseV1(scope)")).toBeLessThan(owner.indexOf("Promise.allSettled([...scope.closing.values()])"));expect(owner.indexOf("Promise.allSettled([...held.closing.values()])")).toBeLessThan(owner.indexOf("held.live=false"));});

test("neutral Hub Host first accepted failure refuses later births and joins existing undefined siblings",async()=>{const schedule=corpus.failureSchedule,validate=new Ajv({strict:true}).compile(schema.definitions.FailureSchedule),db=new Database(":memory:");expect(validate(schedule)).toBe(true);const oracle=db.query("SELECT value FROM json_each(?) ORDER BY key").all(JSON.stringify(schedule.outcomes))as{value:string}[];db.close();const ledger=new LocalHubHostLedgerV1(),primary=Error("accepted failure");let release!:()=>void,born=false;const barrier=new Promise<void>(done=>release=done),first=ledger.run(async()=>{throw primary;}),sibling=ledger.run(async()=>{await barrier;throw undefined;});await expect(first).rejects.toBe(primary);let refused=false;try{void ledger.run(async()=>{born=true;});}catch{refused=true;}release();await expect(sibling).rejects.toBeUndefined();let failure:unknown;try{await ledger.drain();}catch(error){failure=error;}expect(refused).toBe(!schedule.lateAdmitted);expect(failure).toBeInstanceOf(AggregateError);if(!(failure instanceof AggregateError))throw Error("Ordered accepted failures required");expect(failure.errors).toEqual([primary,undefined]);expect(JSON.stringify(failure.errors.map(error=>error===undefined?"undefined":"error"))).toBe(JSON.stringify(oracle.map(row=>row.value)));expect(born).toBe(false);ledger.close();});


test("neutral Hub Host every accepted prebirth admission remains inside rollback",()=>{const path="🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts",source=readFileSync(join(process.cwd(),path),"utf8"),tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);let found=false,guarded=false;function visit(node:ts.Node):void{if(ts.isThrowStatement(node)&&node.getText(tree).includes("Finite local Hub run path required")){found=true;let parent=node.parent;while(parent&&!ts.isFunctionLike(parent)){if(ts.isTryStatement(parent)&&parent.catchClause)guarded=true;parent=parent.parent;}}ts.forEachChild(node,visit);}visit(tree);expect(found).toBe(true);expect(guarded).toBe(true);});
test("neutral Hub Host requests live run closure before canonical descendant join",()=>{const schedule=corpus.closeSchedule,validate=new Ajv({strict:true}).compile(schema.definitions.CloseSchedule),db=new Database(":memory:");try{expect(validate(schedule)).toBe(true);const rows=db.query("SELECT value FROM json_each(?) ORDER BY key").all(JSON.stringify(schedule))as{value:string}[];expect(rows.map(row=>row.value).join(",")).toBe("body-return,close-request,read-terminal,drain,release");}finally{db.close();}const source=readFileSync(join(process.cwd(),"🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts"),"utf8"),start=source.indexOf("async function withLocalHubHostStorageV1"),end=source.indexOf("export function withLocalHubHostCandidateV1",start),owner=source.slice(start,end);expect(owner).toContain("finally{beginLocalHubHostCloseV1(scope);}");expect(owner.indexOf("finally{beginLocalHubHostCloseV1(scope);}")).toBeLessThan(owner.indexOf("await scope.ledger.drain()"));});

test("local I/O matrix builds its Hub from a sealed source snapshot",()=>{
 const workspace=process.cwd(),routePath="🌎️hub/🧪️tests/🚪️io-matrix/🏠️local-hub.ts",source=readFileSync(join(workspace,routePath),"utf8"),tree=ts.createSourceFile(routePath,source,ts.ScriptTarget.Latest,true),owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withLocalIoMatrixHubV1");
 if(!owner)throw Error("Actual local I/O matrix Hub owner required");
 const calls:ts.CallExpression[]=[];function visit(node:ts.Node):void{if(ts.isCallExpression(node)&&node.expression.getText(tree)==="withBuiltLocalHubHostV1")calls.push(node);ts.forEachChild(node,visit);}visit(owner);
 expect(calls).toHaveLength(1);const call=calls[0];if(!call)throw Error("Actual built Hub Host call required");
 expect(call.arguments).toHaveLength(4);const options=call.arguments[3];expect(options&&ts.isObjectLiteralExpression(options)).toBe(true);if(!options||!ts.isObjectLiteralExpression(options))throw Error("Literal snapshot options required");
 expect(options.properties).toHaveLength(1);const property=options.properties[0];expect(property&&ts.isPropertyAssignment(property)&&property.name.getText(tree)==="snapshotSources"&&property.initializer.kind===ts.SyntaxKind.TrueKeyword).toBe(true);
 const matrix=readFileSync(join(workspace,"🌎️hub/🧪️tests/🚪️io-matrix/🟦️.ts"),"utf8");expect(matrix).toContain("if (localHub) await withLocalIoMatrixHubV1(invocation, phaseControl, repoRoot, outDir, locale, run)");
});

test("live Hub owner prepares before a new source capture",()=>{const fixture=JSON.parse(readFileSync(new URL("./📸️preparation.json",import.meta.url),"utf8"));expect(new Ajv().validate({type:"object",required:["version","owner","args","before","prepare"],properties:{version:{const:1},owner:{type:"string"},args:{type:"array",items:{type:"string"}},before:{type:"string"},prepare:{type:"string"}},additionalProperties:false},fixture)).toBe(true);const path="🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts",source=readFileSync(join(process.cwd(),path),"utf8"),tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withBuiltLocalHubHostV1");if(!fn)throw Error("Hub owner required");const text=fn.getText(tree),original=text.indexOf("if(originalSource!==workspace)"),prepare=text.indexOf(fixture.prepare+"("),capture=text.indexOf(fixture.before+"(");expect(original).toBeGreaterThan(0);expect(prepare).toBeGreaterThan(original);expect(prepare).toBeLessThan(capture);expect(text).toContain(JSON.stringify(fixture.owner));expect(text.replaceAll(" ","")).toContain("[\"build\",\"--manifest-path\",manifest,\"--bin\",\"os-hub\"]");});

test("authenticated CAD root builds its real Hub from a held native checkout snapshot",()=>{
 const path="🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🟦️.ts",source=readFileSync(join(process.cwd(),path),"utf8"),tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true),calls:ts.CallExpression[]=[];
 function visit(node:ts.Node):void{if(ts.isCallExpression(node)&&node.expression.getText(tree)==="withBuiltLocalHubHostV1")calls.push(node);ts.forEachChild(node,visit);}visit(tree);
 expect(calls).toHaveLength(1);const call=calls[0]!;expect(call.arguments).toHaveLength(4);expect(call.arguments[3]!.getText(tree)).toBe("{ snapshotSources: true }");
});

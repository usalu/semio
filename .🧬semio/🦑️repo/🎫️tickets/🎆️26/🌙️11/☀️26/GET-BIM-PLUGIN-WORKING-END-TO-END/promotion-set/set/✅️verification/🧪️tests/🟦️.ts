import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,readFileSync,rmSync}from"node:fs";
import{join}from"node:path";
import{commitStagedSealedV1,discardStagedSealedV1,resolveSealedImplementationV1,type SealedResolutionV1}from"../../📤️promotion/🟦️.ts";
import{readSealedPointerV1,sealedEntryOfV1,sealedPolicyV1}from"../../🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../../🧪️tests/🧫️fixtures/🟦️.ts";
import{sealedCommandBudgetMillisecondsV1,sealedCommitFailureOfV1,sealedCommitVerdictV1,sealedConflictingKernelsV1,sealedLoadBudgetMillisecondsV1,sealedMovedActionV1,sealedRollbackTextKeyV1,sealedStretchBasisPointsV1,sealedTreesEqualV1,sealedVerifyCommandV1}from"../🟦️.ts";
import{promoteVerifiedV1}from"../🏃️promote/🟦️.ts";
import fixture from"./🔣️.json";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the vectors are the output of the independent Python oracle and carry the numbers of the policy",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"--check"],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(fixture.policy).toEqual({check:sealedPolicyV1.check,operations:sealedPolicyV1.promotion.verify.operations,leadingWords:sealedPolicyV1.leadingWords});
});

test("the load budget is measured and stretched by the host, never below the floor and never above the ceiling: every vector equals the oracle",()=>{
 for(const row of fixture.budgets){
  const facts={baselineMilliseconds:row.baseline,load:row.load,cores:row.cores};
  expect(sealedStretchBasisPointsV1(facts,sealedPolicyV1),JSON.stringify(row)).toBe(row.stretch);
  expect(sealedLoadBudgetMillisecondsV1(facts,sealedPolicyV1),JSON.stringify(row)).toBe(row.budget);
  expect(sealedCommandBudgetMillisecondsV1(facts,sealedPolicyV1),JSON.stringify(row)).toBe(row.command);
 }
 const slow={baselineMilliseconds:200000,load:13.7,cores:8};
 expect(sealedLoadBudgetMillisecondsV1(slow,sealedPolicyV1),"a host that needed 200 s is given more than the old fixed 120 s").toBeGreaterThan(120000);
 expect(sealedLoadBudgetMillisecondsV1({baselineMilliseconds:null,load:null,cores:8},sealedPolicyV1)).toBe(sealedPolicyV1.check.floorMilliseconds);
});

test("which starts are test operations and when a promotion commits or rolls back equal the oracle on every vector",()=>{
 for(const row of fixture.verify)expect(sealedVerifyCommandV1(row.argv,sealedPolicyV1)!==undefined,JSON.stringify(row)).toBe(row.verify);
 const seen=new Set<string>();
 for(const row of fixture.verdicts){
  const got=sealedCommitVerdictV1(row.entries as never,{required:row.required,ran:row.ran,exitCode:row.exitCode});
  expect(got,JSON.stringify(row)).toEqual({action:row.action,reason:row.reason});seen.add(got.action+":"+got.reason);
 }
 for(const wanted of ["commit:green","commit:nothing-staged","rollback:blocked","rollback:unstable","rollback:lock-timeout","rollback:tests-failed","rollback:tests-not-run"])expect(seen.has(wanted),wanted).toBe(true);
});

test("every way a promotion can be refused has its own typed reason with bilingual text: the commit failures, the text keys, the trees and the moved decisions equal the oracle",()=>{
 for(const row of fixture.failures)expect(sealedCommitFailureOfV1(row.status),JSON.stringify(row)).toBe(row.reason);
 expect(new Set(fixture.failures.filter(row=>row.status!=="busy"&&row.status!=="blocked"&&row.status!=="staged"&&row.status!=="fresh"&&row.status!=="promoted").map(row=>row.reason)).size).toBe(2);
 for(const row of fixture.keys){
  expect(sealedRollbackTextKeyV1(row.reason as never),row.reason).toBe(row.key);
  const text=sealedPolicyV1.texts[row.key] as {en:string;de:string}|undefined;
  expect(text,row.key).toBeDefined();expect(text!.en).toContain("{digest}");expect(text!.de).toContain("{digest}");expect(text!.en).not.toBe(text!.de);
 }
 expect(new Set(fixture.keys.map(row=>sealedPolicyV1.texts[row.key]!.en as string)).size,"no two reasons share a text").toBe(fixture.keys.length);
 for(const row of fixture.trees)expect(sealedTreesEqualV1(row.left as never,row.right as never),JSON.stringify(row)).toBe(row.equal);
 for(const row of fixture.conflicts)expect(sealedConflictingKernelsV1(row.rows as never),JSON.stringify(row.conflicting)).toEqual(row.conflicting);
 for(const row of fixture.moved)expect(sealedMovedActionV1({currentDigest:row.current,stagedDigest:row.staged,treesEqual:row.treesEqual}),JSON.stringify(row)).toBe(row.action);
});

const world=async(label:string)=>{
 const root=makeFixtureWorkspaceV1("A");roots.push(root);
 const entry=sealedEntryOfV1(root,fixtureEntryV1);
 await resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1});
 setFixtureTreeV1(root,label);
 const said:string[]=[];
 const stage=(path:string)=>resolveSealedImplementationV1(root,sealedEntryOfV1(root,path),{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1,stage:true});
 const commit=(path:string,staged:SealedResolutionV1,tested:Readonly<Record<string,unknown>>|null)=>commitStagedSealedV1(root,sealedEntryOfV1(root,path),staged,{policy:testPolicyV1,tested});
 const discard=(path:string,staged:SealedResolutionV1)=>{discardStagedSealedV1(sealedEntryOfV1(root,path),staged);};
 const base={root,door:fixtureEntryV1,kernels:[] as string[],environment:{} as NodeJS.ProcessEnv,say:(text:string)=>said.push(text),policy:testPolicyV1,stage,commit,discard};
 return{root,entry,said,base,digest:()=>readSealedPointerV1(entry)!.digest};
};
const records=(entryDirectory:string,name:string)=>existsSync(join(entryDirectory,name))?readFileSync(join(entryDirectory,name),"utf8").trim().split("\n").map(line=>JSON.parse(line)):[];

test("a green run of the suites against the candidate is what moves the pointer: the pointer is still the old one while the suites run, the record names what was tested",async()=>{
 const w=await world("B"),before=w.digest();let during:string|undefined,candidate:string|undefined;
 const code=await promoteVerifiedV1({...w.base,argv:["repo","test-file","a.test.ts"],run:async target=>{during=w.digest();candidate=target.pointer.digest;return 0;}});
 expect(code).toBe(0);expect(during,"the pointer did not move before the suites passed").toBe(before);
 expect(w.digest(),"it moves after").toBe(candidate!);expect(candidate).not.toBe(before);
 const tested=records(w.entry.directory,"promotions.jsonl").at(-1).tested;
 expect(tested).toMatchObject({command:["repo","test-file","a.test.ts"],exitCode:0});
 expect(records(w.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({verdict:"commit",reason:"green",digest:candidate});
 expect(w.said.join("")).toContain("passed against the candidate");
});

test("a failing suite rolls back automatically: no pointer moves, the staged candidate is removed, the exit status of the suites is kept and the record says why",async()=>{
 const w=await world("B"),before=w.digest();let candidate="";
 const code=await promoteVerifiedV1({...w.base,argv:["repo","test-file","a.test.ts"],run:async target=>{candidate=target.pointer.digest;return 3;}});
 expect(code).toBe(3);expect(w.digest()).toBe(before);
 expect(existsSync(w.entry.snapshot(candidate)),"the unreferenced candidate is gone").toBe(false);
 expect(records(w.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({verdict:"rollback",reason:"tests-failed",tested:{exitCode:3}});
 expect(w.said.join("")).toContain("no pointer moved");
});

test("a suite that could not start rolls back, a start that is no test operation commits after the self-checks without running anything, a blocked tree moves nothing and never runs the suites",async()=>{
 const none=await world("B"),notRun=await promoteVerifiedV1({...none.base,argv:["repo","test-file","a.test.ts"],run:async()=>undefined});
 expect(notRun).toBe(1);expect(records(none.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({reason:"tests-not-run"});
 const plain=await world("B"),before=plain.digest();let ran=false;
 expect(await promoteVerifiedV1({...plain.base,argv:["repo","capacity","status"],run:async()=>{ran=true;return 0;}})).toBe(0);
 expect(ran).toBe(false);expect(plain.digest()).not.toBe(before);expect(plain.said.join("")).toContain("Sealed snapshot");
 const broken=await world("S"),kept=broken.digest();ran=false;
 expect(await promoteVerifiedV1({...broken.base,argv:["repo","test-file","a.test.ts"],run:async()=>{ran=true;return 0;}})).toBe(1);
 expect(ran).toBe(false);expect(broken.digest()).toBe(kept);expect(records(broken.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({verdict:"rollback",reason:"blocked"});
});

test("a peer that promoted while the suites ran wins: the commit is refused and the pointer stays the peer's",async()=>{
 const w=await world("B");let peer="";
 const code=await promoteVerifiedV1({...w.base,argv:["repo","test-file","a.test.ts"],run:async()=>{
  setFixtureTreeV1(w.root,"C");await resolveSealedImplementationV1(w.root,w.entry,{capture:fixtureCaptureV1(w.root),loader:fixtureLoaderV1,policy:testPolicyV1});peer=w.digest();return 0;
 }});
 expect(code).toBe(1);expect(w.digest()).toBe(peer);expect(records(w.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({verdict:"rollback",reason:"moved"});
 expect(w.said.join("")).toContain("a peer moved the pointer");expect(w.said.join("")).toContain("ein anderer Prozess hat den Zeiger");
});

test("a peer that promoted the very snapshot under test while the suites ran is not a conflict: the commit finds it already there and succeeds",async()=>{
 const w=await world("B");let peer="";
 const code=await promoteVerifiedV1({...w.base,argv:["repo","test-file","a.test.ts"],run:async()=>{await resolveSealedImplementationV1(w.root,w.entry,{capture:fixtureCaptureV1(w.root),loader:fixtureLoaderV1,policy:testPolicyV1});peer=w.digest();return 0;}});
 expect(code).toBe(0);expect(w.digest()).toBe(peer);expect(records(w.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({verdict:"commit",reason:"green"});
});

test("captures that disagree because the live tree changed between them are captured again until the group agrees: only the conflicting kernels and the door, never a refusal of the whole group",async()=>{
 const w=await world("B"),kernel="tool/other.ts";
 await resolveSealedImplementationV1(w.root,sealedEntryOfV1(w.root,kernel),{capture:fixtureCaptureV1(w.root,kernel),loader:fixtureLoaderV1,policy:testPolicyV1});
 const calls:string[]=[],stage=(path:string)=>{calls.push(path);return w.base.stage(path);};
 const stale={files:[["x","1","s"]],directories:[],listings:[],absent:[]},moved={files:[["x","2","s"]],directories:[],listings:[],absent:[]};
 const code=await promoteVerifiedV1({...w.base,stage,kernels:[kernel],argv:["repo","capacity","status"],treeOf:(entry,round)=>entry===kernel&&round===1?moved as never:stale as never});
 expect(code).toBe(0);
 expect(calls).toEqual([fixtureEntryV1,kernel,kernel,fixtureEntryV1]);
 expect(w.said.join("")).toContain("capturing them again");
 expect(records(w.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({verdict:"commit"});
});

test("a group that never agrees is captured again only as often as the policy allows captures, then goes on to the pin that decides",async()=>{
 const w=await world("B"),kernel="tool/other.ts";
 await resolveSealedImplementationV1(w.root,sealedEntryOfV1(w.root,kernel),{capture:fixtureCaptureV1(w.root,kernel),loader:fixtureLoaderV1,policy:testPolicyV1});
 const calls:string[]=[],stage=(path:string)=>{calls.push(path);return w.base.stage(path);};
 const left={files:[["x","1","s"]],directories:[],listings:[],absent:[]},right={files:[["x","2","s"]],directories:[],listings:[],absent:[]};
 await promoteVerifiedV1({...w.base,stage,kernels:[kernel],argv:["repo","capacity","status"],treeOf:entry=>(entry===kernel?right:left) as never});
 expect(calls.length).toBe(2+2*(testPolicyV1.captureAttempts-1));
});

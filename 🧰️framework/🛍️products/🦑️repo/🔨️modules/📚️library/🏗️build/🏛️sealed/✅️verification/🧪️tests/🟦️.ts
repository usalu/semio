import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,readFileSync,readdirSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{commitStagedSealedV1,discardStagedSealedV1,leaseStagedSealedV1,loadCheckOfSnapshotV1,resolveSealedImplementationV1,type SealedResolutionV1,type SealedStagedV1,type SealedCommittedV1}from"../../📤️promotion/🟦️.ts";
import{readSealedPointerV1,readSealedReceiptV1,readSealedSnapshotV1,sealedEntryOfV1,sealedPolicyV1}from"../../🟦️.ts";
import{withNxAuthorizerReadSessionV1,type NxAuthorizerReadSessionV1}from"../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,labelOfTextV1,liveLabelV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../../🧪️tests/🧫️fixtures/🟦️.ts";
import{sealedCommandBudgetMillisecondsV1,sealedCommitFailureOfV1,sealedCommitVerdictV1,sealedLoadBudgetMillisecondsV1,sealedMovedActionV1,sealedMovedRefusalV1,sealedNotRunOfDoorV1,sealedPeerChangesV1,sealedNotRunOfGroupV1,sealedRestageableV1,sealedRollbackTextKeyV1,sealedStretchBasisPointsV1,sealedTreesEqualV1,sealedVerifyCommandV1}from"../🟦️.ts";
import{promoteVerifiedV1}from"../🏃️promote/🟦️.ts";
import fixture from"./🔣️.json";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the vectors are the output of the independent Python oracle and carry the numbers of the policy",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"--check"],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect<unknown>(fixture.policy).toEqual({check:sealedPolicyV1.check,operations:sealedPolicyV1.promotion.verify.operations,leadingWords:sealedPolicyV1.leadingWords});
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
  expect<unknown>(got,JSON.stringify(row)).toEqual({action:row.action,reason:row.reason});seen.add(got.action+":"+got.reason);
 }
 for(const wanted of ["commit:green","commit:nothing-staged","rollback:blocked","rollback:unstable","rollback:lock-timeout","rollback:load-timeout","rollback:tests-failed","rollback:tests-not-run"])expect(seen.has(wanted),wanted).toBe(true);
});

test("every way a promotion can be refused has its own typed reason with bilingual text: the commit failures, the text keys, the trees and the moved decisions equal the oracle",()=>{
 for(const row of fixture.failures)expect<string>(sealedCommitFailureOfV1(row.status),JSON.stringify(row)).toBe(row.reason);
 expect(new Set(fixture.failures.filter(row=>row.status!=="busy"&&row.status!=="blocked"&&row.status!=="staged"&&row.status!=="fresh"&&row.status!=="promoted").map(row=>row.reason)).size).toBe(3);
 for(const row of fixture.keys){
  expect(sealedRollbackTextKeyV1(row.reason as never),row.reason).toBe(row.key);
  const text=sealedPolicyV1.texts[row.key] as {en:string;de:string}|undefined;
  expect(text,row.key).toBeDefined();expect(text!.en).toContain("{digest}");expect(text!.de).toContain("{digest}");expect(text!.en).not.toBe(text!.de);
 }
 expect(new Set(fixture.keys.map(row=>sealedPolicyV1.texts[row.key]!.en as string)).size,"no two reasons share a text").toBe(fixture.keys.length);
 for(const row of fixture.trees)expect(sealedTreesEqualV1(row.left as never,row.right as never),JSON.stringify(row)).toBe(row.equal);
for(const row of fixture.peers)expect(sealedPeerChangesV1(row.based as never,row.current as never,row.candidate as never),row.label).toEqual(row.peer);
 for(const row of fixture.rebase){
  const facts={currentDigest:row.current,stagedDigest:row.staged,treesEqual:row.treesEqual,...row.peer===null?{}:{peer:row.peer as never}};
  expect<string>(sealedMovedActionV1(facts),JSON.stringify(row)).toBe(row.action);
  if(row.action==="refuse")expect<string>(sealedMovedRefusalV1(facts),JSON.stringify(row)).toBe(row.refusal);
 }
 expect(fixture.rebase.some(row=>row.action==="rebase")&&fixture.rebase.some(row=>row.action==="refuse")).toBe(true);
 for(const row of fixture.moved)expect<string>(sealedMovedActionV1({currentDigest:row.current,stagedDigest:row.staged,treesEqual:row.treesEqual}),JSON.stringify(row)).toBe(row.action);
});

const world=async(label:string)=>{
 const root=makeFixtureWorkspaceV1("A");roots.push(root);
 const entry=sealedEntryOfV1(root,fixtureEntryV1);
 await resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1});
 setFixtureTreeV1(root,label);
 const said:string[]=[];
 const stage=(path:string)=>resolveSealedImplementationV1(root,sealedEntryOfV1(root,path),{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1,stage:true});
 const commit=(path:string,staged:SealedStagedV1,tested:Readonly<Record<string,unknown>>|null)=>commitStagedSealedV1(root,sealedEntryOfV1(root,path),staged,{policy:testPolicyV1,tested});
 const discard=(path:string,staged:SealedStagedV1)=>{discardStagedSealedV1(sealedEntryOfV1(root,path),staged);};
 const base={root,door:fixtureEntryV1,kernels:[] as string[],environment:{} as NodeJS.ProcessEnv,say:(text:string)=>said.push(text),policy:testPolicyV1,stage,commit,discard};
 return{root,entry,said,base,digest:()=>readSealedPointerV1(entry)!.digest};
};
const records=(entryDirectory:string,name:string)=>existsSync(join(entryDirectory,name))?readFileSync(join(entryDirectory,name),"utf8").trim().split("\n").map(line=>JSON.parse(line)):[];

test("verified promotion serializes captures sharing an inherited grant",async()=>{
 const w=await world("B");let active=0,maximum=0;
 const stage=async()=>{active++;maximum=Math.max(maximum,active);await new Promise<void>(resolve=>setTimeout(resolve,5));active--;return {status:"fresh",pointer:{digest:"a".repeat(64)}}};
 await promoteVerifiedV1({...w.base,kernels:["one","two","three"],environment:{SEMIO_HOST_CAPACITY_GRANT:"held"},parallel:4,stage,argv:["repo","capacity","status"]});
 expect(maximum).toBe(1);
});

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
 const none=await world("B"),notRun=await promoteVerifiedV1({...none.base,argv:["repo","test-file","a.test.ts"],run:async()=>({stage:"exited-before-start",kind:"exit 1",line:"error: Cannot find module"})});
 expect(notRun).toBe(1);expect(records(none.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({reason:"tests-not-run",notRun:{stage:"exited-before-start",kind:"exit 1",line:"error: Cannot find module"}});
 expect(none.said.join(""),"the refusal names stage, kind and first error line in both languages").toMatch(/exited-before-start: exit 1; error: Cannot find module[\s\S]*exited-before-start: exit 1; error: Cannot find module/);
 const plain=await world("B"),before=plain.digest();let ran=false;
 expect(await promoteVerifiedV1({...plain.base,argv:["repo","capacity","status"],run:async()=>{ran=true;return 0;}})).toBe(0);
 expect(ran).toBe(false);expect(plain.digest()).not.toBe(before);expect(plain.said.join("")).toContain("Sealed snapshot");
 const broken=await world("B"),kept=broken.digest();ran=false;
 writeFileSync(join(broken.root,"tool/helper.ts"),'import "./broken.ts";export const v="S";');writeFileSync(join(broken.root,"tool/broken.ts"),"export const v=;");
 expect(await promoteVerifiedV1({...broken.base,argv:["repo","test-file","a.test.ts"],run:async()=>{ran=true;return 0;}})).toBe(1);
 expect(ran).toBe(false);expect(broken.digest()).toBe(kept);
 const rollback=records(broken.entry.directory,"verifications.jsonl").at(-1);
 expect(rollback).toMatchObject({verdict:"rollback",reason:"blocked",digest:kept,entries:[{entry:fixtureEntryV1,digest:kept,outcome:"blocked"}]});
});

test("a peer that promoted a newer capture while the suites ran wins by adoption: the tested candidate is released, the pointer stays the peer's and the run succeeds",async()=>{
 const w=await world("B");let peer="";
 const code=await promoteVerifiedV1({...w.base,argv:["repo","test-file","a.test.ts"],run:async()=>{
  setFixtureTreeV1(w.root,"C");await resolveSealedImplementationV1(w.root,w.entry,{capture:fixtureCaptureV1(w.root),loader:fixtureLoaderV1,policy:testPolicyV1});peer=w.digest();return 0;
 }});
 expect(code).toBe(0);expect(w.digest()).toBe(peer);expect(records(w.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({verdict:"commit",reason:"green"});
});

test("a peer that promoted the very snapshot under test while the suites ran is not a conflict: the commit finds it already there and succeeds",async()=>{
 const w=await world("B");let peer="";
 const code=await promoteVerifiedV1({...w.base,argv:["repo","test-file","a.test.ts"],run:async()=>{await resolveSealedImplementationV1(w.root,w.entry,{capture:fixtureCaptureV1(w.root),loader:fixtureLoaderV1,policy:testPolicyV1});peer=w.digest();return 0;}});
 expect(code).toBe(0);expect(w.digest()).toBe(peer);expect(records(w.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({verdict:"commit",reason:"green"});
});

test("the cause a candidate door gave no answer for is typed: signal before exit before error class, the first error line before the error text, a group names its entry and first path",()=>{
 expect(sealedNotRunOfDoorV1({stage:"exited-before-start",exit:1,signal:null,error:"",line:"error: x"})).toEqual({stage:"exited-before-start",kind:"exit 1",line:"error: x"});
 expect(sealedNotRunOfDoorV1({stage:"exited-before-start",exit:null,signal:"SIGKILL",error:"",line:""})).toEqual({stage:"exited-before-start",kind:"signal SIGKILL",line:"-"});
 expect(sealedNotRunOfDoorV1({stage:"spawn",exit:null,signal:null,error:"Error: spawn ENOENT",line:""})).toEqual({stage:"spawn",kind:"Error",line:"Error: spawn ENOENT"});
 expect(sealedNotRunOfDoorV1({stage:"timeout",exit:null,signal:null,error:"",line:""})).toEqual({stage:"timeout",kind:"none",line:"-"});
 expect(sealedNotRunOfGroupV1({kind:"trees-incoherent",entry:"a/b.ts",path:"c/d.ts"})).toEqual({stage:"candidate-group",kind:"trees-incoherent",line:"a/b.ts | c/d.ts"});
 expect(sealedNotRunOfGroupV1({kind:"loader-missing",entry:"a/b.ts"})).toMatchObject({stage:"candidate-group",kind:"loader-missing",line:expect.stringMatching(/^a\/b\.ts \| staging it again did not produce it \(SEMIO_REPO_SEAL=promote repo <command> stages it\)$/u)});
 expect(["receipt-missing","snapshot-missing","loader-missing","trees-incoherent"].map(sealedRestageableV1)).toEqual([true,true,true,false]);
});

const kernelWorld=async(change:"between"|"directory"|"none")=>{
 const w=await world("B");mkdirSync(join(w.root,"tool/🧬️schema"));writeFileSync(join(w.root,"tool/🧬️schema/one.json"),"{}");writeFileSync(join(w.root,"tool/kernel.ts"),readFileSync(join(w.root,"tool/entry.ts"),"utf8"));
 await resolveSealedImplementationV1(w.root,sealedEntryOfV1(w.root,"tool/kernel.ts"),{capture:fixtureCaptureV1(w.root,"tool/kernel.ts"),loader:fixtureLoaderV1,policy:testPolicyV1});
 let moved=false;const generations=new Set<unknown>();
 const stage=async(path:string,generation:NxAuthorizerReadSessionV1)=>{
  generations.add(generation);
  const result=await withNxAuthorizerReadSessionV1(generation,()=>resolveSealedImplementationV1(w.root,sealedEntryOfV1(w.root,path),{capture:fixtureCaptureV1(w.root,path),loader:fixtureLoaderV1,policy:testPolicyV1,stage:true,generation:true}));
  if(path===fixtureEntryV1&&!moved&&change!=="none"){moved=true;if(change==="between")setFixtureTreeV1(w.root,"C");else writeFileSync(join(w.root,"tool/🧬️schema/two.json"),"{}");}
  return result;
 };
 return{...w,generations,base:{...w.base,kernels:["tool/kernel.ts"],stage}};
};

test("a shared file that changes while the entries are staged does not split the candidates: every entry derives from the one generation of the tree that was read first, and the green candidate is coherent and tested",async()=>{
 const w=await kernelWorld("between");let tested:string|undefined;
 const code=await promoteVerifiedV1({...w.base,argv:["repo","test-file","a.test.ts"],run:async target=>{tested=target.pointer.digest;return 0;}});
 expect(code).toBe(0);expect(w.generations.size,"one generation for all entries").toBe(1);
 const last=records(w.entry.directory,"verifications.jsonl").at(-1);
 expect(last).toMatchObject({verdict:"commit",reason:"green"});expect(last.notRun).toBeUndefined();
 const kernel=sealedEntryOfV1(w.root,"tool/kernel.ts"),door=readSealedReceiptV1(w.entry,w.digest()),other=readSealedReceiptV1(kernel,readSealedPointerV1(kernel)!.digest);
 const hash=(receipt:typeof door)=>receipt!.tree!.files.find(row=>row[0]==="tool/helper.ts")![1];
 expect(hash(door),"both entries hold the same bytes of the shared file").toBe(hash(other));
 expect(liveLabelV1(w.root),"the live tree moved on").toBe("C");
 expect(labelOfTextV1(Buffer.from(readSealedSnapshotV1(w.entry,readSealedPointerV1(w.entry)!)!,"utf8").toString()),"the candidate holds the first generation").toBe("B");
});

test("candidates that disagree on a shared file are still refused with the entry and the first path named, as an invariant of the group (a store that holds two generations)",async()=>{
 const w=await world("B");writeFileSync(join(w.root,"tool/kernel.ts"),readFileSync(join(w.root,"tool/entry.ts"),"utf8"));
 await resolveSealedImplementationV1(w.root,sealedEntryOfV1(w.root,"tool/kernel.ts"),{capture:fixtureCaptureV1(w.root,"tool/kernel.ts"),loader:fixtureLoaderV1,policy:testPolicyV1});
 let moved=false;
 const stage=async(path:string)=>{const result=await resolveSealedImplementationV1(w.root,sealedEntryOfV1(w.root,path),{capture:fixtureCaptureV1(w.root,path),loader:fixtureLoaderV1,policy:testPolicyV1,stage:true});if(path===fixtureEntryV1&&!moved){moved=true;setFixtureTreeV1(w.root,"C");}return result;};
 const before=w.digest();
 expect(await promoteVerifiedV1({...w.base,...unrepairedV1,kernels:["tool/kernel.ts"],stage,argv:["repo","test-file","a.test.ts"],run:async()=>{throw Error("must not run");}})).toBe(1);
 expect(w.digest()).toBe(before);
 const last=records(w.entry.directory,"verifications.jsonl").at(-1);
 expect(last).toMatchObject({verdict:"rollback",reason:"tests-not-run",notRun:{stage:"candidate-group",kind:"trees-incoherent"}});
 expect(last.notRun.line).toContain("helper.ts");expect(w.said.join("")).toContain("trees-incoherent");
});

test("a file added to a shared directory while the entries are staged does not split the candidates: the listing of the directory is the one the first entry observed, in every candidate",async()=>{
 const w=await kernelWorld("directory");
 expect(await promoteVerifiedV1({...w.base,argv:["repo","test-file","a.test.ts"],run:async()=>0})).toBe(0);
 const kernel=sealedEntryOfV1(w.root,"tool/kernel.ts"),door=readSealedReceiptV1(w.entry,w.digest()),other=readSealedReceiptV1(kernel,readSealedPointerV1(kernel)!.digest);
 const listing=(receipt:typeof door)=>receipt!.tree!.listings.find(row=>row[0]==="tool/🧬️schema");
 expect(listing(door),"the directory was observed").toBeDefined();expect(listing(other)).toEqual(listing(door));
 expect(existsSync(join(w.root,"tool/🧬️schema/two.json")),"the live tree moved on").toBe(true);
 expect(records(w.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({verdict:"commit",reason:"green"});
 const loose=await world("B");mkdirSync(join(loose.root,"tool/🧬️schema"));writeFileSync(join(loose.root,"tool/🧬️schema/one.json"),"{}");writeFileSync(join(loose.root,"tool/kernel.ts"),readFileSync(join(loose.root,"tool/entry.ts"),"utf8"));
 await resolveSealedImplementationV1(loose.root,sealedEntryOfV1(loose.root,"tool/kernel.ts"),{capture:fixtureCaptureV1(loose.root,"tool/kernel.ts"),loader:fixtureLoaderV1,policy:testPolicyV1});
 let added=false;
 const stage=async(path:string)=>{const result=await resolveSealedImplementationV1(loose.root,sealedEntryOfV1(loose.root,path),{capture:fixtureCaptureV1(loose.root,path),loader:fixtureLoaderV1,policy:testPolicyV1,stage:true});if(path===fixtureEntryV1&&!added){added=true;writeFileSync(join(loose.root,"tool/🧬️schema/two.json"),"{}");}return result;};
 expect(await promoteVerifiedV1({...loose.base,...unrepairedV1,kernels:["tool/kernel.ts"],stage,argv:["repo","test-file","a.test.ts"],run:async()=>0}),"without a generation the same change is refused").toBe(1);
 expect(records(loose.entry.directory,"verifications.jsonl").at(-1).notRun).toMatchObject({kind:"trees-incoherent",line:expect.stringContaining("🧬️schema")});
});

const stagedBehindPeer=async(peerData:string)=>{
 const w=await world("A"),path=fixtureEntryV1,entry=sealedEntryOfV1(w.root,path),first=w.digest();
 setFixtureTreeV1(w.root,"B");writeFileSync(join(w.root,"tool/data.json"),'{"x":2}');
 const staged=await resolveSealedImplementationV1(w.root,entry,{capture:fixtureCaptureV1(w.root),loader:fixtureLoaderV1,policy:testPolicyV1,stage:true});
 expect(staged.status).toBe("staged");expect(staged.basedOn).toBe(first);
 writeFileSync(join(w.root,"tool/data.json"),peerData);
 await resolveSealedImplementationV1(w.root,entry,{capture:fixtureCaptureV1(w.root),loader:fixtureLoaderV1,policy:testPolicyV1});
 return{w,entry,staged,first,peer:w.digest()};
};

test("a peer that moved the pointer with changes the tested candidate already holds is rebased: the candidate is committed behind the peer's snapshot without running the suites again, and the pointer chain keeps the peer's snapshot",async()=>{
 const{w,entry,staged,peer}=await stagedBehindPeer('{"x":1}');
 expect(peer).not.toBe(staged.pointer.digest);
 const said:string[]=[],done=await commitStagedSealedV1(w.root,entry,staged as SealedResolutionV1,{policy:testPolicyV1,write:text=>said.push(text)});
 expect(done.status).toBe("promoted");expect(w.digest()).toBe(staged.pointer.digest);
 expect(readSealedPointerV1(entry)!.previous[0],"the peer's snapshot stays the previous one").toBe(peer);
 expect(said.join("")).toContain("without running the suites again");expect(sealedPolicyV1.texts.rebased!.de).toContain("ohne neuen Testlauf");
});

test("a peer that moved the pointer with other content for files the candidate holds, captured after the candidate, is adopted: nothing is moved, the peer's snapshot is the result and the candidate is released",async()=>{
 const{w,entry,staged,peer}=await stagedBehindPeer('{"x":3}');
 const said:string[]=[],done=await commitStagedSealedV1(w.root,entry,staged as SealedResolutionV1,{policy:testPolicyV1,write:text=>said.push(text)});
 expect(done.status).toBe("promoted");expect(done.pointer.digest).toBe(peer);expect(w.digest()).toBe(peer);
 expect(said.join("")).toContain("which was captured after it");expect(sealedPolicyV1.texts.adopted!.de).toContain("später erfasst");
});

test("a candidate captured after the peer's snapshot that holds other content for the same files supersedes it: it is committed behind the peer's pointer and the chain keeps the peer's snapshot",async()=>{
 const{w,entry,staged,peer}=await stagedBehindPeer('{"x":3}');
 const receipt=entry.receipt(peer),value=JSON.parse(readFileSync(receipt,"utf8"));value.createdAtMs=readSealedReceiptV1(entry,staged.pointer.digest)!.createdAtMs-60_000;writeFileSync(receipt,JSON.stringify(value));
 const said:string[]=[],done=await commitStagedSealedV1(w.root,entry,staged as SealedResolutionV1,{policy:testPolicyV1,write:text=>said.push(text)});
 expect(done.status).toBe("promoted");expect(w.digest()).toBe(staged.pointer.digest);
 expect(readSealedPointerV1(entry)!.previous[0]).toBe(peer);
 expect(said.join("")).toContain("which was captured before it");expect(sealedPolicyV1.texts.superseded!.de).toContain("früher erfasst");
});

test("without a capture time to compare the commit still refuses with the typed reason naming the intersecting files; the decision table adopts a snapshot that is newer or as new and supersedes only a newer candidate",()=>{
 const peer={subsumed:0,outside:0,intersecting:["a"]},base={currentDigest:"p",stagedDigest:"c",treesEqual:false,peer};
 expect(sealedMovedActionV1(base)).toBe("refuse");
 for(const[candidate,current,expected]of[[2,1,"supersede"],[1,2,"adopt"],[2,2,"adopt"]]as const)expect(sealedMovedActionV1({...base,candidateAtMs:candidate,currentAtMs:current}),candidate+"/"+current).toBe(expected);
 expect(sealedMovedActionV1({...base,peer:{...peer,intersecting:[]},candidateAtMs:1,currentAtMs:2}),"nothing intersects: rebase as before").toBe("rebase");
 expect(sealedMovedActionV1({currentDigest:"p",stagedDigest:"c",treesEqual:false,candidateAtMs:2,currentAtMs:1}),"a gone tree does not stop a newer candidate").toBe("supersede");
 expect(sealedMovedActionV1({currentDigest:"p",stagedDigest:"c",treesEqual:false,candidateAtMs:1,currentAtMs:2}),"nor an older one").toBe("adopt");
});

/** 🧱️ The invariant laws stage one entry after the other and allow no restage, so the group the candidates form is the one the tree moved under; the repair of a moved tree has its own laws. */
const unrepairedV1={parallel:1,policy:{...testPolicyV1,promotion:{...testPolicyV1.promotion,verify:{...testPolicyV1.promotion.verify,restageAttempts:0}}}};
const overBudgetV1={...testPolicyV1,maximumBytes:1};
const stageOverBudgetV1=async(policy=overBudgetV1)=>{
 const w=await world("A"),entry=sealedEntryOfV1(w.root,fixtureEntryV1,policy),first=w.digest();
 setFixtureTreeV1(w.root,"B");writeFileSync(join(w.root,"tool/data.json"),'{"x":2}');
 const staged=await resolveSealedImplementationV1(w.root,entry,{capture:fixtureCaptureV1(w.root),loader:fixtureLoaderV1,policy,stage:true});
 expect(staged.status).toBe("staged");
 return{w,entry,staged,first,policy};
};
const peerPromoteV1=async(w:Awaited<ReturnType<typeof world>>,entry:ReturnType<typeof sealedEntryOfV1>,policy:typeof overBudgetV1,peerData:string)=>{
 writeFileSync(join(w.root,"tool/data.json"),peerData);
 return resolveSealedImplementationV1(w.root,entry,{capture:fixtureCaptureV1(w.root),loader:fixtureLoaderV1,policy});
};

test("a candidate that is staged while the store is over its budget survives the collection of a concurrent peer promotion and commits",async()=>{
 const{w,entry,staged,policy}=await stageOverBudgetV1();
 const peer=await peerPromoteV1(w,entry,policy,'{"x":1}');
 expect(peer.status).toBe("promoted");
 expect(existsSync(entry.snapshot(staged.pointer.digest)),"the staged snapshot is still stored").toBe(true);
 expect(existsSync(entry.loader(staged.pointer.loader))).toBe(true);
 const done=await commitStagedSealedV1(w.root,entry,staged as SealedResolutionV1,{policy});
 expect(done.status).toBe("promoted");expect(w.digest()).toBe(staged.pointer.digest);
});

test("a candidate behind a peer whose changes the candidate already holds is rebased although the collection of the peer ran over budget; a commit and a discard release the lease",async()=>{
 const{w,entry,staged,policy}=await stageOverBudgetV1();
 const peer=await peerPromoteV1(w,entry,policy,'{"x":1}'),said:string[]=[];
 const done=await commitStagedSealedV1(w.root,entry,staged as SealedResolutionV1,{policy,write:text=>said.push(text)});
 expect(done.status).toBe("promoted");expect(said.join("")).toContain("without running the suites again");
 expect(readSealedPointerV1(entry)!.previous[0]).toBe(peer.pointer.digest);
 expect(readdirSync(entry.directory).filter(name=>name.endsWith(".stage.json")),"a commit releases its lease").toEqual([]);
 const again=await stageOverBudgetV1();
 expect(readdirSync(again.entry.directory).some(name=>name.endsWith(".stage.json"))).toBe(true);
 discardStagedSealedV1(again.entry,again.staged as SealedResolutionV1);
 expect(readdirSync(again.entry.directory).filter(name=>name.endsWith(".stage.json"))).toEqual([]);
});

test("the lease of a process that died does not protect its candidate: the collection removes the snapshot and the lease",async()=>{
 const{w,entry,staged,policy}=await stageOverBudgetV1();
 const lease=readdirSync(entry.directory).find(name=>name.endsWith(".stage.json"))!;
 const body=JSON.parse(readFileSync(join(entry.directory,lease),"utf8"));
 rmSync(join(entry.directory,lease));
 const dead=spawnSync(process.execPath,["-e","0"]).pid!;
 writeFileSync(join(entry.directory,`${staged.pointer.digest}.${dead}.stage.json`),JSON.stringify({...body,pid:dead}));
 await peerPromoteV1(w,entry,policy,'{"x":1}');
 expect(existsSync(entry.snapshot(staged.pointer.digest))).toBe(false);
 expect(readdirSync(entry.directory).filter(name=>name.endsWith(".stage.json"))).toEqual([]);
 const done=await commitStagedSealedV1(w.root,entry,staged as SealedResolutionV1,{policy});
 expect(done.status).toBe("unstaged");expect(w.digest()).not.toBe(staged.pointer.digest);
});

test("a staged candidate that is gone at the commit is its own verdict reason with its own bilingual text, never reported as a moved pointer",()=>{
 expect(sealedCommitFailureOfV1("unstaged")).toBe("stage-missing");
 expect(sealedRollbackTextKeyV1("stage-missing")).toBe("rolledBackStageMissing");
 const text=sealedPolicyV1.texts.rolledBackStageMissing as{en:string;de:string};
 expect(text.en).not.toBe(sealedPolicyV1.texts.rolledBackMoved!.en);expect(text.de).toContain("Bereitstellung");
});

test("a candidate whose load child ends without a word is blocked with its exit code and signal, never without a cause",async()=>{
 const result=await loadCheckOfSnapshotV1(process.cwd(),"{}","0".repeat(64),"process.exit(3);",{SEMIO_LANGUAGE:"en"},sealedPolicyV1,new AbortController().signal);
 expect(result.ok).toBe(false);
 if(!result.ok){expect(result.rows[0]!.message).toContain("code 3");expect(result.rows[0]!.message).toContain("signal null");}
});

test("a canary killed by a signal, ended without output or printing nothing is transient, one that printed an error is not",async()=>{
 const check=(loader:string)=>loadCheckOfSnapshotV1(process.cwd(),"{}","0".repeat(64),loader,{SEMIO_LANGUAGE:"en"},sealedPolicyV1,new AbortController().signal);
 const killed=await check('process.kill(process.pid,"SIGKILL");');
 const silent=await check("process.exit(3);");
 const printed=await check('console.error("SyntaxError: boom");process.exit(1);');
 expect([killed.ok,silent.ok,printed.ok]).toEqual([false,false,false]);
 expect([killed,silent,printed].map(row=>(row as{transient?:boolean}).transient)).toEqual([true,true,undefined]);
});

test("a rollback after the commit began names why in both languages, so a collect result never ends in a blank",()=>{
 for(const key of["rolledBackGroupFailed","rolledBackCommitFailed"])for(const language of["en","de"] as const)expect(sealedPolicyV1.texts[key]![language],`${key} ${language}`).toContain("{detail}");
});

test("a promoter that rolls a candidate back leaves the receipt and snapshot of a tree another live promoter still stages (content-addressed: one file for both), and removes them once nobody does",async()=>{
 const{entry,staged}=await stageOverBudgetV1(),digest=(staged as SealedResolutionV1).pointer.digest,peer=process.ppid;
 leaseStagedSealedV1(entry,digest,(staged as SealedResolutionV1).pointer.loader,null,Date.now(),peer);
 expect(discardStagedSealedV1(entry,staged as SealedResolutionV1),"the peer's lease keeps it").toBe(false);
 expect(readSealedReceiptV1(entry,digest)).toBeDefined();expect(existsSync(entry.snapshot(digest))).toBe(true);
 rmSync(join(entry.directory,digest+"."+peer+".stage.json"),{force:true});
 expect(discardStagedSealedV1(entry,staged as SealedResolutionV1)).toBe(true);
 expect(readSealedReceiptV1(entry,digest)).toBeUndefined();expect(existsSync(entry.snapshot(digest))).toBe(false);
});

test("a kernel whose receipt a peer's rollback took away is staged again and the promotion goes on; one that never gets its receipt back is refused with the entry named",async()=>{
 const kernel="tool/kernel.ts";let lost=1,staged=0;
 const losing=(w:Awaited<ReturnType<typeof world>>)=>async(path:string)=>{const result=await w.base.stage(path);staged++;if(path===kernel&&lost>0){lost--;rmSync(sealedEntryOfV1(w.root,kernel,testPolicyV1).receipt((result as SealedResolutionV1).pointer.digest),{force:true});}return result;};
 const w=await world("B"),code=await promoteVerifiedV1({...w.base,kernels:[kernel],stage:losing(w),argv:["repo","test-file","a.test.ts"],run:async()=>0});
 expect(code,w.said.join("")).toBe(0);expect(staged,"door, kernel, kernel again").toBe(3);
 expect(readSealedPointerV1(sealedEntryOfV1(w.root,kernel,testPolicyV1))).toBeDefined();
 const never=await world("C");lost=99;
 const refused=await promoteVerifiedV1({...never.base,kernels:[kernel],stage:losing(never),argv:["repo","test-file","a.test.ts"],run:async()=>0});
 expect(refused,never.said.join("")).toBe(1);
 expect(records(never.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({verdict:"rollback",reason:"tests-not-run",notRun:{stage:"candidate-group",kind:"receipt-missing",line:expect.stringContaining(kernel)}});
},60000);

test("a load that our own deadline or an outside kill ended without a word is tried again with a longer deadline and reported as a typed load-timeout, never as a fault of a file; a candidate that answered with an error stays a refusal",async()=>{
 const tight={...sealedPolicyV1,check:{...sealedPolicyV1.check,floorMilliseconds:300,ceilingMilliseconds:300,loadAttempts:2,loadRetryGrowthBasisPoints:20000}};
 const check=(loader:string,policy=tight)=>loadCheckOfSnapshotV1(process.cwd(),"{}","0".repeat(64),loader,{SEMIO_LANGUAGE:"en"},policy,new AbortController().signal);
 const hung=await check("setInterval(()=>{},1000);"),killed=await check('process.kill(process.pid,"SIGTERM");'),silent=await check("process.exit(3);"),printed=await check('console.error("SyntaxError: boom");process.exit(1);');
 expect(hung).toMatchObject({ok:false,transient:true,loadTimeout:{attempts:2,milliseconds:600}});
 expect(killed).toMatchObject({ok:false,loadTimeout:{attempts:2}});
 expect((silent as{loadTimeout?:unknown}).loadTimeout,"an exit status without a signal is the candidate's own").toBeUndefined();
 expect((printed as{loadTimeout?:unknown}).loadTimeout).toBeUndefined();
},60000);

test("a kernel whose receipt is gone after its commit (a cancelled child, a collection, a peer's rollback) is staged again before the group is admitted; the group is built from the pointers that are current, not from the staged candidates",async()=>{
 const kernel="tool/kernel.ts",w=await world("B");let staged=0;
 const stage=async(path:string)=>{staged++;return w.base.stage(path);};
 const commit=async(path:string,value:SealedResolutionV1,tested:Readonly<Record<string,unknown>>|null)=>{const done=await w.base.commit(path,value,tested);if(path===kernel)rmSync(sealedEntryOfV1(w.root,kernel,testPolicyV1).receipt(done.pointer.digest),{force:true});return done;};
 const code=await promoteVerifiedV1({...w.base,kernels:[kernel],stage,commit,argv:["repo","test-file","a.test.ts"],run:async()=>0});
 expect(code,w.said.join("")).toBe(0);expect(staged,"door, kernel, kernel again after the commit").toBe(3);
 expect(readSealedReceiptV1(sealedEntryOfV1(w.root,kernel,testPolicyV1),readSealedPointerV1(sealedEntryOfV1(w.root,kernel,testPolicyV1))!.digest)).toBeDefined();
 expect(records(w.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({verdict:"commit"});
},60000);

test("a group whose entries hold trees of different generations after a peer promoted one of them is made coherent by staging the incoherent entries again from a fresh read, not refused",async()=>{
 const kernel="tool/kernel.ts",w=await world("B");let staged=0;
 const stage=async(path:string)=>{staged++;return w.base.stage(path);};
 const commit=async(path:string,value:SealedResolutionV1,tested:Readonly<Record<string,unknown>>|null)=>{
  const done=await w.base.commit(path,value,tested);
  if(path===kernel){setFixtureTreeV1(w.root,"C");await resolveSealedImplementationV1(w.root,sealedEntryOfV1(w.root,kernel,testPolicyV1),{capture:fixtureCaptureV1(w.root),loader:fixtureLoaderV1,policy:testPolicyV1});}
  return done;
 };
 const code=await promoteVerifiedV1({...w.base,kernels:[kernel],stage,commit,argv:["repo","test-file","a.test.ts"],run:async()=>0});
 expect(code,w.said.join("")).toBe(0);expect(staged,"door, kernel, then the door again from a fresh read").toBeGreaterThanOrEqual(3);
 expect(liveLabelV1(w.root)).toBe("C");expect(labelOfTextV1(readSealedSnapshotV1(w.entry,readSealedPointerV1(w.entry)!)!)).toBe("C");
 expect(records(w.entry.directory,"verifications.jsonl").at(-1)).toMatchObject({verdict:"commit"});
},60000);

test("an exhausted generation keeps the previous pointer even if a stage swallows the refusal",async()=>{
 const w=await world("B"),before=w.digest();let commits=0;const stage=async(path:string,generation:NxAuthorizerReadSessionV1)=>{const result=await w.base.stage(path);try{generation.charge(Number.MAX_SAFE_INTEGER);}catch{}return result;};
 const code=await promoteVerifiedV1({...w.base,stage,commit:async(...args)=>{commits++;return w.base.commit(...args);},argv:["repo","capacity","status"]});expect(code).toBe(1);expect(commits).toBe(0);expect(w.digest()).toBe(before);
});

test("the shared generation is released before candidate verification",async()=>{
 const w=await world("B");let generation:NxAuthorizerReadSessionV1|undefined;const stage=async(path:string,session:NxAuthorizerReadSessionV1)=>{generation=session;session.files.set("fixture",Promise.resolve(new Uint8Array(8)));session.listings.set("fixture",{absent:true});session.kinds.set("fixture","absent");return w.base.stage(path);};
 const code=await promoteVerifiedV1({...w.base,stage,argv:["repo","test-file","a.test.ts"],run:async()=>{expect([generation!.files.size,generation!.listings.size,generation!.kinds.size]).toEqual([0,0,0]);return 0;}});expect(code).toBe(0);
});

test("a blocked staged result records its verified source location",async()=>{
 const w=await world("B"),before=w.digest(),pointer=readSealedPointerV1(w.entry)!;const stage=async()=>({status:"blocked",pointer,rows:[{path:"tool/helper.ts",line:1,column:4}]}) as never;
 expect(await promoteVerifiedV1({...w.base,stage,argv:["repo","test-file","a.test.ts"]})).toBe(1);expect(w.digest()).toBe(before);const rollback=records(w.entry.directory,"verifications.jsonl").at(-1);expect(rollback).toMatchObject({verdict:"rollback",reason:"blocked",blockedAgainst:before,entries:[{entry:fixtureEntryV1,outcome:"blocked",blockedLocation:{path:"tool/helper.ts",line:1,column:4}}]});expect(Object.keys(rollback.entries[0].blockedLocation).sort()).toEqual(["column","line","path"]);
});

test("verified commit receives metadata while staged payloads remain on disk",async()=>{
 const w=await world("B");let snapshot="",loader="",seen=false;const stage=async(path:string)=>{const value=await w.base.stage(path);snapshot=value.text;loader=value.loader;return value;};const commit=async(path:string,value:SealedStagedV1,tested:Readonly<Record<string,unknown>>|null)=>{seen=true;expect("text" in value).toBe(false);expect("loader" in value).toBe(false);expect(readFileSync(w.entry.snapshot(value.pointer.digest),"utf8")).toBe(snapshot);expect(readFileSync(w.entry.loader(value.pointer.loader),"utf8")).toBe(loader);return w.base.commit(path,value,tested);};expect(await promoteVerifiedV1({...w.base,stage,commit,argv:["repo","capacity","status"]})).toBe(0);expect(seen).toBe(true);
});

type CommitTypeAssert<T extends true>=T;
type LiteralStaged=SealedResolutionV1&{readonly status:"staged";readonly pointer:SealedResolutionV1["pointer"]&{readonly digest:"fixture"}};
type CommitStatusWidened=CommitTypeAssert<"promoted" extends SealedCommittedV1<LiteralStaged>["status"]?true:false>;
type CommitPointerWidened=CommitTypeAssert<string extends SealedCommittedV1<LiteralStaged>["pointer"]["digest"]?true:false>;
type CommitPayloadPreserved=CommitTypeAssert<SealedCommittedV1<LiteralStaged>["text"] extends string?true:false>;

test("verified cancellation after candidate or a kernel commit rolls back the group",async()=>{
 const fixture=(await import("./cancellation.json",{with:{type:"json"}})).default,{Database}=await import("bun:sqlite");using db=new Database(":memory:");
 for(const row of fixture.cases){const w=await kernelWorld("none"),kernel=sealedEntryOfV1(w.root,"tool/kernel.ts"),beforeDoor=w.digest(),beforeKernel=readSealedPointerV1(kernel)!.digest,stop=new AbortController();let commits=0;setFixtureTreeV1(w.root,"C");
  const commit=async(path:string,staged:SealedStagedV1,tested:Readonly<Record<string,unknown>>|null)=>{const value=await commitStagedSealedV1(w.root,sealedEntryOfV1(w.root,path),staged,{policy:testPolicyV1,tested,signal:stop.signal});commits++;if(row.abort==="kernel"&&path==="tool/kernel.ts")stop.abort(Error("cancelled"));return value;};
  const code=await promoteVerifiedV1({...w.base,signal:stop.signal,commit,argv:["repo","test-file","a.test.ts"],run:async()=>{if(row.abort==="candidate")stop.abort(Error("cancelled"));return 0;}});
  expect(code,row.id).toBe(1);expect(commits,row.id).toBe(row.commits);expect(commits,row.id).toBe((db.query("select case when ? = 'kernel' then 1 else 0 end n").get(row.abort)as{n:number}).n);expect(w.digest(),row.id).toBe(beforeDoor);expect(readSealedPointerV1(kernel)!.digest,row.id).toBe(beforeKernel);for(const entry of[w.entry,kernel])expect(readdirSync(entry.directory).filter(name=>name.endsWith(".stage.json")),row.id).toEqual([]);
 }
});

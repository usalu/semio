/** 🚦️ Contract of the front door's trampoline with real processes: it starts the front door from the stored snapshot, so a live edit that does not parse (or a live edit at all) does not reach a started command; there is no live mode (it is refused like any unknown value); a store without a snapshot that cannot be promoted ends with exit 75; a sealed door that ends before it reported its start (a snapshot that no longer loads) says so in English and German, withdraws the pointer and ends with exit 75, and the next start promotes again; the exit code and the stop signals pass through. */
import{afterAll,expect,test}from"bun:test";
import{spawn}from"node:child_process";
import{chmodSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{fileURLToPath}from"node:url";
import{findBuildDoorRootV1}from"../../../🚪️door/🟦️.ts";
import doorPolicy from"../../../🚪️door/🔣️.json";
import{findSealedRootV1,implementationModeV1,type ImplementationModeV1,sealedLightCommandV1,readSealedBlockedV1,readSealedPointerV1,sealedEntryOfV1,sealedHashV1,writeSealedFileV1}from"../../🟦️.ts";
import{runCapturedBuildSourceV1,sealedDoorRoleV1}from"../../🚪️entry/🟦️.ts";
import{resolveSealedImplementationV1}from"../../📤️promotion/🟦️.ts";
import policyData from"../../🔣️.json";
import kernelSchema from"../../../⌨️command/🧭️selection/🧬️schema/🔣️.json";
import kernelFixture from"../../../⌨️command/🧭️selection/🔣️.json";
import pinnedFixture from"../../../⌨️command/🧭️selection/🧪️tests/🔣️.json";
import{repositoryCommandKernelKeyV1,repositoryCommandKernelV1,repositoryCommandMemoryCappedV1}from"../../../⌨️command/🧭️selection/🟦️.ts";
import{acquirePartitionGroupV1,partitionGroupDigestV1,partitionGroupV1,releasePartitionPinV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{Database}from"bun:sqlite";
import memoryPolicy from"../../../🧠️memory/🧬️schema/🔣️.json";
import hostPolicy from"../../../🏡️resident/🧬️schema/🔣️.json";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1,writeFixtureManifestV1}from"../🧫️fixtures/🟦️.ts";
import loaderFixture from "../../../📥️source/🔏️closure/🍞️bun/🚚️launch/🧪️tests/🔣️.json" with {type:"json"};
import refreshAdmission from "./refresh-admission.json" with {type:"json"};
import busyPromotionCases from "./busy-promotion.json" with {type:"json"};
import busyPromotionSuccess from "./busy-promotion-success.json" with {type:"json"};

const script=fileURLToPath(new URL("../🧫️fixtures/📜️trampoline.ts",import.meta.url)),roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
/** 🏠️ What every environment of this file carries: a registry of agent sessions and a capacity ledger of its own, so no start writes into those of the person who runs it or stands in the queue of their machine. */
const state=mkdtempSync(joinTrampolineV1(tmpdir(),"trampoline-state-")),own=Object.freeze({SEMIO_AGENT_SESSION_DIRECTORY:joinTrampolineV1(state,"sessions"),SEMIO_HOST_CAPACITY_DIRECTORY:joinTrampolineV1(state,"capacity")});roots.push(state);
const promote=async(root:string)=>{const entry=sealedEntryOfV1(root,fixtureEntryV1);return resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1});};
const run=(root:string,args:string[],environment:Record<string,string|undefined>={},after?:(pid:number)=>void)=>new Promise<{code:number|null;out:string;err:string}>(accept=>{
 const child=spawn(process.execPath,[script,...args],{env:{...process.env,...own,FIXTURE_ROOT:root,SEMIO_SEALED_PARTITION_PIN:undefined,SEMIO_SEALED_PARTITION_ROOT:undefined,SEMIO_SEALED_PARTITION_DIGEST:undefined,SEMIO_SEALED_DOOR_DIGEST:undefined,SEMIO_LANGUAGE:undefined,LANG:undefined,LANGUAGE:undefined,LC_ALL:undefined,LC_MESSAGES:undefined,SEMIO_REPO_IMPLEMENTATION:undefined,SEMIO_REPO_SEAL:undefined,SEMIO_STALE_REEXEC:undefined,FIXTURE_PROMOTION:"drift",...environment} as NodeJS.ProcessEnv,stdio:["ignore","pipe","pipe"]});
 let out="",err="";child.stdout.on("data",data=>out+=data);child.stderr.on("data",data=>err+=data);child.on("close",(code,signal)=>accept({code:code??(signal==="SIGTERM"?143:null),out,err}));after?.(child.pid!);
});
const fresh=async()=>{const root=makeFixtureWorkspaceV1("A");roots.push(root);return root;};

test("the sealed door runs the stored snapshot: a live edit that does not parse is reported and held at its last proven bytes, a valid edit is promoted before a command starts (a light command or a help request runs the stored snapshot as it is and never waits for a promotion), and the mode switch has no live door",async()=>{
 const root=await fresh();
 const first=await run(root,["x","y"],{...own,SEMIO_REPO_SEAL:"sealed"});
 expect(first).toMatchObject({code:0,out:"DOOR A x,y\n"});expect(first.err).toContain("Promoted the sealed snapshot");
 expect(await run(root,["x"],{...own,SEMIO_REPO_SEAL:"sealed"})).toMatchObject({code:0,out:"DOOR A x\n",err:""});
 setFixtureTreeV1(root,"S");
 const broken=await run(root,["x"],{...own,SEMIO_REPO_SEAL:"sealed"});
 expect(broken).toMatchObject({code:0,out:"DOOR A x\n"});expect(broken.err).toContain("held back at their last proven bytes");expect(broken.err).toContain("tool/helper.ts:1:16");expect(broken.err).toContain("bleiben bei ihren zuletzt bewährten Bytes");
 setFixtureTreeV1(root,"B");
 const light=await run(root,["leases","status"],{...own,SEMIO_REPO_SEAL:"sealed"});
 expect(light).toMatchObject({code:0,out:"DOOR A leases,status\n",err:""});
 expect(await run(root,["x","--help"],{...own,SEMIO_REPO_SEAL:"sealed"})).toMatchObject({code:0,out:"DOOR A x,--help\n",err:""});
 const fixed=await run(root,["x"],{...own,SEMIO_REPO_SEAL:"sealed"});
 expect(fixed).toMatchObject({code:0,out:"DOOR B x\n"});expect(fixed.err).toContain("Promoted the sealed snapshot");
 const live=await run(root,["x"],{...own,SEMIO_REPO_SEAL:"live"});
 expect(live.code).toBe(2);expect(live.out).toBe("");expect(live.err).toContain("Expected SEMIO_REPO_SEAL=sealed|promote");
 const refused=await run(root,["x"],{...own,SEMIO_REPO_SEAL:"fast"});
 expect(refused.code).toBe(2);expect(refused.err).toContain("Expected SEMIO_REPO_SEAL=sealed|promote");expect(refused.err).toContain("Erwartet SEMIO_REPO_SEAL=sealed|promote");
},120_000);

test("a promoter that fails keeps the last good snapshot running and says so; promote mode promotes and runs nothing; promote mode refuses a file that does not parse (a worker and the landing gate take its exit 0 as proof that the installed tools ARE the live tree, so it never holds bytes back), as it refuses a tree that cannot be loaded, while ordinary commands keep the last good snapshot, and a tree that cannot be promoted and has no snapshot ends with exit 75 after the refusal and runs nothing",async()=>{
 const root=await fresh();await promote(root);setFixtureTreeV1(root,"B");
 const failed=await run(root,["x"],{...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTER:"broken"});
 expect(failed).toMatchObject({code:0,out:"DOOR A x\n"});expect(failed.err).toContain("The promotion of the live tree failed (the promoter does not load)");expect(failed.err).toContain("Die Beförderung des Arbeitsbaums ist fehlgeschlagen");
 const promoted=await run(root,["x"],{...own,SEMIO_REPO_SEAL:"promote"});
 expect(promoted).toMatchObject({code:0,out:""});expect(promoted.err).toContain("Sealed snapshot");
 expect(await run(root,["x"],{...own,SEMIO_REPO_SEAL:"sealed"})).toMatchObject({code:0,out:"DOOR B x\n",err:""});
 setFixtureTreeV1(root,"S");
 const unparsed=await run(root,["x"],{...own,SEMIO_REPO_SEAL:"promote"});
 expect(unparsed.code,"exit 0 of a promote run proves that the sealed snapshot is the live tree, so a file that does not parse refuses it").toBe(1);expect(unparsed.err).toContain("The live tree is not promoted: tool/helper.ts:1:16");expect(unparsed.err).toContain("Der Arbeitsbaum wird nicht befördert: tool/helper.ts:1:16");
 expect(await run(root,["x"],{...own,SEMIO_REPO_SEAL:"sealed"})).toMatchObject({code:0,out:"DOOR B x\n"});
 setFixtureTreeV1(root,"X");
 const refused=await run(root,["x"],{...own,SEMIO_REPO_SEAL:"promote"});
 expect(refused.code,"a file that parses but cannot be loaded has no bytes to fall back to a later load: the promotion is refused").toBe(1);
 const cold=await fresh();setFixtureTreeV1(cold,"S");
 const none=await run(cold,["a"],{...own,SEMIO_REPO_SEAL:"sealed"});
 expect(none.code).toBe(75);expect(none.out).toBe("");expect(none.err).toContain("No sealed snapshot exists yet");expect(none.err).toContain("Es gibt noch keinen versiegelten Schnappschuss");
},120_000);

test("the exit code of the sealed door is the exit code of the command, and a stop signal reaches the sealed door",async()=>{
 const root=await fresh();await promote(root);
 expect(await run(root,["exit","7"],{...own,SEMIO_REPO_SEAL:"sealed"})).toMatchObject({code:7,out:""});
 const started=Date.now();
 const stopped=await run(root,["sleep"],{...own,SEMIO_REPO_SEAL:"sealed"},pid=>{setTimeout(()=>process.kill(pid,"SIGTERM"),2500);});
 expect(stopped.code).toBe(143);expect(Date.now()-started).toBeLessThan(20_000);
},120_000);

test("the sealed door runs long literal operands through the compact loader and refuses an overlong publication",async()=>{
 const root=await fresh();await promote(root);
 const env={...own,SEMIO_REPO_SEAL:"sealed"};
 const args=["x",...loaderFixture.arguments,loaderFixture.longArgument.unit.repeat(loaderFixture.longArgument.repeat)];
 expect(await run(root,args,env)).toMatchObject({code:0,out:"DOOR A "+args.join(",")+"\n",err:""});
 const overflow=await run(root,["x","q".repeat(policyData.maximumCommandLineCharacters)],env);
 expect(overflow).toMatchObject({code:2,out:""});
 expect(overflow.err).toContain(policyData.texts.commandPublicationBounded.en);
 expect(overflow.err).toContain(policyData.texts.commandPublicationBounded.de);
},120_000);

test("a snapshot that no longer loads is reported in both languages, withdrawn, and the same start promotes the tree again once instead of failing (exit 75 only when the retry fails too)",async()=>{
 const root=await fresh();const resolved=await promote(root);const entry=sealedEntryOfV1(root,fixtureEntryV1);
 const file=entry.snapshot(resolved.pointer.digest),bytes=statSync(file).size;
 chmodSync(file,0o644);writeFileSync(file,"x".repeat(bytes));
 const result=await run(root,["a"],{...own,SEMIO_REPO_SEAL:"sealed"});
 expect(result).toMatchObject({code:0,out:"DOOR A a\n"});
 expect(result.err).toContain("The sealed front door did not start");expect(result.err).toContain("Die versiegelte Vordertür ist nicht gestartet");expect(result.err).toContain("Promoted the sealed snapshot");
 expect(readSealedPointerV1(entry)?.digest).toBe(resolved.pointer.digest);
},120_000);

test("the entry's role, kernel table and root rule are the ones the trampoline and the front door use",async()=>{
 expect(sealedDoorRoleV1).toBe("--semio-role=door");
 expect(Object.keys(kernelFixture.kernels).sort()).toEqual(Object.keys(kernelSchema.properties.kernels.const).sort());
 for(const[kind,path]of Object.entries(kernelSchema.properties.kernels.const)){const row=[...kernelFixture.cases.map(value=>({args:value.args,kind:value.kind,environment:{}})),...pinnedFixture.pinnedQueries.map(value=>({args:value.args,kind:value.expected,environment:value.environment??{}}))].find(value=>value.kind===kind);expect(row,kind).toBeDefined();const selected=repositoryCommandKernelV1(row!.args,row!.environment);expect<unknown>(selected.kind).toBe(kind);expect(selected.entry.replaceAll("\\","/").endsWith(path)).toBe(true);expect(await Bun.file(selected.entry).exists()).toBe(true);}
 await expect(runCapturedBuildSourceV1(["repo","x"],{loaderSha256:"0".repeat(64)} as never),"a start without the declared role is refused").rejects.toThrow();
 await expect(runCapturedBuildSourceV1([sealedDoorRoleV1.replace("door","other"),"x"],{loaderSha256:"0".repeat(64)} as never),"so is another role").rejects.toThrow();
 const here=fileURLToPath(new URL(".",import.meta.url));
 expect(findSealedRootV1(here)).toBe(findBuildDoorRootV1(here));
 expect(implementationModeV1({})).toBe(policyData.defaultMode as ImplementationModeV1);
 expect(sealedLightCommandV1(["repo","leases","status"],doorPolicy.light.map(row=>row.operation))).toBe(true);
 expect(sealedLightCommandV1(["repo","run","x"],doorPolicy.light.map(row=>row.operation))).toBe(false);
});

import{join as joinTrampolineV1}from"node:path";
import{existsSync as existsSyncV1,readFileSync as readTrampolineFileV1,rmSync as removeTrampolineFileV1,writeFileSync as writeTrampolineFileV1}from"node:fs";
const backdateV1=(root:string,minutes:number)=>{const entry=sealedEntryOfV1(root,fixtureEntryV1),pointer=JSON.parse(readTrampolineFileV1(entry.pointer,"utf8"));pointer.promotedAtMs=Date.now()-minutes*60_000;writeTrampolineFileV1(entry.pointer,JSON.stringify(pointer));removeTrampolineFileV1(entry.checked,{force:true});return entry;};
const detachedEndedV1=(entry:{directory:string})=>()=>{try{process.kill(JSON.parse(readTrampolineFileV1(joinTrampolineV1(entry.directory,"background.json"),"utf8")).pid,0);return false;}catch{return true;}};
const waitForV1=async(condition:()=>boolean,milliseconds=90_000)=>{const end=Date.now()+milliseconds;while(Date.now()<end){if(condition())return true;await new Promise(accept=>setTimeout(accept,200));}return false;};

test("a light command runs its snapshot untouched while the snapshot is young, runs a stale one while a detached process promotes (one notice, no repeat), promotes first when the snapshot is old, and is refused when it is far too old and the tree cannot be promoted",async()=>{
 const root=await fresh();await promote(root);const entry=sealedEntryOfV1(root,fixtureEntryV1),first=readSealedPointerV1(entry)!;
 setFixtureTreeV1(root,"B");
 expect(await run(root,["leases","status"],{...own,SEMIO_REPO_SEAL:"sealed"})).toMatchObject({code:0,out:"DOOR A leases,status\n",err:""});
 expect(existsSyncV1(entry.checked)).toBe(false);
 backdateV1(root,10);
 const stale=await run(root,["leases","status"],{...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTER:"broken"});
 expect(stale).toMatchObject({code:0,out:"DOOR A leases,status\n"});expect(stale.err).toContain("minutes old and the live tree has changed");expect(stale.err).toContain("Minuten alt und der Arbeitsbaum hat sich geändert");
 const checked=JSON.parse(readTrampolineFileV1(entry.checked,"utf8"));expect(checked).toMatchObject({digest:first.digest,drifted:true});expect(checked.refreshedAtMs).toBeGreaterThan(0);
 expect(await run(root,["--help"],{...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTER:"broken"})).toMatchObject({code:0,out:"DOOR A --help\n",err:""});
 writeTrampolineFileV1(entry.checked,JSON.stringify({...checked,atMs:checked.atMs-10*60_000,refreshedAtMs:Date.now()-1000}));
 expect(await run(root,["leases","status"],{...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTER:"broken"})).toMatchObject({code:0,out:"DOOR A leases,status\n",err:""});
 expect(await waitForV1(detachedEndedV1(entry)),"the detached promotion of the broken promoter ended").toBe(true);
 writeTrampolineFileV1(entry.checked,JSON.stringify({...checked,atMs:checked.atMs-10*60_000,refreshedAtMs:Date.now()-10*60_000}));
 const refresh=await run(root,["leases","status"],{...own,SEMIO_REPO_SEAL:"sealed"});
 expect(refresh).toMatchObject({code:0,out:"DOOR A leases,status\n"});expect(refresh.err).toContain("a new snapshot is prepared in the background");
 expect(await waitForV1(()=>readSealedPointerV1(entry)?.digest!==first.digest)).toBe(true);
 expect(await run(root,["leases","status"],{...own,SEMIO_REPO_SEAL:"sealed"})).toMatchObject({code:0,out:"DOOR B leases,status\n",err:""});
 setFixtureTreeV1(root,"C");backdateV1(root,40);
 const old=await run(root,["leases","status"],{...own,SEMIO_REPO_SEAL:"sealed"});
 expect(old).toMatchObject({code:0,out:"DOOR C leases,status\n"});expect(old.err).toContain("Promoted the sealed snapshot");
 setFixtureTreeV1(root,"X");backdateV1(root,25*60);
 const refused=await run(root,["leases","status"],{...own,SEMIO_REPO_SEAL:"sealed"});
 expect(refused.code).toBe(75);expect(refused.out).toBe("");expect(refused.err).toContain("hours old, the live tree has changed and cannot be promoted: tool/helper.ts:2:7");expect(refused.err).toContain("Stunden alt, der Arbeitsbaum hat sich geändert");
 const heavy=await run(root,["x"],{...own,SEMIO_REPO_SEAL:"sealed"});
 expect(heavy.code).toBe(0);expect(heavy.out).toBe("DOOR C x\n");
 setFixtureTreeV1(root,"B");
 expect(await run(root,["x"],{...own,SEMIO_REPO_SEAL:"sealed"})).toMatchObject({code:0,out:"DOOR B x\n"});
},300_000);

test("explicit promotion: a valid live edit never moves the snapshot a heavy or a light command runs, the drift is announced once per comparison window in both languages, a promote run moves it, a store without a snapshot promotes, an aged snapshot or the restart after a moved format stamp promotes a drifted tree (and runs the last good one when the tree is blocked), and the dashboard's repo-domain switch (rust or go) never reaches the sealed layer",async()=>{
 expect(policyData.promotion.rule).toBe("explicit");
 const root=await fresh(),explicit={...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTION:"explicit"},entry=sealedEntryOfV1(root,fixtureEntryV1);
 const cold=await run(root,["x"],explicit);
 expect(cold).toMatchObject({code:0,out:"DOOR A x\n"});expect(cold.err).toContain("Promoted the sealed snapshot");
 const first=readSealedPointerV1(entry)!;
 setFixtureTreeV1(root,"B");
 const heavy=await run(root,["x"],explicit);
 expect(heavy).toMatchObject({code:0,out:"DOOR A x\n"});expect(heavy.err).toContain("The live tree has 1 change(s) that are not promoted (first: tool/helper.ts)");expect(heavy.err).toContain("Der Arbeitsbaum hat 1 nicht beförderte Änderung(en) (zuerst: tool/helper.ts)");expect(heavy.err).not.toContain("Promoted the sealed snapshot");expect(heavy.err).not.toContain("Promoting");
 expect(await run(root,["x"],explicit)).toMatchObject({code:0,out:"DOOR A x\n",err:""});
 expect(await run(root,["leases","status"],explicit)).toMatchObject({code:0,out:"DOOR A leases,status\n",err:""});
 const checked=JSON.parse(readTrampolineFileV1(entry.checked,"utf8"));expect(checked).toMatchObject({digest:first.digest,drifted:true,refreshedAtMs:null});
 writeTrampolineFileV1(entry.checked,JSON.stringify({...checked,atMs:checked.atMs-10*60_000}));
 const again=await run(root,["leases","status"],explicit);
 expect(again).toMatchObject({code:0,out:"DOOR A leases,status\n"});expect(again.err).toContain("not promoted");
 expect(readSealedPointerV1(entry)?.digest).toBe(first.digest);
 const promoted=await run(root,["x"],{...explicit,SEMIO_REPO_SEAL:"promote"});
 expect(promoted).toMatchObject({code:0,out:""});expect(promoted.err).toContain("Sealed snapshot");
 expect(await run(root,["x"],explicit)).toMatchObject({code:0,out:"DOOR B x\n",err:""});
 setFixtureTreeV1(root,"C");backdateV1(root,25*60);
 const aged=await run(root,["x"],explicit);
 expect(aged).toMatchObject({code:0,out:"DOOR C x\n"});expect(aged.err).toContain("Promoted the sealed snapshot");
 setFixtureTreeV1(root,"X");backdateV1(root,25*60);
 const blocked=await run(root,["x"],explicit);
 expect(blocked).toMatchObject({code:0,out:"DOOR C x\n"});expect(blocked.err).toContain("The live tree is not promoted: tool/helper.ts:2:7");
 removeTrampolineFileV1(entry.checked,{force:true});
 const known=await run(root,["x"],explicit);
 expect(known).toMatchObject({code:0,out:"DOOR C x\n"});expect(known.err).toContain("not promoted (first: tool/helper.ts)");expect(known.err).not.toContain("Promoting");
 setFixtureTreeV1(root,"B");
 const restart=await run(root,["x"],{...explicit,SEMIO_STALE_REEXEC:"1"});
 expect(restart).toMatchObject({code:0,out:"DOOR B x\n"});expect(restart.err).toContain("Promoted the sealed snapshot");
 for(const value of["rust","go"]){
  expect(await run(root,["x"],{...explicit,SEMIO_REPO_IMPLEMENTATION:value})).toMatchObject({code:0,out:"DOOR B x\n"});
  const plain=await run(root,["x"],{FIXTURE_PROMOTION:"explicit",SEMIO_REPO_IMPLEMENTATION:value});
  expect(plain.code).toBe(0);expect(plain.out).toMatch(/^DOOR B x\n$/u);
 }
},300_000);

test("explicit promotion: a light command whose aged self-healing promotion leaves the snapshot where it was (a blocked tree, a promoter that fails) runs the last good snapshot like a heavy command and is never refused",async()=>{
 const root=await fresh(),explicit={...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTION:"explicit"},entry=sealedEntryOfV1(root,fixtureEntryV1);
 expect(await run(root,["x"],explicit)).toMatchObject({code:0,out:"DOOR A x\n"});
 setFixtureTreeV1(root,"X");backdateV1(root,25*60);removeTrampolineFileV1(entry.blocked,{force:true});
 const blocked=await run(root,["leases","status"],explicit);
 expect(blocked,"a blocked aged tree").toMatchObject({code:0,out:"DOOR A leases,status\n"});expect(blocked.err).toContain("tool/helper.ts:2:7");
 setFixtureTreeV1(root,"B");backdateV1(root,25*60);removeTrampolineFileV1(entry.blocked,{force:true});
 const broken=await run(root,["leases","status"],{...explicit,FIXTURE_PROMOTER:"broken"});
 expect(broken,"a promoter that fails").toMatchObject({code:0,out:"DOOR A leases,status\n"});expect(broken.err).toContain("the promoter does not load");
},300_000);

test("explicit promotion: a snapshot hours old (past the aged window, far short of a day) promotes a drifted tree, and a blocked marker of a tree that has since changed does not veto it, while a marker that still describes the live tree does",async()=>{
 const root=await fresh(),explicit={...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTION:"explicit"},entry=sealedEntryOfV1(root,fixtureEntryV1);
 expect(await run(root,["x"],explicit)).toMatchObject({code:0,out:"DOOR A x\n"});
 setFixtureTreeV1(root,"B");backdateV1(root,3*60);
 expect(await run(root,["x"],explicit),"younger than the aged window").toMatchObject({code:0,out:"DOOR A x\n"});
 setFixtureTreeV1(root,"X");backdateV1(root,5*60);removeTrampolineFileV1(entry.blocked,{force:true});
 const blocked=await run(root,["x"],explicit);
 expect(blocked,"a blocked tree").toMatchObject({code:0,out:"DOOR A x\n"});expect(blocked.err).toContain("tool/helper.ts:2:7");
 removeTrampolineFileV1(entry.checked,{force:true});
 const veto=await run(root,["x"],explicit);
 expect(veto,"the marker still describes the live tree").toMatchObject({code:0,out:"DOOR A x\n"});expect(veto.err).not.toContain("Promoted the sealed snapshot");
 setFixtureTreeV1(root,"B");removeTrampolineFileV1(entry.checked,{force:true});
 expect(readSealedBlockedV1(entry),"the stale marker is still on disk").toBeDefined();
 const healed=await run(root,["x"],explicit);
 expect(healed,"the marker belongs to a tree that no longer exists").toMatchObject({code:0,out:"DOOR B x\n"});expect(healed.err).toContain("Promoted the sealed snapshot");
},300_000);

test("explicit promotion: a drifted tree that stayed quiet for the settle window is promoted by the next command, a tree still inside the window is not, and the check after a seen drift waits for the settle window instead of the notice window",async()=>{
 const root=await fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),open={...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTION:"explicit",FIXTURE_SETTLE:"600000"},quiet={...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTION:"explicit",FIXTURE_SETTLE:"1"};
 expect(await run(root,["leases","status"],open)).toMatchObject({code:0,out:"DOOR A leases,status\n"});
 setFixtureTreeV1(root,"B");
 const young=await run(root,["leases","status"],open);
 expect(young,"the edit is younger than the window").toMatchObject({code:0,out:"DOOR A leases,status\n"});expect(young.err).not.toContain("Promoted the sealed snapshot");
 await new Promise(accept=>setTimeout(accept,50));
 const before=readSealedPointerV1(entry)!.digest,settled=await run(root,["leases","status"],quiet);
 expect(settled,"the drift was seen and the window is over: the command runs the promoted snapshot and does not wait").toMatchObject({code:0,out:"DOOR A leases,status\n"});expect(settled.err).toContain("background-promotion");expect(settled.err).toContain("Grund: background-promotion");
 expect(await waitForV1(()=>readSealedPointerV1(entry)?.digest!==before)).toBe(true);
 expect(await run(root,["leases","status"],quiet)).toMatchObject({code:0,out:"DOOR B leases,status\n"});
 expect(readSealedPointerV1(entry)).toBeDefined();
},300_000);

test("background cache collection serves the verified snapshot without starting detached promotion",async()=>{
 const db=new Database(":memory:");try{for(const row of [{args:["cache","gc","--idle"],background:"1"},{args:["repo","cache","gc","--area=unit-cache"],background:"1"},{args:["cache","gc","--idle"],background:undefined},{args:["leases","status"],background:"1"}]){
  const root=await fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),env={...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTION:"explicit",FIXTURE_SETTLE:"1",SEMIO_CACHE_BACKGROUND:row.background};
  expect((await run(root,["cache","status"],{...env,SEMIO_CACHE_BACKGROUND:undefined})).code).toBe(0);setFixtureTreeV1(root,"B");await new Promise(accept=>setTimeout(accept,50));
  const expected=(db.query<{skip:number},[number,string,string]>("select ?1=1 and ?2='cache' and ?3='gc' as skip").get(Number(row.background==="1"||row.args.includes("--idle")),...((row.args[0]==="repo"?row.args.slice(1):row.args).slice(0,2) as [string,string]))!).skip===1;
  const result=await run(root,row.args,env);expect(result).toMatchObject({code:0,out:`DOOR A ${row.args.join(",")}\n`});expect(result.err.includes("background-promotion")).toBe(!expected);if(expected)expect(readSealedPointerV1(entry)).toBeDefined();
 }const env={...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTION:"explicit",FIXTURE_SETTLE:"1",SEMIO_CACHE_BACKGROUND:"1"},missing=await fresh();setFixtureTreeV1(missing,"S");expect((await run(missing,["cache","gc"],env)).code).toBe(75);const current=await fresh();expect((await run(current,["cache","status"],{...env,SEMIO_CACHE_BACKGROUND:undefined})).code).toBe(0);setFixtureTreeV1(current,"X");expect((await run(current,["run","repo:install"],env)).code).toBe(75);
 }finally{db.close();}
},300_000);

test("the spawned front door carries the declared memory cap only for commands that read the graph or keep a Cargo run alive: run, show, exec, cargo and the cache kernels are capped by the memory policy and the host purge policy, tools, help and light commands are not, and the table agrees with an independent SQLite model",async()=>{
 const root=await fresh();await promote(root);
 const environment={...own,SEMIO_REPO_SEAL:"sealed",BUN_JSC_forceRAMSize:undefined,MIMALLOC_PURGE_DELAY:undefined},capped=`ENV ${memoryPolicy.definitions.Policy.const.childHeapMegabytes*1048576} ${hostPolicy.definitions.HostPolicy.const.memoryPurge.delayMilliseconds}\n`;
 const rows=[[["run","env"],true],[["show","env"],true],[["exec","env"],true],[["tools","env"],false],[["cache","env"],true],[["cargo","env"],true],[["x","--help"],false],[["leases","env"],false]]as const,db=new Database(":memory:");
 try{
  for(const[args,reads]of rows){
   const kind=repositoryCommandKernelV1(args,{}).kind,model=db.query("select (?1 in ('runtime','task') and ?2 not in ('tools','reset','remote-execution','leases','doctor','capacity','fleet','scheduler')) or ?1 in ('cargo','cache','cache-ledger') as reads").get(kind,args[0])as{reads:number};
   expect(repositoryCommandMemoryCappedV1(args,{})).toBe(reads);expect(Boolean(model.reads)).toBe(reads);
   const result=await run(root,[...args],environment);
   if(reads)expect(result).toMatchObject({code:0,out:capped});else expect(result.out).toBe(args[1]==="env"?"ENV undefined undefined\n":result.out);
  }
 }finally{db.close();}
},120_000);


test("explicit promotion asks each kernel once before checking the partition",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),{default:Ajv}=await import("ajv"),fixture=(await import("./📦️one-pass.json")).default,schema=(await import("./📦️one-pass-schema.json")).default;
 expect(new Ajv().validate(schema,fixture)).toBe(true);const root=await fresh(),calls:string[]=[],exit=process.exitCode;
 const oracle=new Database(":memory:"),row=oracle.query("SELECT count(*) AS n FROM (SELECT DISTINCT ? AS entry UNION ALL SELECT DISTINCT ? WHERE ? <> ?)").get("door","kernel","kernel","door") as {n:number};
 try{
  await startImplementationV1(root,fixture.argv,{...own,SEMIO_REPO_SEAL:fixture.mode},{promote:async(_root,entry)=>{calls.push(entry);const store=sealedEntryOfV1(root,entry),fs=await import("node:fs");fs.mkdirSync(store.directory,{recursive:true});fs.writeFileSync(store.pointer,JSON.stringify({version:1,entry,digest:"a".repeat(64),loader:"b".repeat(64),bytes:1,files:1,promotedAtMs:Date.now(),previous:[]}));return{status:calls.length===1?"blocked":"promoted",pointer:{digest:"a".repeat(64)}};}});
  expect(new Set(calls).size).toBe(row.n);expect(calls.length).toBe(row.n);expect(calls.filter(item=>item!==calls[0]).length).toBe(fixture.kernelCalls);
 }finally{process.exitCode=exit??0;oracle.close();}
});


test("a promoted kernel whose pointer disappeared is retried",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),root=await fresh(),calls:string[]=[],exit=process.exitCode;
 try{
  await startImplementationV1(root,["repo","cache","verify"],{...own,SEMIO_REPO_SEAL:"sealed"},{promote:async(_root,entry)=>{calls.push(entry);return{status:"promoted",pointer:{digest:"a".repeat(64)}};}});
  expect(calls.length).toBe(3);expect(calls[1]).toBe(calls[2]);
 }finally{process.exitCode=exit??0;}
});

test("a promote run promotes the whole generation: the door and every kernel of the table, each once, and runs nothing",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),root=await fresh(),calls:string[]=[],exit=process.exitCode;
 try{
  await startImplementationV1(root,["repo","status"],{...own,SEMIO_REPO_SEAL:"promote"},{promote:async(_root,entry)=>{calls.push(entry);return{status:"promoted",pointer:{digest:"a".repeat(64)}};}});
  expect(new Set(calls).size).toBe(Object.keys(kernelSchema.properties.kernels.const).length+1);
 }finally{process.exitCode=exit??0;}
});

test("an install retries busy promotion only for green adoption and releases each capacity grant",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),root=await fresh(),exit=process.exitCode,db=new Database(":memory:");
 const policy={...testPolicyV1,lock:{...testPolicyV1.lock,pollMilliseconds:1}};
 try{for(const row of busyPromotionCases){let calls=0,grants=0,held=false;process.exitCode=0;
  const oracle=db.query("select case when ?2 then coalesce((select cast(key as integer)+1 from json_each(?1) where value<>'busy' order by cast(key as integer) limit 1),json_array_length(?1)) else 1 end as calls").get(JSON.stringify(row.statuses),Number(row.retry)) as {calls:number};
  await startImplementationV1(root,["repo","run","repo-mcp:install"],{...own,SEMIO_REPO_SEAL:"sealed",SEMIO_REPO_INSTALL_SOURCE:row.source},{entry:fixtureEntryV1,policy,promotionCapacity:async(env,_say,signal,work)=>{expect(held).toBe(false);held=true;grants++;try{return await work(env,signal??new AbortController().signal);}finally{held=false;}},promote:async()=>({status:row.statuses[calls++] as "busy"|"blocked",pointer:{digest:"a".repeat(64)}})});
  expect(calls,row.name).toBe(oracle.calls);expect(calls,row.name).toBe(row.calls);expect(grants,row.name).toBe(row.calls);expect(held).toBe(false);expect(process.exitCode,row.name).toBe(row.exit);
 }}finally{process.exitCode=exit??0;db.close();}
});

test("a busy green promotion retries and launches the exact captured source",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),{readSealedReceiptV1}=await import("../../🟦️.ts"),root=await fresh(),exit=process.exitCode,db=new Database(":memory:"),marker=joinTrampolineV1(root,"launched.txt"),entryFile=joinTrampolineV1(root,fixtureEntryV1),source=readFileSync(entryFile,"utf8");let calls=0,status:string|undefined;
 const policy={...testPolicyV1,lock:{...testPolicyV1.lock,pollMilliseconds:1}};
 try{
  const oracle=db.query("select json_array_length(?1) as calls, json_extract(?1,'$[#-1]') as final").get(JSON.stringify(busyPromotionSuccess.statuses)) as {calls:number;final:string};
  expect(source).toContain('import{writeSync}from"node:fs"');expect(source).toContain('console.log("DOOR "+v');
  writeFileSync(entryFile,source.replace('import{writeSync}from"node:fs"','import{writeSync,writeFileSync}from"node:fs"').replace('console.log("DOOR "+v','if(process.env.FIXTURE_LAUNCHED)writeFileSync(process.env.FIXTURE_LAUNCHED,"yes");console.log("DOOR "+v'));
  process.exitCode=0;
  await startImplementationV1(root,["repo","run","repo-mcp:install"],{...own,SEMIO_REPO_SEAL:"sealed",SEMIO_REPO_INSTALL_SOURCE:"green",FIXTURE_LAUNCHED:marker},{entry:fixtureEntryV1,policy,promotionCapacity:(env,_say,signal,work)=>work(env,signal??new AbortController().signal),promote:async()=>{if(++calls===1)return{status:"busy"} as never;const outcome=await resolveSealedImplementationV1(root,sealedEntryOfV1(root,fixtureEntryV1,policy),{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy,current:true});status=outcome.status;return outcome;}});
  const store=sealedEntryOfV1(root,fixtureEntryV1,policy),pointer=readSealedPointerV1(store)!;
  expect(calls).toBe(oracle.calls);expect(calls).toBe(busyPromotionSuccess.calls);expect(status).toBe(oracle.final);expect(readSealedReceiptV1(store,pointer.digest)?.exactSource).toBe(true);expect(process.exitCode).toBe(busyPromotionSuccess.exit);expect(readFileSync(marker,"utf8")).toBe(busyPromotionSuccess.marker);
 }finally{process.exitCode=exit??0;db.close();}
});

test("a second install launches the entries an earlier run sealed while their source is unchanged",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),root=await fresh(),exit=process.exitCode,marker=joinTrampolineV1(root,"launched.txt"),entryFile=joinTrampolineV1(root,fixtureEntryV1),source=readFileSync(entryFile,"utf8");let calls=0;
 const policy={...testPolicyV1,lock:{...testPolicyV1.lock,pollMilliseconds:1}};
 const options={entry:fixtureEntryV1,policy,promotionCapacity:(env:NodeJS.ProcessEnv,_say:unknown,signal:AbortSignal|undefined,work:(env:NodeJS.ProcessEnv,signal:AbortSignal)=>Promise<unknown>)=>work(env,signal??new AbortController().signal),promote:async()=>{calls++;return resolveSealedImplementationV1(root,sealedEntryOfV1(root,fixtureEntryV1,policy),{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy,current:true});}};
 const install=()=>startImplementationV1(root,["repo","run","repo-mcp:install"],{...own,SEMIO_REPO_SEAL:"sealed",SEMIO_REPO_INSTALL_SOURCE:"green",FIXTURE_LAUNCHED:marker},options as never);
 try{
  writeFileSync(entryFile,source.replace('import{writeSync}from"node:fs"','import{writeSync,writeFileSync}from"node:fs"').replace('console.log("DOOR "+v','if(process.env.FIXTURE_LAUNCHED)writeFileSync(process.env.FIXTURE_LAUNCHED,"yes");console.log("DOOR "+v'));
  process.exitCode=0;await install();
  expect(process.exitCode).toBe(0);expect(readFileSync(marker,"utf8")).toBe("yes");expect(calls).toBeGreaterThan(0);
  rmSync(marker,{force:true});await new Promise(accept=>setTimeout(accept,5));
  process.exitCode=0;await install();
  expect(process.exitCode).toBe(0);expect(readFileSync(marker,"utf8")).toBe("yes");
 }finally{process.exitCode=exit??0;}
});

test("a green install can cancel while waiting between busy promotions",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),root=await fresh(),exit=process.exitCode,prior=new Set(process.listeners("SIGINT"));let calls=0,cancelled=false;
 const policy={...testPolicyV1,lock:{...testPolicyV1.lock,pollMilliseconds:1000}};
 try{
  await startImplementationV1(root,["repo","run","repo-mcp:install"],{...own,SEMIO_REPO_SEAL:"sealed",SEMIO_REPO_INSTALL_SOURCE:"green"},{entry:fixtureEntryV1,policy,promotionCapacity:async(env,_say,signal,work)=>{const result=await work(env,signal??new AbortController().signal);const attached=process.listeners("SIGINT").filter(listener=>!prior.has(listener));if(attached.length!==1)throw Error("expected one promotion signal listener");if(!cancelled){cancelled=true;setTimeout(()=>attached[0]!("SIGINT"),10);}return result;},promote:async()=>{calls++;return{status:"busy",pointer:{digest:"a".repeat(64)}};}});
  expect(calls).toBe(1);expect(process.exitCode).toBe(130);
 }finally{process.exitCode=exit??0;}
});

test("a current command promotes with the wait demand and refuses (exit 75) when no promotion succeeded; an ordinary command asks no demand",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),root=await fresh(),exit=process.exitCode,demands:unknown[]=[];
 const promotionCapacity:NonNullable<import("../../🚦️trampoline/🟦️.ts").TrampolineOptionsV1["promotionCapacity"]>=(environment,_write,signal,work)=>work(environment,signal??new AbortController().signal);
 try{
  await startImplementationV1(root,["repo","run","repo-mcp:install"],{...own,SEMIO_REPO_SEAL:"sealed"},{promotionCapacity,promote:async(_root,_entry,_environment,_write,_stage,_generation,demand)=>{demands.push(demand?.current);return{status:"busy",pointer:{digest:"a".repeat(64)}};}});
  expect(process.exitCode).toBe(75);expect(demands.length).toBeGreaterThan(0);expect(demands.every(value=>value===true)).toBe(true);
  process.exitCode=0;demands.length=0;
  await startImplementationV1(root,["repo","run","os-hub-ts:two-client-e2e"],{...own,SEMIO_REPO_SEAL:"sealed"},{promotionCapacity,promote:async(_root,_entry,_environment,_write,_stage,_generation,demand)=>{demands.push(demand?.current);return{status:"promoted",pointer:{digest:"a".repeat(64)}};}});
  expect(demands.length).toBeGreaterThan(0);expect(demands.every(value=>value===undefined)).toBe(true);
 }finally{process.exitCode=exit??0;}
});

test("a command that runs other repo commands pins the door and every kernel of the table, a leaf command only its own kernel: the nested front door is admitted to the group of its parent, so test-file must cover run",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),exit=process.exitCode,total=Object.keys(kernelSchema.properties.kernels.const).length,db=new Database(":memory:");
 const promotionCapacity:NonNullable<import("../../🚦️trampoline/🟦️.ts").TrampolineOptionsV1["promotionCapacity"]>=(environment,_write,signal,work)=>work(environment,signal??new AbortController().signal);
 try{
  for(const row of kernelFixture.nestingCases){
   const root=await fresh(),calls:string[]=[];
   await startImplementationV1(root,["repo",...row.args],{...own,SEMIO_REPO_SEAL:"sealed"},{promotionCapacity,promote:async(_root,entry)=>{calls.push(entry);return{status:"promoted",pointer:{digest:"a".repeat(64)}};}});
   const model=db.query<{n:number},[number,number,number]>("SELECT CASE WHEN ?3 THEN 0 WHEN ?1 THEN ?2 + 1 ELSE 2 END AS n").get(Number(row.nests),total,Number(row.args[0]==="fleet"&&row.args[1]==="status"))!.n;
   expect(new Set(calls).size,row.args.join(" ")).toBe(model);
  }
  const nested=await fresh(),inner:string[]=[],outer:string[]=[];
  await startImplementationV1(nested,["repo","test-file","x"],{...own,SEMIO_REPO_SEAL:"sealed"},{promotionCapacity,promote:async(_root,entry)=>{outer.push(entry);return{status:"promoted",pointer:{digest:"a".repeat(64)}};}});
  await startImplementationV1(nested,["repo","run","x:y"],{...own,SEMIO_REPO_SEAL:"sealed"},{promotionCapacity,promote:async(_root,entry)=>{inner.push(entry);return{status:"promoted",pointer:{digest:"a".repeat(64)}};}});
  expect(new Set(inner).size,"the nested kernel is one the parent pinned").toBeLessThanOrEqual(new Set(outer).size);
 }finally{process.exitCode=exit??0;db.close();}
},120_000);

test("a cold kernel starts only one promotion even when the door wants a background refresh",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),root=await fresh(),exit=process.exitCode,db=new Database(":memory:"),phases:string[]=[];
 const policy={...testPolicyV1,promotion:{...testPolicyV1.promotion,rule:"explicit" as const,noticeMilliseconds:0,settleMilliseconds:0,agedMilliseconds:3_600_000,group:{...testPolicyV1.promotion.group,debounceMilliseconds:0}}};
 const door=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../🚪️entry/🟦️.ts",import.meta.url))),store=sealedEntryOfV1(root,door,policy),digest="a".repeat(64),loader="b".repeat(64);
 writeSealedFileV1(store.pointer,JSON.stringify({version:1,entry:door,digest,loader,promotedAtMs:Date.now()-1000,bytes:1,files:1,previous:[]}));
 const background=()=>{phases.push("background");return undefined;};
 try{
  const expected=db.query<{phase:string},[number,number]>("SELECT CASE WHEN ?1 THEN 'foreground' WHEN ?2 THEN 'background' END AS phase").all(Number(refreshAdmission.missingKernel),Number(refreshAdmission.backgroundRequested)).map(row=>row.phase);
  expect(refreshAdmission.expected).toEqual(expected);
  await startImplementationV1(root,refreshAdmission.args,{...own,SEMIO_REPO_SEAL:"sealed",SEMIO_LANGUAGE:"en"},{policy,refresh:background,refreshIdle:()=>true,groupRefresh:background,
   promotionCapacity:(environment,_write,signal,work)=>{phases.push("foreground");return work(environment,signal??new AbortController().signal);},
   promote:async()=>({status:"promoted",pointer:{digest}}),
  });
  expect(phases).toEqual(expected);
 }finally{db.close();process.exitCode=exit??0;}
});

test("a cold named fleet run launches once with only its pinned runtime and cannot widen the pin for automatic placement",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts");
 const {join}=await import("node:path"),root=await fresh(),exit=process.exitCode;
 const door=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../🚪️entry/🟦️.ts",import.meta.url)));
 const args=["--language=en","fleet","run","tools","verify","rust","--on=g1-m17"];
 const runtime=repositoryCommandKernelKeyV1(repositoryCommandKernelV1(args,{}).entry);
 const observed=join(root,"launch.jsonl"),calls:string[]=[];
 const environment={...own,SEMIO_REPO_SEAL:"sealed",SEMIO_FLEET_RUN_FALLBACK:"on",NAMED_FLEET_OBSERVATION:observed};
 const options:import("../../🚦️trampoline/🟦️.ts").TrampolineOptionsV1={
  policy:testPolicyV1,promotionCapacity:(env,_say,signal,work)=>work(env,signal??new AbortController().signal),
  promote:async(_root,entry)=>{
   calls.push(entry);
   if(entry!==door&&entry!==runtime)throw Error("unexpected kernel promotion");
   const code=entry===runtime?"export const fixture=true;":`
    import {appendFileSync,writeSync} from "node:fs";
    export async function runCapturedBuildSourceV1(args) {
     writeSync(4,"ready\\n");
     appendFileSync(process.env.NAMED_FLEET_OBSERVATION,JSON.stringify({
      args:args.slice(1),fallback:process.env.SEMIO_FLEET_RUN_FALLBACK,
      pinned:Boolean(process.env.SEMIO_SEALED_PARTITION_PIN)
     })+"\\n");
     process.exitCode=23;
    }`;
   const store=sealedEntryOfV1(root,entry,testPolicyV1),{text,digest}=writeFixtureManifestV1(store,root,entry,[{path:entry,content:code}]);
   const loader=sealedHashV1(fixtureLoaderV1),now=Date.now();
   const pointer={version:1 as const,entry,digest,loader,promotedAtMs:now,bytes:Buffer.byteLength(text),files:1,previous:[]};
   writeSealedFileV1(store.snapshot(digest),text);
   writeSealedFileV1(store.loader(loader),fixtureLoaderV1);
   writeSealedFileV1(store.receipt(digest),JSON.stringify({version:2,entry,digest,loader,createdAtMs:now,capturedAtMs:now,
    changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},
    tree:{files:[],directories:[],listings:[],absent:[]}}));
   writeSealedFileV1(store.pointer,JSON.stringify(pointer));
   return{status:"promoted",pointer};
  },
 };
 try{
  await startImplementationV1(root,["repo",...args],environment,options);
  expect(process.exitCode).toBe(23);expect(calls).toEqual([door,runtime]);
  const launches=()=>readFileSync(observed,"utf8").trim().split("\n").map(line=>JSON.parse(line));
  expect(launches()).toEqual([{args:["repo",...args],fallback:"off",pinned:true}]);
  expect(environment.SEMIO_FLEET_RUN_FALLBACK).toBe("on");
  const doorPointer=readSealedPointerV1(sealedEntryOfV1(root,door,testPolicyV1))!;
  const runtimePointer=readSealedPointerV1(sealedEntryOfV1(root,runtime,testPolicyV1))!;
  const group=partitionGroupV1(doorPointer,[runtimePointer]),admission=acquirePartitionGroupV1(root,door,[runtime],group,testPolicyV1);
  try{
   const{ownedPinEnvironmentV1}=await import("../../🪪️pin-scope/🟦️.ts"),inherited=ownedPinEnvironmentV1({...environment,SEMIO_SEALED_PARTITION_PIN:admission.token,SEMIO_SEALED_PARTITION_DIGEST:partitionGroupDigestV1(group),SEMIO_SEALED_DOOR_DIGEST:doorPointer.digest,SEMIO_SEALED_PARTITION_ROOT:root});
   calls.length=0;
   await startImplementationV1(root,["repo",...args.slice(0,-1),"--on=any"],inherited,options);
   expect(process.exitCode).toBe(1);expect(calls).toEqual([]);expect(launches()).toHaveLength(1);
  }finally{releasePartitionPinV1(root,admission.token,testPolicyV1);}
 }finally{process.exitCode=exit??0;}
},30_000);

test("the recovery commands of a worker run from the last complete state when the live tree cannot be promoted, and without any state they refuse without promoting",async()=>{
 const {startImplementationV1,trampolineKernelEntriesV1,diagnosticStoredOnlyV1}=await import("../../🚦️trampoline/🟦️.ts");
 const {join}=await import("node:path"),root=await fresh(),exit=process.exitCode;
 const door=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../🚪️entry/🟦️.ts",import.meta.url)));
 const recovery=[["tools","setup"],["tools","verify"],["doctor"]],other=[["tools","exec"],["build"],["test-file","a.ts"]];
 for(const words of recovery)expect(diagnosticStoredOnlyV1(["repo",...words],"sealed")).toBe(true);
 for(const words of other)expect(diagnosticStoredOnlyV1(["repo",...words],"sealed")).toBe(false);
 for(const words of recovery)expect(diagnosticStoredOnlyV1(["repo",...words],"sealed",{SEMIO_READY_STAGE:"1"})).toBe(false);
 const args=["--language=en","tools","setup"],kernels=trampolineKernelEntriesV1(args,{}),entries=[door,...kernels];
 const observed=join(root,"launch.jsonl"),calls:string[]=[];
 const environment={...own,SEMIO_REPO_SEAL:"sealed",NAMED_FLEET_OBSERVATION:observed};
 const primed:import("../../🚦️trampoline/🟦️.ts").TrampolineOptionsV1={
  policy:testPolicyV1,promotionCapacity:(env,_say,signal,work)=>work(env,signal??new AbortController().signal),
  promote:async(_root,entry)=>{
   calls.push(entry);
   if(!entries.includes(entry))throw Error("unexpected kernel promotion");
   const code=entry!==door?"export const fixture=true;":`
    import {appendFileSync,writeSync} from "node:fs";
    export async function runCapturedBuildSourceV1(args) {
     writeSync(4,"ready\\n");
     appendFileSync(process.env.NAMED_FLEET_OBSERVATION,JSON.stringify({
      args:args.slice(1),fallback:process.env.SEMIO_FLEET_RUN_FALLBACK,
      pinned:Boolean(process.env.SEMIO_SEALED_PARTITION_PIN)
     })+"\\n");
     process.exitCode=23;
    }`;
   const store=sealedEntryOfV1(root,entry,testPolicyV1),{text,digest}=writeFixtureManifestV1(store,root,entry,[{path:entry,content:code}]);
   const loader=sealedHashV1(fixtureLoaderV1),now=Date.now();
   const pointer={version:1 as const,entry,digest,loader,promotedAtMs:now,bytes:Buffer.byteLength(text),files:1,previous:[]};
   writeSealedFileV1(store.snapshot(digest),text);
   writeSealedFileV1(store.loader(loader),fixtureLoaderV1);
   writeSealedFileV1(store.receipt(digest),JSON.stringify({version:2,entry,digest,loader,createdAtMs:now,capturedAtMs:now,
    changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},
    tree:{files:[],directories:[],listings:[],absent:[]}}));
   writeSealedFileV1(store.pointer,JSON.stringify(pointer));
   return{status:"promoted",pointer};
  },
 };
 const broken:import("../../🚦️trampoline/🟦️.ts").TrampolineOptionsV1={...primed,promote:async(_root,entry)=>{calls.push(entry);throw Error("the live tree cannot be promoted");}};
 try{
  await startImplementationV1(root,["repo",...args],environment,{...broken,promote:async()=>{throw Error("the live tree cannot be promoted");}});
  expect(process.exitCode).toBe(75);expect(calls).toEqual([]);process.exitCode=0;
  await startImplementationV1(root,["repo","build"],environment,primed);
  const first=calls.length;expect(first).toBeGreaterThan(0);
  const launches=()=>readFileSync(observed,"utf8").trim().split("\n").map(line=>JSON.parse(line));
  expect(launches()).toHaveLength(1);
  calls.length=0;process.exitCode=0;
  await startImplementationV1(root,["repo",...args],environment,broken);
  expect(calls).toEqual([]);expect(process.exitCode).toBe(23);expect(launches()).toHaveLength(2);
 }finally{process.exitCode=exit??0;}
},30_000);

test("a store the old format left is never read: the loader refuses its text, the start withdraws the pointers, promotes the new format once and runs",async()=>{
 const {startImplementationV1,trampolineKernelEntriesV1}=await import("../../🚦️trampoline/🟦️.ts");
 const {join}=await import("node:path"),root=await fresh(),exit=process.exitCode;
 const door=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../🚪️entry/🟦️.ts",import.meta.url)));
 const args=["--language=en","build"],kernels=trampolineKernelEntriesV1(args,{}),entries=[door,...kernels];
 const observed=join(root,"launch.jsonl"),calls:string[]=[];
 const environment={...own,SEMIO_REPO_SEAL:"sealed",NAMED_FLEET_OBSERVATION:observed};
 const primed:import("../../🚦️trampoline/🟦️.ts").TrampolineOptionsV1={
  policy:testPolicyV1,promotionCapacity:(env,_say,signal,work)=>work(env,signal??new AbortController().signal),
  promote:async(_root,entry)=>{
   calls.push(entry);
   if(!entries.includes(entry))throw Error("unexpected kernel promotion");
   const code=entry!==door?"export const fixture=true;":`
    import {appendFileSync,writeSync} from "node:fs";
    export async function runCapturedBuildSourceV1(args) {
     writeSync(4,"ready\\n");
     appendFileSync(process.env.NAMED_FLEET_OBSERVATION,JSON.stringify({
      args:args.slice(1),fallback:process.env.SEMIO_FLEET_RUN_FALLBACK,
      pinned:Boolean(process.env.SEMIO_SEALED_PARTITION_PIN)
     })+"\\n");
     process.exitCode=23;
    }`;
   const store=sealedEntryOfV1(root,entry,testPolicyV1),old=calls.filter(name=>name===entry).length===1,made=old?undefined:writeFixtureManifestV1(store,root,entry,[{path:entry,content:code}]),text=made?.text??JSON.stringify({version:1,root,entry,files:[{path:entry,sha256:sealedHashV1(code),base64:Buffer.from(code).toString("base64"),imports:{}}]}),digest=made?.digest??sealedHashV1(text);
   const loader=sealedHashV1(fixtureLoaderV1),now=Date.now();
   const pointer={version:1 as const,entry,digest,loader,promotedAtMs:now,bytes:Buffer.byteLength(text),files:1,previous:[]};
   writeSealedFileV1(store.snapshot(digest),text);
   writeSealedFileV1(store.loader(loader),fixtureLoaderV1);
   writeSealedFileV1(store.receipt(digest),JSON.stringify({version:2,entry,digest,loader,createdAtMs:now,capturedAtMs:now,
    changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},
    tree:{files:[],directories:[],listings:[],absent:[]}}));
   writeSealedFileV1(store.pointer,JSON.stringify(pointer));
   return{status:"promoted",pointer};
  },
 };
 try{
  await startImplementationV1(root,["repo",...args],environment,primed);
  expect(process.exitCode).toBe(23);
  const doorStore=sealedEntryOfV1(root,door,testPolicyV1),pointer=readSealedPointerV1(doorStore)!;
  expect(calls.filter(entry=>entry===door)).toHaveLength(2);
  const manifest=JSON.parse(readFileSync(doorStore.snapshot(pointer.digest),"utf8")) as{files:{base64?:string;size?:number}[]};
  expect(manifest.files.every(row=>row.base64===undefined&&typeof row.size==="number")).toBe(true);
  expect(readFileSync(observed,"utf8").trim().split("\n")).toHaveLength(1);
 }finally{process.exitCode=exit??0;}
},60_000);



test("a current command never adopts the stale partition pin of the process that started it: it promotes first, an ordinary command still keeps the strict inherited admission",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),root=await fresh(),exit=process.exitCode,demands:unknown[]=[],{ownedPinEnvironmentV1}=await import("../../🪪️pin-scope/🟦️.ts"),pinned=ownedPinEnvironmentV1({...own,SEMIO_REPO_SEAL:"sealed",SEMIO_SEALED_PARTITION_PIN:"pin-of-a-stale-parent",SEMIO_SEALED_PARTITION_ROOT:root,SEMIO_SEALED_PARTITION_DIGEST:"a".repeat(64),SEMIO_SEALED_DOOR_DIGEST:"b".repeat(64)});
 try{
  const seen:Record<string,string|undefined>[]=[],promotionCapacity:import("../../🚦️trampoline/🟦️.ts").TrampolineOptionsV1["promotionCapacity"]=(env,_say,signal,work)=>work(env,signal??new AbortController().signal);
  await startImplementationV1(root,["repo","run","repo-mcp:install"],{...pinned},{promotionCapacity,promote:async(_root,_entry,environment,_write,_stage,_generation,demand)=>{demands.push(demand?.current);seen.push({...environment});return{status:"busy",pointer:{digest:"a".repeat(64)}};}});
  expect(process.exitCode).toBe(75);expect(demands.length).toBeGreaterThan(0);expect(demands.every(value=>value===true)).toBe(true);
  for(const environment of seen)for(const name of["SEMIO_SEALED_PARTITION_PIN","SEMIO_SEALED_PARTITION_ROOT","SEMIO_SEALED_PARTITION_DIGEST","SEMIO_SEALED_DOOR_DIGEST"])expect(environment[name],name).toBeUndefined();
  process.exitCode=0;demands.length=0;
  await startImplementationV1(root,["repo","run","os-hub-ts:two-client-e2e"],{...pinned},{promotionCapacity,promote:async(_root,_entry,_environment,_write,_stage,_generation,demand)=>{demands.push(demand?.current);return{status:"promoted",pointer:{digest:"a".repeat(64)}};}});
  expect(process.exitCode).toBe(1);expect(demands).toEqual([]);
 }finally{process.exitCode=exit??0;}
});

test("a signal cancels the promotion a current command waits for: nothing runs and the exit code is 130",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),root=await fresh(),exit=process.exitCode;let calls=0;
 const prior=new Set(process.listeners("SIGINT"));
 try{
  const started=startImplementationV1(root,["repo","run","repo-mcp:install"],{...own,SEMIO_REPO_SEAL:"sealed"},{promote:(_root,_entry,_environment,_write,_stage,_generation,demand)=>new Promise((_accept,reject)=>{
   calls++;demand!.signal.addEventListener("abort",()=>reject(new Error("aborted")));
   if(calls!==1)return;
   const attached=process.listeners("SIGINT").filter(listener=>!prior.has(listener));
   if(attached.length!==1){reject(new Error("expected one promotion signal listener"));return;}
   setTimeout(()=>attached[0]!("SIGINT"),50);
  })});
  await started;
  expect(process.exitCode).toBe(130);expect(calls).toBe(1);
 }finally{process.exitCode=exit??0;}
});

test("a current command whose live tree cannot be promoted adopts a published green generation on the newest sound snapshot when it asked to, and refuses (exit 75) in every other case",async()=>{
 const root=await fresh();
 await promote(root);setFixtureTreeV1(root,"B");
 const install=["run","repo-mcp:install"],sealed={...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTER:"broken"};
 const refused=await run(root,install,sealed);
 expect(refused.code).toBe(75);expect(refused.out).toBe("");expect(refused.err).toContain("none could be promoted");
 for(const source of["green","heal"]){
  const adopting=await run(root,install,{...sealed,SEMIO_REPO_INSTALL_SOURCE:source});
  expect(adopting,source).toMatchObject({code:0,out:"DOOR A run,repo-mcp:install\n"});
  expect(adopting.err).toContain("adopt a published green generation and compiles nothing");expect(adopting.err).toContain("veröffentlichte grüne Generation");
 }
 for(const source of["live","adopt",""])expect((await run(root,install,{...sealed,SEMIO_REPO_INSTALL_SOURCE:source})).code,source).toBe(75);
 const cold=await fresh();setFixtureTreeV1(cold,"B");
 expect((await run(cold,install,{...sealed,SEMIO_REPO_INSTALL_SOURCE:"green"})).code,"without a sound snapshot nothing can run").toBe(75);
},120_000);

test("a readiness stage command runs the newest settled tree: it promotes a drifted tree that was quiet for the stage window before it runs, runs the previous snapshot while the tree still moves, and falls back to the previous snapshot with a notice in both languages (never a refusal) when the fresh tree does not promote; an ordinary command keeps the explicit rule",async()=>{
 const root=await fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),stage=policyData.promotion.stage,base={...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTION:"explicit",FIXTURE_SETTLE:"600000"},marked={...base,[stage.environment]:stage.value};
 expect(await run(root,["dependencies","sync"],base)).toMatchObject({code:0,out:"DOOR A dependencies,sync\n"});
 setFixtureTreeV1(root,"B");
 const ordinary=await run(root,["dependencies","sync"],base);
 expect(ordinary,"an ordinary command keeps the snapshot of a fresh drift").toMatchObject({code:0,out:"DOOR A dependencies,sync\n"});expect(ordinary.err).not.toContain("Promoted the sealed snapshot");
 const reused=await run(root,["dependencies","sync"],{...marked,FIXTURE_STAGE_SETTLE:"1"});
 expect(reused,"a snapshot younger than the reuse window is shared by the stages of one round").toMatchObject({code:0,out:"DOOR A dependencies,sync\n"});expect(reused.err).not.toContain("Promoted the sealed snapshot");
 backdateV1(root,policyData.promotion.stage.reuseMilliseconds/60_000+1);
 const moving=await run(root,["dependencies","sync"],{...marked,FIXTURE_STAGE_SETTLE:"600000"});
 expect(moving,"the tree changed inside the stage window").toMatchObject({code:0,out:"DOOR A dependencies,sync\n"});expect(moving.err).not.toContain("Promoted the sealed snapshot");
 await new Promise(accept=>setTimeout(accept,50));
 backdateV1(root,policyData.promotion.stage.reuseMilliseconds/60_000+1);
 const settled=await run(root,["dependencies","sync"],{...marked,FIXTURE_STAGE_SETTLE:"1"});
 expect(settled,"quiet for the stage window: promoted synchronously before the stage runs").toMatchObject({code:0,out:"DOOR B dependencies,sync\n"});expect(settled.err).toContain("Promoted the sealed snapshot");
 setFixtureTreeV1(root,"C");await new Promise(accept=>setTimeout(accept,50));backdateV1(root,policyData.promotion.stage.reuseMilliseconds/60_000+1);
 const failing=await run(root,["tools","setup","all"],{...marked,FIXTURE_STAGE_SETTLE:"1",FIXTURE_PROMOTER:"broken"});
 expect(failing,"a tree that does not promote runs the previous snapshot, no refusal").toMatchObject({code:0,out:"DOOR B tools,setup,all\n"});
 expect(failing.err).toContain("readiness stage tools setup all could not promote the tree");expect(failing.err).toContain("Die Bereitschaftsstufe tools setup all konnte den Baum nicht befördern");expect(failing.err).toContain("source-in-flux");
 expect(readSealedPointerV1(entry)).toBeDefined();
},300_000);

test("a readiness stage whose promotion is starved runs the previous group or ends with exit 75 and a notice in both languages: it asks the door once and never promotes the kernels again, and a group that lacks kernels of the command is never run (no internal error of exit 1, no 'No coherent authenticated partition group') (without the per-host spread, which would postpone the promotion of a just-made fixture by the offset of the host name that runs the test)",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),fs=await import("node:fs"),root=await fresh(),exit=process.exitCode,calls:string[]=[],stage=policyData.promotion.stage,written:string[]=[],write=process.stderr.write.bind(process.stderr);
 const door=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../🚪️entry/🟦️.ts",import.meta.url))),store=sealedEntryOfV1(root,door);fs.mkdirSync(store.directory,{recursive:true});
 fs.writeFileSync(store.pointer,JSON.stringify({version:1,entry:door,digest:"a".repeat(64),loader:"b".repeat(64),bytes:1,files:1,promotedAtMs:Date.now()-5*3_600_000,previous:[]}));
 process.stderr.write=((text:string)=>{written.push(String(text));return true;}) as never;
 try{
  await startImplementationV1(root,["repo","cache","verify"],{...own,SEMIO_REPO_SEAL:"sealed",[stage.environment]:stage.value},{promote:async(_root,entry)=>{calls.push(entry);throw Error("The tooling reservation is gone and cannot grow to the publication size.");},promotionCapacity:(environment,_say,signal,work)=>work(environment,signal??new AbortController().signal),policy:{...policyData,promotion:{...policyData.promotion,spreadMilliseconds:0}} as never});
 }finally{process.stderr.write=write;}
 const text=written.join("");
 try{
  expect(process.exitCode).toBe(75);expect(calls.length,"the door only, no second promotion of the kernels").toBe(1);
  expect(text).toContain("readiness stage repo cache verify could not promote the tree");expect(text).toContain("cannot run: no sealed group covers its kernels");expect(text).toContain("kann nicht laufen: keine versiegelte Gruppe deckt seine Kerne ab");
  expect(text).not.toContain("No coherent authenticated partition group");
 }finally{process.exitCode=exit??0;}
});

test("a command of a bootstrap stage whose promotion failed and whose store holds no group ends with exit 75 and a notice in both languages that names the unusable members (no internal error of exit 1) (without the per-host spread, which would postpone the promotion of a just-made fixture by the offset of the host name that runs the test)",async()=>{
 const {startImplementationV1}=await import("../../🚦️trampoline/🟦️.ts"),fs=await import("node:fs"),root=await fresh(),exit=process.exitCode,calls:string[]=[],stage=policyData.promotion.stage,written:string[]=[],write=process.stderr.write.bind(process.stderr);
 const door=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../🚪️entry/🟦️.ts",import.meta.url))),store=sealedEntryOfV1(root,door);fs.mkdirSync(store.directory,{recursive:true});
 fs.writeFileSync(store.pointer,JSON.stringify({version:1,entry:door,digest:"a".repeat(64),loader:"b".repeat(64),bytes:1,files:1,promotedAtMs:Date.now()-5*3_600_000,previous:[]}));
 process.stderr.write=((text:string)=>{written.push(String(text));return true;}) as never;
 try{
  await startImplementationV1(root,["repo","cache","verify"],{...own,SEMIO_REPO_SEAL:"sealed"},{promote:async(_root,entry)=>{calls.push(entry);throw Error("The tooling reservation is gone and cannot grow to the publication size.");},promotionCapacity:(environment,_say,signal,work)=>work(environment,signal??new AbortController().signal),policy:{...policyData,promotion:{...policyData.promotion,spreadMilliseconds:0}} as never});
 }finally{process.stderr.write=write;}
 const text=written.join("");
 try{
  expect(process.exitCode).toBe(75);expect(calls.length).toBeGreaterThan(1);
  expect(text).toContain("cannot run: no sealed group covers its kernels");expect(text).toContain("kann nicht laufen: keine versiegelte Gruppe deckt seine Kerne ab");
  expect(text).toContain("No sealed partition group of the door");expect(text).toContain("Keine versiegelte Partitionsgruppe der Tür");expect(text).not.toContain("No coherent authenticated partition group");
 }finally{process.exitCode=exit??0;}
});


test("a captured source never runs the previous lane implementation",async()=>{
 const root=await fresh(),receipt=root+".receipt.json",env={...own,SEMIO_REPO_SEAL:"sealed",FIXTURE_PROMOTION:"explicit",FIXTURE_SETTLE:"600000"};
 writeFileSync(receipt,JSON.stringify({version:1,mode:"root",digest:"sha256:"+"a".repeat(64),liveRoot:root+"/..",snapshotRoot:root}));
 try {
  expect(await run(root,["x"],env)).toMatchObject({code:0,out:"DOOR A x\n"});
  setFixtureTreeV1(root,"B");
  expect(await run(root,["x"],{...env,FIXTURE_PROMOTER:"broken"})).toMatchObject({code:75,out:""});
  expect(await run(root,["x"],env)).toMatchObject({code:0,out:"DOOR B x\n"});
 } finally { rmSync(receipt,{force:true}); }
},120_000);

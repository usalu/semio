import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{sealedEntryOfV1,sealedHashV1,sealedPolicyV1}from"../../🟦️.ts";
import{formatSealedStatusV1,lastRecordLineV1,readSealedStatusV1,sealedStatusViewV1,type SealedStatusFactsV1}from"../🟦️.ts";
import{readHostCapacityPolicyV1,type HostSampleV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from"../../../🔣️policy.json"with{type:"json"};
import{runCapacityCommandV1}from"../../../🌡️host-capacity/⌨️command/🟦️.ts";
import vector from"./🔣️.json";
import schema from"../🧬️schema/🔣️.json";
import{verifiedSealedBlockedLocationV1}from"../blocked.ts";

/** 📊️ Contract: the promotion state of the sealed store is decided from fixed facts exactly as the independent Python model decides it, in both languages; the reader finds the sealed snapshot, the last typed attempt and the drifted files from a fixture store without walking a tree.
 * @see ../🟦️.ts */
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("every vector decides the view and the lines of both languages as stored",()=>{
 for(const item of vector.cases){
  const facts=item.facts as unknown as SealedStatusFactsV1,view=sealedStatusViewV1(facts);
  expect(JSON.parse(JSON.stringify(view)),item.name).toEqual(item.expect.view);
  expect(formatSealedStatusV1("en",view,item.nowMs),item.name).toEqual(item.expect.en);
  expect(formatSealedStatusV1("de",view,item.nowMs),item.name).toEqual(item.expect.de);
 }
});

test("the independent Python model gives the stored answer for every vector",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"../🧬️schema/🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as Record<string,unknown>;
 for(const item of vector.cases)expect(model[item.name],item.name).toEqual(item.expect);
});

test("at most the example limit of paths is shown and the rest is counted, the door outranks a newer kernel and an unknown reason keeps its name",()=>{
 const many=vector.cases.find(item=>item.name==="more-than-ten-differ")!,view=sealedStatusViewV1(many.facts as unknown as SealedStatusFactsV1);
 expect(view.drift.count).toBe(14);expect(view.drift.examples.length).toBe(schema.definitions.Policy.const.exampleLimit);
 const doored=sealedStatusViewV1({pointers:[{entry:"door",digest:"1".repeat(64),files:1,promotedAtMs:10,door:true},{entry:"kernel",digest:"2".repeat(64),files:1,promotedAtMs:99,door:false}],attempt:null,changed:[]});
 expect(doored.sealed!.digest).toBe("1".repeat(64));
 const unknown=vector.cases.find(item=>item.name==="unknown-reason-keeps-its-name")!;
 expect(formatSealedStatusV1("en",sealedStatusViewV1(unknown.facts as unknown as SealedStatusFactsV1),unknown.nowMs)[1]).toContain("future-reason: future-reason");
});

test("the reader of a fixture store names the sealed snapshot, the last attempt and the files that differ, and hashes only a file whose stamp changed",()=>{
 const workspace=mkdtempSync(join(tmpdir(),"sealed-status-"));roots.push(workspace);
 const policy={...sealedPolicyV1,stampedFiles:[]} as typeof sealedPolicyV1,entryName="tool/door.ts",entry=sealedEntryOfV1(workspace,entryName,policy),digest="a".repeat(64),loader="b".repeat(64);
 mkdirSync(join(workspace,"tool"),{recursive:true});mkdirSync(entry.directory,{recursive:true});
 writeFileSync(join(workspace,"tool","edited.ts"),"edited");writeFileSync(join(workspace,"tool","touched.ts"),"same");
 const rows=[["tool/edited.ts",sealedHashV1("original"),"0"],["tool/touched.ts",sealedHashV1("same"),"0"],["tool/gone.ts",sealedHashV1("gone"),"0"]];
 writeFileSync(entry.pointer,JSON.stringify({version:1,entry:entryName,digest,loader,bytes:10,files:3,promotedAtMs:1000,previous:[]}));
 writeFileSync(entry.receipt(digest),JSON.stringify({version:2,entry:entryName,digest,loader,createdAtMs:1000,changes:{previous:null,added:0,removed:0,changed:0,paths:[]},validation:{syntaxFiles:0,syntaxMilliseconds:0,loadMilliseconds:null},tree:{files:rows,directories:[],listings:[],absent:[]}}));
 writeFileSync(join(entry.directory,schema.definitions.Policy.const.verificationFile),JSON.stringify({atMs:1,digest:"c".repeat(64),verdict:"commit",reason:"green",tested:null,entries:[]})+"\n"+JSON.stringify({atMs:2000,digest:"d".repeat(64),verdict:"rollback",reason:"moved",tested:null,entries:[]})+"\n");
 const view=readSealedStatusV1(workspace,policy,{});
 expect(view.sealed).toEqual({digest,files:3,promotedAtMs:1000});
 expect(view.attempt).toEqual({atMs:2000,outcome:"not-promoted",reason:"moved",digest:"d".repeat(64)});
 expect(view.drift.count).toBe(2);expect(view.drift.examples).toEqual(["tool/edited.ts","tool/gone.ts"]);
 expect(readSealedStatusV1(mkdtempSync(join(tmpdir(),"sealed-status-empty-")),policy,{})).toEqual({sealed:null,attempt:null,drift:{count:0,examples:[]}});
});

test("the last line of a record is read from its tail, a cut first line is dropped and a missing file answers nothing",()=>{
 const directory=mkdtempSync(join(tmpdir(),"sealed-record-"));roots.push(directory);const path=join(directory,"r.jsonl");
 writeFileSync(path,"x".repeat(100)+"\n{\"a\":1}\n{\"a\":2}\n");
 expect(lastRecordLineV1(path,20)).toBe("{\"a\":2}");expect(lastRecordLineV1(path)).toBe("{\"a\":2}");expect(lastRecordLineV1(join(directory,"none"))).toBeUndefined();
});

test("`repo capacity status` prints the sealed snapshot, the last attempt and the differing files after the host lines, and carries them in its JSON; without a workspace it prints nothing of them",async()=>{
 const workspace=mkdtempSync(join(tmpdir(),"sealed-status-cmd-"));roots.push(workspace);
 const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,sampleMaximumAgeMilliseconds:0}}),sealed={...sealedPolicyV1,stampedFiles:[]} as typeof sealedPolicyV1;
 const entryName="tool/door.ts",entry=sealedEntryOfV1(workspace,entryName,sealed),digest="a".repeat(64);
 mkdirSync(join(workspace,"tool"),{recursive:true});mkdirSync(entry.directory,{recursive:true});writeFileSync(join(workspace,"tool","edited.ts"),"edited");
 writeFileSync(entry.pointer,JSON.stringify({version:1,entry:entryName,digest,loader:"b".repeat(64),bytes:10,files:1,promotedAtMs:Date.now()-5000,previous:[]}));
 writeFileSync(entry.receipt(digest),JSON.stringify({version:2,entry:entryName,digest,loader:"b".repeat(64),createdAtMs:1,changes:{previous:null,added:0,removed:0,changed:0,paths:[]},validation:{syntaxFiles:0,syntaxMilliseconds:0,loadMilliseconds:null},tree:{files:[["tool/edited.ts",sealedHashV1("original"),"0"]],directories:[],listings:[],absent:["bun.lock","bun.lockb"]}}));
 writeFileSync(join(entry.directory,schema.definitions.Policy.const.verificationFile),JSON.stringify({atMs:Date.now()-1000,digest:"c".repeat(64),verdict:"rollback",reason:"moved",tested:null,entries:[]})+"\n");
 const directory=mkdtempSync(join(tmpdir(),"sealed-status-cap-"));roots.push(directory);
 const host:HostSampleV1={version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:9000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:1000,attachedImages:null};
 const run=async(args:string[],language:string,root:string|null)=>{const lines:string[]=[];expect(await runCapacityCommandV1(args,{environment:{LANG:language},write:line=>{lines.push(line);},workspace:root,directory,killJournalDirectory:join(directory,"kills"),policy,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0})})).toBe(0);return lines;};
 const english=await run(["status"],"en_US.UTF-8",workspace),german=await run(["status"],"de_DE.UTF-8",workspace);
 expect(english.some(line=>line.startsWith("Sealed snapshot aaaaaaaaaaaa (1 files)"))).toBe(true);
 expect(english.some(line=>line.includes("not promoted (moved:"))).toBe(true);
 expect(english).toContain("Live files that differ from the sealed tree: 1.");expect(english).toContain("  tool/edited.ts");
 expect(german.some(line=>line.startsWith("Versiegelter Schnappschuss aaaaaaaaaaaa"))).toBe(true);expect(german).toContain("  tool/edited.ts");
 const json=JSON.parse((await run(["status","--json"],"en_US.UTF-8",workspace)).join("\n")) as {sealed:{drift:{count:number};attempt:{reason:string}}};
 expect(json.sealed.drift.count).toBe(1);expect(json.sealed.attempt.reason).toBe("moved");
 expect((await run(["status"],"en_US.UTF-8",null)).some(line=>line.includes("Sealed snapshot")||line.includes("sealed tree"))).toBe(false);
});

test("a verified blocked location survives a staged-door rollback and disappears when its retained kernel pointer advances",()=>{
 const workspace=mkdtempSync(join(tmpdir(),"sealed-status-location-"));roots.push(workspace);
 const fixture=vector.cases.find(item=>item.name==="blocked-location-staged-door")!;
 for(const {entry:name,digest,files,promotedAtMs} of fixture.facts.pointers){
  const entry=sealedEntryOfV1(workspace,name);
  mkdirSync(entry.directory,{recursive:true});
  writeFileSync(entry.pointer,JSON.stringify({version:1,entry:name,digest,loader:"d".repeat(64),bytes:10,files,promotedAtMs,previous:[]}));
 }
 const attempt=fixture.facts.attempt!,door=sealedEntryOfV1(workspace,"tool/door.ts"),kernel=sealedEntryOfV1(workspace,"tool/kernel.ts");
 writeFileSync(join(door.directory,schema.definitions.Policy.const.verificationFile),JSON.stringify({...attempt,tested:{command:["credential-placeholder"]}})+"\n");
 const current=readSealedStatusV1(workspace,sealedPolicyV1,{});
 expect(JSON.parse(JSON.stringify(current))).toEqual(fixture.expect.view);
 expect(JSON.stringify(current)).not.toContain("credential-placeholder");
 writeFileSync(kernel.pointer,JSON.stringify({version:1,entry:kernel.entry,digest:"f".repeat(64),loader:"d".repeat(64),bytes:10,files:2,promotedAtMs:4000,previous:[]}));
 expect(readSealedStatusV1(workspace,sealedPolicyV1,{}).attempt?.blockedLocation).toBeUndefined();
});

test("only a physical checkout location is projected from the selected diagnostic rows",()=>{
 const workspace=mkdtempSync(join(tmpdir(),"sealed-verified-location-"));roots.push(workspace);
 mkdirSync(join(workspace,"tool"));writeFileSync(join(workspace,"tool/diagnostic.ts"),"source");
 const rows=[
  {path:"tool/../secret.ts",line:1,column:10,message:"foreign diagnostic"},
  {path:"tool/absent.ts",line:2,column:1,message:"unavailable source"},
  {path:"tool/diagnostic.ts",line:5,column:9,message:"credential-placeholder",detail:"unpublished details"},
 ];
 expect(verifiedSealedBlockedLocationV1(workspace,rows)).toEqual({path:"tool/diagnostic.ts",line:5,column:9});
 expect(verifiedSealedBlockedLocationV1(workspace,rows.slice(0,2))).toBeUndefined();
});

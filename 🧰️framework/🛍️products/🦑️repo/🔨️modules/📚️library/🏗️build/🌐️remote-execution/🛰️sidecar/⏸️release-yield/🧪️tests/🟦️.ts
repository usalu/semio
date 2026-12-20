import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import hostSchema from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json"with{type:"json"};
import{readyDecideV1,readyRefreshV1,readyYieldLineV1,READY_POLICY_V1 as READY,type ReadyDecisionInputV1}from"../../🚦️ready/🟦️.ts";
import{ownerPoolTargetV1}from"../../🏊️pool/🟦️.ts";
import{sweepSpoolsV1}from"../../📮️spool/🟦️.ts";
import{readSpoolRegistryV1,registerSpoolV1,spoolRegistryDirectoryV1}from"../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📮️registry/🟦️.ts";
import releaseCommands from "./release-commands.json" with {type:"json"};
import{RELEASE_YIELD_POLICY_V1 as P,forgetReleaseBuildReadingV1,releaseBuildRunningV1,yieldsToReleaseBuildV1}from"../🟦️.ts";

/** ⏸️ Contract: background automation (the refresh of a ready worker, the warm-ups of the owner pool, the upload of spooled units) yields while a release build runs on the machine, by the one priority table of the capacity gate; first runs and everything else stay as they are.
 * @see ../🟦️.ts */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const order=hostSchema.definitions.Protocol.const.priorityOrder as Record<string,number>;
const rows:string[][]=[[],["/usr/bin/ps -A -o args="],["cargo build --release"],["/Users/x/.cargo/bin/cargo build -p semio-core --release --locked"],["cargo test --release -p a"],["cargo build"],["cargo build --releases"],["repo release"],["/Users/x/.local/bin/repo release --dry-run"],["repo run app:build"],["bun test releasenotes.ts"],["vim cargo build --release.md"],["cargo.exe install --release foo"],["C:\\tools\\cargo.exe build --release"],["x","y cargo b --release","z"]];
const oracle=(automation:string,build:string,commandRows:readonly (readonly string[])[]=rows)=>{
 const dir=mkdtempSync(join(tmpdir(),"release-yield-"));
 try{
  const file=(name:string,value:unknown)=>{const path=join(dir,name);writeFileSync(path,JSON.stringify(value));return path;};
  const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),file("p.json",P),file("t.json",order),file("c.json",commandRows),file("k.json",[automation,build])],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as boolean[];
 }finally{rmSync(dir,{recursive:true,force:true});}
};

test("a release build is a build of a higher class than the automation in the shared priority table, and the lines it names equal an independent Python judgment",()=>{
 expect(order[P.releaseBuildClass]).toBeLessThan(order[P.automationClass]!);
 const expected=oracle(P.automationClass,P.releaseBuildClass);
 rows.forEach((row,index)=>expect(yieldsToReleaseBuildV1(row),JSON.stringify(row)).toBe(expected[index]!));
 expect(expected.filter(Boolean).length).toBe(7);expect(expected.some(value=>!value)).toBe(true);
});

test("foreground release flags before and after the command reach background yield",()=>{
 const commands=releaseCommands.map(row=>[row.command]),expected=oracle(P.automationClass,P.releaseBuildClass,commands);
 for(const [index,row] of releaseCommands.entries()){
  expect(yieldsToReleaseBuildV1(commands[index]!),row.command).toBe(row.yield);
  expect(expected[index],row.command).toBe(row.yield);
 }
});

test("the table decides: automation never yields to a class served after it, nor to its own class",()=>{
 expect(yieldsToReleaseBuildV1(["cargo build --release"],name=>({[P.releaseBuildClass]:3,[P.automationClass]:1}[name]!))).toBe(false);
 expect(yieldsToReleaseBuildV1(["cargo build --release"],()=>2)).toBe(false);
 expect(yieldsToReleaseBuildV1(["cargo build --release"],name=>name===P.releaseBuildClass?0:2)).toBe(true);
});

test("the process list is read once per maximum age and again after it",()=>{
 forgetReleaseBuildReadingV1();
 let reads=0,lines:string[]=["cargo build --release"];
 const list=()=>{reads++;return lines;};
 expect(releaseBuildRunningV1(1000,list)).toBe(true);expect(releaseBuildRunningV1(1000+P.processListMaximumAgeMilliseconds-1,list)).toBe(true);expect(reads).toBe(1);
 lines=[];expect(releaseBuildRunningV1(1000+P.processListMaximumAgeMilliseconds,list)).toBe(false);expect(reads).toBe(2);
 forgetReleaseBuildReadingV1();
});

const input=(extra:Partial<ReadyDecisionInputV1>):ReadyDecisionInputV1=>({server:false,digest:"d",stages:[{name:"a",digest:"1"},{name:"b",digest:"2"}],done:{a:"1",b:"old"},marker:true,repo:true,human:false,lease:"free",inflight:null,memoryOk:true,failure:null,now:1,...extra});

test("the refresh of a ready worker waits as ready while a release build runs and runs again when it ends; a worker without its binary is not held back",()=>{
 expect(readyDecideV1(input({yield:true}))).toEqual({action:"idle",stageIndex:-1,code:null,waitMilliseconds:READY.idlePollMilliseconds});
 expect(readyDecideV1(input({yield:false})).action).toBe("run");expect(readyDecideV1(input({})).action).toBe("run");
 expect(readyDecideV1(input({yield:true,repo:false})).action).toBe("run");
 expect(readyRefreshV1({stages:[{name:"a",digest:"1"}],done:{a:"1"},doneMs:{a:1},now:2,marker:true,repo:true,readyMs:null,failure:null})).toBeNull();
 const line=readyYieldLineV1("native");
 expect(line).toContain("release build");expect(line).toContain("Release-Build");expect(line).toContain("native");expect(line).toContain(" / ");
});

test("the warm-up of the owner pool runs no child while a release build runs and is sized as before otherwise",()=>{
 const sized={children:3,reason:null} as const;let sizings=0;
 const size=()=>{sizings++;return sized;};
 expect(ownerPoolTargetV1(size,true)).toEqual({children:0,reason:"yielding"});expect(sizings).toBe(0);
 expect(ownerPoolTargetV1(size,false)).toBe(sized);expect(sizings).toBe(1);
});

test("the upload sweep leaves every registration alone while a release build runs and judges them as before otherwise",async()=>{
 const cas=mkdtempSync(join(tmpdir(),"release-yield-cas-"));scratch.push(cas);
 const environment={SEMIO_CAS_ROOT:cas},gone=join(cas,"vanished-root");
 registerSpoolV1(gone,environment,"identity");
 const registry=spoolRegistryDirectoryV1(environment);expect(existsSync(registry)).toBe(true);
 const scope={workspace:cas,signal:new AbortController().signal};
 const held=await sweepSpoolsV1(environment,true,scope);
 expect(held).toEqual({roots:0,waiting:0,started:0,skipped:0,forgotten:0});
 expect(readSpoolRegistryV1(environment).length).toBe(1);
 const open=await sweepSpoolsV1(environment,false,scope);
 expect(open.roots).toBe(1);expect(open.forgotten).toBe(1);expect(readSpoolRegistryV1(environment).length).toBe(0);
});

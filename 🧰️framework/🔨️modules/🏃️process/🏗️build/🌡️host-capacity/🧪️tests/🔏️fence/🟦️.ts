import {afterAll,expect,test} from "bun:test";
import {ownProcessIdentityV1} from "../../../../🔖️identity/🟦️.ts";
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import Ajv from "ajv";
import ownerCases from "./lock-owner.json" with {type:"json"};
import * as gate from "../../🎫️gate/🟦️.ts";
import {growHostGrantV1,type HostUpgradeLedgerV1} from "../../🔼️upgrade/🟦️.ts";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,takeHostLockV1,withHostCapacityV1,type HostGrantV1,type HostRequestV1,type HostSampleV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import decisionFixture from "../🧫️fixtures/🔣️.json";

const policy=readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"hcf-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=(available:number):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:65536,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const owner=(directory:string):string|undefined=>{try{return readFileSync(join(directory,"lock","owner"),"utf8");}catch{return undefined;}};
const peer=process.ppid>1?process.ppid:1;
const gone=():number=>{const child=spawnSync(process.execPath,["-e",""]);return child.pid;};
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};
const vanish=(pid:number):void=>{process.kill(pid,"SIGKILL");for(let waited=0;alive(pid)&&waited<5000;waited+=5)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,5);expect(alive(pid),"the holder is gone").toBe(false);};
const orphan=():number=>Number(spawnSync("sh",["-c","sleep 60 >/dev/null 2>&1 & echo $!"],{encoding:"utf8"}).stdout.trim());
const breakAndTake=(directory:string):string=>{const now=Date.now();expect(takeHostLockV1(directory,now,policy,peer),"the peer finds the vanished holder's lock dead and breaks it").toBe(false);expect(takeHostLockV1(directory,now,policy,peer),"then the peer takes the lock").toBe(true);return owner(directory)!;};

test("A holder that stalled past the lock's staleness while a peer broke and took the lock gives back nothing: the peer's lock survives the holder's release",async()=>{
 const directory=fresh(),holder=orphan();let taken:string|undefined;
 const request:HostRequestV1={id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:1000,perJobMegabytes:0,cpuPerJob:1};
 await withHostCapacityV1({directory,policy,request,pid:holder,environment:{LANG:"en_US.UTF-8"},sample:async()=>({host:host(40000),swappedOutMegabytes:0}),control:{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined},write:line=>{if(taken===undefined&&line.includes("admitted")){vanish(holder);taken=breakAndTake(directory);}}},async()=>undefined);
 expect(taken,"the stall happened inside the admission's lock").toBeDefined();
 expect([existsSync(join(directory,"lock")),owner(directory)],"the peer still holds the lock it took").toEqual([true,taken]);
 (gate as unknown as {releaseHostLockV1?:(directory:string,pid:number)=>void}).releaseHostLockV1?.(directory,peer);
});

test("A growth whose holder lost the lock while it stalled writes no grown row under the peer's lock",async()=>{
 const directory=fresh(),holder=gone(),published:HostGrantV1[]=[];let taken:string|undefined;
 const full:HostRequestV1={id:"growfenced1",operation:"run",priority:"batch",minimumJobs:1,preferredJobs:8,fixedMegabytes:1000,perJobMegabytes:1000,cpuPerJob:1};
 const row:HostGrantV1={id:full.id,operation:"run",jobs:1,cpu:1,reservedMegabytes:2000,admittedAtMs:Date.now()-3_600_000,observedMegabytes:500,priority:"interactive",pid:process.pid,startMs:ownProcessIdentityV1().startMs,bootAtMs:1};
 const optional=gate as unknown as {releaseHostLockV1?:(directory:string,pid:number)=>void;holdsHostLockV1?:(directory:string,pid:number)=>boolean};
 const ledger={protocol:schema.definitions.Protocol.const,takeLock:takeHostLockV1,releaseLock:optional.releaseHostLockV1,holdsLock:optional.holdsHostLockV1,readGrants:()=>[row],readWaiters:()=>[],queuePath:(root:string,at:number,id:string)=>join(root,"queue",`${at}-${id}.json`),sample:async()=>host(40000)} as unknown as HostUpgradeLedgerV1;
 const grown=await growHostGrantV1({ledger,directory,policy,full,now:Date.now,pid:holder,language:"en",write:()=>undefined,state:()=>{taken??=breakAndTake(directory);return row;},publish:next=>{published.push(next);},settled:()=>({attempts:1,jobs:8}),settle:()=>undefined});
 expect(taken,"the stall happened inside the growth's lock").toBeDefined();
 expect([grown,published.length],"no growth is decided or written under a lock the holder no longer owns").toEqual([undefined,0]);
 expect(owner(directory),"the peer still holds the lock it took").toBe(taken);
 optional.releaseHostLockV1?.(directory,peer);
});

test("A waiting request publishes its progress to the caller only after it gave the gate lock back, so a slow caller never holds the machine-wide lock",async()=>{
 const directory=fresh(),controller=new AbortController(),seen:(string|undefined)[]=[];
 const request:HostRequestV1={id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:30000,perJobMegabytes:0,cpuPerJob:1};
 const waiting=withHostCapacityV1({directory,policy,request,pid:process.pid,environment:{LANG:"en_US.UTF-8"},sample:async()=>({host:host(2000),swappedOutMegabytes:0}),control:{signal:controller.signal,remainingMilliseconds:()=>null,publish:async()=>{seen.push(owner(directory));controller.abort(Object.assign(Error("stop"),{code:"cancelled"}));},yieldContinuation:async()=>undefined},write:()=>undefined},async()=>undefined);
 await expect(waiting).rejects.toThrow();
 expect(seen.length,"the wait published its progress").toBeGreaterThan(0);
 expect(seen.every(text=>text===undefined||!text.startsWith(process.pid+":")),"no progress was published while this process held the gate lock").toBe(true);
});

test("same pid and millisecond cannot revive an earlier fence or release its successor",()=>{
 const directory=fresh(),at=Date.now();
 expect(gate.takeHostLockV1(directory,at,policy,process.pid)).toBe(true);
 const old=gate.captureHostGrantFenceV1(directory,process.pid),first=owner(directory);
 expect(old.holds()).toBe(true);old.release();
 expect(gate.takeHostLockV1(directory,at,policy,process.pid)).toBe(true);
 const second=owner(directory),current=gate.captureHostGrantFenceV1(directory,process.pid);
 expect(second).not.toBe(first);expect(old.holds()).toBe(false);old.release();
 expect(current.holds()).toBe(true);expect(owner(directory)).toBe(second);current.release();
});

test("lock owner grammar agrees with a separate Python parser and JSON schema",()=>{
 const py=`import json,re,sys
for row in json.load(sys.stdin)["cases"]:
 m=re.fullmatch(r"[0-9]+:[0-9]+:[A-Za-z0-9_-]{22}",row["owner"])
 parts=row["owner"].split(":")
 valid=bool(m) and 0<int(parts[0])<=9007199254740991 and int(parts[1])<=9007199254740991
 print(json.dumps(valid))`;
 const run=spawnSync("python3",["-I","-c",py],{input:JSON.stringify(ownerCases),encoding:"utf8"});expect(run.status).toBe(0);
 const independent=run.stdout.trim().split("\n").map(line=>JSON.parse(line)),validate=new Ajv().compile(schema.definitions.LockOwner);
 for(const [index,row] of ownerCases.cases.entries()){const parsed=gate.parseHostLockOwnerV1(row.owner);expect(Boolean(parsed)).toBe(row.valid);expect(independent[index]).toBe(row.valid);if(parsed)expect(validate(row.owner)).toBe(true);}
});

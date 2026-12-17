/** 🌗️ Contract: a root command that asks for a small reservation first is admitted quiet while a full one waits for memory, holds only the small reservation until a process of it asks to grow, grows in the fair queue to the full reservation, and tells its learner whether it had to grow.
 * @see ../../🟦️.ts `reserveRootCommandCapacityV1` */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,readHostCapacityStatusV1,withHostCapacityV1,type HostRunV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import decisionFixture from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import {reserveRootCommandCapacityV1,upgradeBuildCapacityV1} from "../../🟦️.ts";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"phased-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1({...decisionFixture.policy,load:{...decisionFixture.policy.load,overrideAfterMilliseconds:600000},wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const control=()=>({signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});

test("a small first reservation is admitted beside a full machine and grows to the full one when memory frees up",async()=>{
 const directory=fresh(),lines:string[]=[],learned:HostRunV1[]=[];
 const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:245760,attachedImages:0});
 const sample=async()=>({host:host(),swappedOutMegabytes:0}),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
 const status=()=>readHostCapacityStatusV1({directory,policy,control:control(),sample});
 let release!:()=>void;const hold=new Promise<void>(done=>{release=done;});
 const big=withHostCapacityV1({directory,policy,request:{id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:12000,perJobMegabytes:0,cpuPerJob:1},control:control(),environment,write:()=>undefined,sample},async()=>hold);
 await sleep(60);
 const small=reserveRootCommandCapacityV1({label:"check",megabytes:5120,quietMegabytes:256,priority:"batch",environment,directory,policy,sample,write:line=>lines.push(line),retainReservation:true,requireAdmission:true,learn:run=>{learned.push(run);}});
 const grant=await small.granted;
 expect(grant?.megabytes,"the plan is that of the full request").toBe(5120);
 const held=(await status()).grants.filter(row=>row.label==="check");
 expect(held).toHaveLength(1);expect(held[0]).toMatchObject({quiet:true,reservedMegabytes:256,retainReservation:true});
 expect((await status()).waiters,"no waiter of the full size").toHaveLength(0);
 const admitted={...environment,...grant!.environment},asked=upgradeBuildCapacityV1(control(),admitted);
 for(let turn=0;turn<100&&(await status()).waiters.length===0;turn++)await sleep(10);
 await sleep(300);
 expect((await status()).grants.find(row=>row.label==="check")).toMatchObject({quiet:true,reservedMegabytes:256});
 expect((await status()).waiters.map(row=>[row.upgrade,row.request.fixedMegabytes]),"the growth waits in the fair queue").toEqual([[true,5120]]);
 release();await big;
 expect(await asked).toBe("upgraded");
 const grown=(await status()).grants.find(row=>row.label==="check")!;
 expect(grown).toMatchObject({reservedMegabytes:5120});expect(grown.quiet).toBeUndefined();
 small.release();await small.ended();
 expect(learned).toHaveLength(1);expect(learned[0]).toMatchObject({executed:true});
 expect(lines.some(line=>/reservation grown from 256 MB to 5120 MB/u.test(line)),lines.join("\n")).toBe(true);
},20000);

test("a small first reservation that never grows is learned as not executed",async()=>{
 const directory=fresh(),learned:HostRunV1[]=[];
 const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:9000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:245760,attachedImages:0});
 const sample=async()=>({host:host(),swappedOutMegabytes:0}),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
 const small=reserveRootCommandCapacityV1({label:"check",megabytes:5120,quietMegabytes:256,priority:"batch",environment,directory,policy,sample,write:()=>undefined,retainReservation:true,requireAdmission:true,learn:run=>{learned.push(run);},observe:async()=>80} as never);
 await small.granted;await sleep(120);
 small.release();await small.ended();
 expect(learned).toHaveLength(1);expect(learned[0]).toMatchObject({executed:false});
},20000);

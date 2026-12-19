/** 👻️ Contract: a resident service never asks the gate for graph-plan capacity as the client whose environment it inherited, and a refusal because the asker exited is an event, not a deterministic failure counted towards `internal-repeated`.
 * @see ../../../🌡️host-capacity/🟦️.ts `withoutHostRequesterV1` and `reserveGraphPlanCapacityV1`
 * @see ../../🏛️service/🧯️failure/🟨️.mjs `requesterGoneOfV1` */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readHostCapacityPolicyV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import {reserveGraphPlanCapacityV1,withoutHostRequesterV1} from "../../../🌡️host-capacity/🟦️.ts";
import {failureRefusalV1} from "../../🏛️service/🧯️failure/🟨️.mjs";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"requester-gone-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=(over:Partial<HostSampleV1>={}):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:30000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null,...over});
const fast=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const sample=async()=>({host:host(),swappedOutMegabytes:0});
const variable="SEMIO_HOST_CAPACITY_REQUESTER";
const stale=()=>{const dead=spawnSync(process.execPath,["--eval","0"]);return{LANG:"en_US.UTF-8",[variable]:`${dead.pid}:${Date.now()-60000}`};};
const reserve=(environment:NodeJS.ProcessEnv,directory:string)=>reserveGraphPlanCapacityV1({megabytes:1024,environment,directory,policy:fast,write:()=>undefined,sample});

test("a plan reserved on the environment of an exited client is refused as abandoned, and the same environment without the requester is granted",async()=>{
 const directory=fresh(),environment=stale();
 await expect(reserve(environment,directory)).rejects.toMatchObject({name:"HostCapacityRefused",refusal:"abandoned"});
 const cleaned=withoutHostRequesterV1(environment);
 expect(cleaned[variable]).toBeUndefined();expect(cleaned.LANG).toBe("en_US.UTF-8");expect(environment[variable]).toBeDefined();
 const reservation=await reserve(cleaned,directory);
 expect(reservation.megabytes).toBe(1024);reservation.release();
},30000);

test("a refusal because the asker exited is a handover that is never counted, however often it repeats, while a real defect still is",async()=>{
 const refused=await reserve(stale(),fresh()).then(()=>undefined,error=>error as Error),streak={cause:"",count:0},lines:string[]=[];
 const refuse=(error:unknown)=>failureRefusalV1(error,{log:(kind:string)=>{lines.push(kind);},logPath:"/log",root:"/w",platform:"linux",streak,sameCauseMaximum:3});
 const rows=[1,2,3,4,5].map(()=>refuse(refused));
 expect(rows.map(row=>[row.key,row.retry])).toEqual(Array(5).fill(["host-graph-handover","later"]));
 expect(streak.count).toBe(0);expect(lines).toEqual(Array(5).fill("graph-requester-gone"));
 expect(refuse(Object.assign(new Error("wrapped"),{cause:refused})).key).toBe("host-graph-handover");
 const defect=()=>new TypeError("boom");refuse(defect());refuse(defect());
 expect(refuse(defect())).toMatchObject({key:"internal-repeated",retry:"never"});
},30000);

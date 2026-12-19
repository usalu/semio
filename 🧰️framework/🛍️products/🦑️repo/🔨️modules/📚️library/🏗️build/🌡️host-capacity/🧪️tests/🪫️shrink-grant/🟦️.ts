/** 🪫️ Contract: a graph plan that holds more than its worker tree needs gives the surplus back into the very same grant: the grant row on disk shows the smaller reservation at once, the answer is the megabytes given back, cutting above the held size or after the release gives back nothing, and the reservation grows again through the grow request. A reservation lent inside the grant of a command gives back its part of that grant.
 * @see ../../🟦️.ts `reserveGraphPlanCapacityV1` */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readHostCapacityPolicyV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import {reserveGraphPlanCapacityV1} from "../../🟦️.ts";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(realpathSync(tmpdir()),"shrink-grant-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const fast=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,load:{...buildPolicy.hostCapacity.load,overrideAfterMilliseconds:200},wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const host=(total:number,available:number):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const reserved=(directory:string):number[]=>{
 const grants=join(directory,"grants");
 return readdirSync(grants).filter(name=>name.endsWith(".json")).map(name=>(JSON.parse(readFileSync(join(grants,name),"utf8")) as {reservedMegabytes:number}).reservedMegabytes);
};

test("a held graph plan gives its surplus back into the same grant row and answers the megabytes given back",async()=>{
 const directory=fresh(),reservation=await reserveGraphPlanCapacityV1({megabytes:5905,environment:{LANG:"en_US.UTF-8"},directory,policy:fast,write:()=>undefined,sample:async()=>({host:host(16384,12000),swappedOutMegabytes:0})});
 expect(reservation.megabytes).toBe(5905);expect(reserved(directory)).toEqual([5905]);
 expect(await reservation.shrink!(3600)).toBe(2305);
 expect(reserved(directory)).toEqual([3600]);
 expect(await reservation.shrink!(3600)).toBe(0);
 expect(await reservation.shrink!(4000)).toBe(0);
 expect(reserved(directory)).toEqual([3600]);
 reservation.release();
});

test("a reservation that was released gives nothing back",async()=>{
 const directory=fresh(),reservation=await reserveGraphPlanCapacityV1({megabytes:4096,environment:{LANG:"en_US.UTF-8"},directory,policy:fast,write:()=>undefined,sample:async()=>({host:host(16384,12000),swappedOutMegabytes:0})});
 reservation.release();
 await new Promise(done=>setTimeout(done,50));
 expect(await reservation.shrink!(1024)).toBe(0);
});

import {test,expect} from "bun:test";
import {mkdtempSync} from "node:fs";import {tmpdir} from "node:os";import {join} from "node:path";
import {readHostCapacityPolicyV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {pinnedBuildPolicyV1 as p} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📌️policy/🟦️.ts";
import {reserveGraphPlanCapacityV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
import inherited from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🧮️graph-plan/🧫️fixtures/🔣️inherited-requester.json" with {type:"json"};
test("dead inherited requester",async()=>{
const dead=Bun.spawnSync([process.execPath,"-e","0"]).pid;
const directory=mkdtempSync(join(tmpdir(),"dead-"));
const r=await reserveGraphPlanCapacityV1({megabytes:6000,environment:{LANG:"en_US.UTF-8",[inherited.variable]:dead+":"+(Date.now()-60000)},directory,policy:readHostCapacityPolicyV1(p.hostCapacity),write:()=>undefined,sample:async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:30000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:10},swappedOutMegabytes:0})}).then(g=>{g.release();return "granted"},e=>"refused: "+e.message);
console.log('RESULT',r,(globalThis as any).__calls);

});

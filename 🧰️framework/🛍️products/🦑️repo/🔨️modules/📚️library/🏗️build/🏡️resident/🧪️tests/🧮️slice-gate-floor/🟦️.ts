/** 🧮️ Contract: a second slice read starts exactly from the memory above the gate's own floor, on hosts of 16 and 32 GB, one megabyte below it does not; the first read starts on a full host; a host of unknown size runs one read. The border comes from an independent Python model of the gate's policy, never from a copied number.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🧮️reads/🟦️.ts */
import {expect,test} from "bun:test";
import {join} from "node:path";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import {sliceReadsV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🧮️reads/🟦️.ts";

const read=2048,totals=[16384,32768],running={heldMegabytes:read,largestMegabytes:read,peakMegabytes:0,unlearnedMegabytes:read,minimumMegabytes:read},idle={...running,heldMegabytes:0,largestMegabytes:0};
const model=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py")],{stdin:Buffer.from(JSON.stringify({memory:buildPolicy.hostCapacity.memory,totals,read}))});

test("a second read starts from the gate's floor and not below",()=>{
 expect(model.stderr.toString()).toBe("");
 const borders=JSON.parse(model.stdout.toString()) as number[];
 for(const[at,totalMegabytes]of totals.entries()){
  expect(sliceReadsV1({...running,totalMegabytes,availableMegabytes:borders[at]!-1}),`${totalMegabytes} below`).toBe(1);
  expect(sliceReadsV1({...running,totalMegabytes,availableMegabytes:borders[at]!}),`${totalMegabytes} at`).toBe(2);
 }
});

test("the first read starts on a full host, and a host of unknown size runs one",()=>{
 for(const totalMegabytes of totals)expect(sliceReadsV1({...idle,totalMegabytes,availableMegabytes:0})).toBe(1);
 expect(sliceReadsV1({...idle,totalMegabytes:0})).toBe(1);
});

test("the floor follows the gate's policy",()=>{
 const raised={...buildPolicy.hostCapacity,memory:{...buildPolicy.hostCapacity.memory,floorMinimumMegabytes:8192,floorMaximumMegabytes:8192}},availableMegabytes=8192+read-1;
 expect(sliceReadsV1({...running,totalMegabytes:16384,availableMegabytes},raised)).toBe(1);
 expect(sliceReadsV1({...running,totalMegabytes:16384,availableMegabytes:availableMegabytes+1},raised)).toBe(2);
});


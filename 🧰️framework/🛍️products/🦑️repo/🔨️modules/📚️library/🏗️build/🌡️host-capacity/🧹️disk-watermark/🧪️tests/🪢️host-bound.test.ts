import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import cases from "./🧫️fixtures/🪢️host-bound.json";
import {DISK_WATERMARK_POLICY_V1,diskHostBoundV1} from "../🟦️.ts";
import {markDiskHostBoundV1} from "../🔌️real/🟦️.ts";

test("a volume is host-bound when it is a floor sparse image mount and the host has less free space than the image may still claim, with an independent oracle",()=>{
 const oracle=spawnSync("python3",["-I","-c",`import json,sys\nr=json.load(sys.stdin)\nprint(json.dumps([x["partition"] in x["mounts"] and x["hostFreeBytes"]<max(0,x["capacityBytes"]-x["allocatedBytes"]) for x in r]))`],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.bound));
 expect(cases.map(row=>diskHostBoundV1(row))).toEqual(cases.map(row=>row.bound));
});

test("the real measurement marks the facts of the CAS mount with the host and the backing it reads, and leaves every other volume and an unreadable host unmarked",()=>{
 const G=1024**3,home="/h",facts={partition:"/h/.cache/semio/cas",totalBytes:104*G,freeBytes:0};
 const backing=()=>({size:112000000000,blocks:Math.ceil(1100000000/512)});
 expect(markDiskHostBoundV1(facts,DISK_WATERMARK_POLICY_V1,home,{backing,hostFreeBytes:()=>45*G})).toEqual({...facts,hostBound:true});
 expect(markDiskHostBoundV1(facts,DISK_WATERMARK_POLICY_V1,home,{backing,hostFreeBytes:()=>200*G})).toEqual(facts);
 expect(markDiskHostBoundV1({...facts,partition:"/"},DISK_WATERMARK_POLICY_V1,home,{backing,hostFreeBytes:()=>45*G})).toEqual({...facts,partition:"/"});
 expect(markDiskHostBoundV1(facts,DISK_WATERMARK_POLICY_V1,home,{backing,hostFreeBytes:()=>undefined})).toEqual(facts);
 expect(markDiskHostBoundV1(undefined,DISK_WATERMARK_POLICY_V1,home)).toBeUndefined();
});

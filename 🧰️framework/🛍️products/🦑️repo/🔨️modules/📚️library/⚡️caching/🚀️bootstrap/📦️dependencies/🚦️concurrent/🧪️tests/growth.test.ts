/** 📈️ A dependencies image that cannot hold the next generation grows by whole declared steps while the host keeps its floor: the plan equals an independent Python model on every case, and the declared policy is sized for 256 GB hosts. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import fixture from "./growth.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {concurrentEventV1,concurrentGrowthV1,concurrentTextV1} from "../🟦️.ts";

const oracle=`import json,sys,math
d=json.loads(sys.argv[1]);p=d["policy"];out={}
for c in d["cases"]:
    deficit=c["requiredBytes"]-c["freeBytes"]
    if deficit<=0: out[c["id"]]={"kind":"none","reason":"not-needed"};continue
    ceiling=p["maximumBytes"]//p["alignBytes"]*p["alignBytes"]
    to=min(c["capacityBytes"]+-(-deficit//p["stepBytes"])*p["stepBytes"],ceiling)
    if to<=c["capacityBytes"] or to-c["capacityBytes"]<deficit: out[c["id"]]={"kind":"none","reason":"maximum"};continue
    if c["hostFreeBytes"]-(to-c["capacityBytes"])<c["hostFloorBytes"]: out[c["id"]]={"kind":"none","reason":"host-floor"};continue
    out[c["id"]]={"kind":"grow","fromBytes":c["capacityBytes"],"toBytes":to,"addedBytes":to-c["capacityBytes"]}
print(json.dumps(out))`;

test("the growth plan equals an independent Python model on every case and the fixture policy is the schema policy",()=>{
 expect(fixture.policy).toEqual({stepBytes:schema.$defs.Protocol.const.admission.growth.stepBytes,maximumBytes:schema.$defs.Protocol.const.admission.growth.maximumBytes,alignBytes:schema.$defs.Protocol.const.admission.growth.alignBytes});
 const run=spawnSync("python3",["-I","-c",oracle,JSON.stringify(fixture)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const independent=JSON.parse(run.stdout);
 for(const row of fixture.cases){const {id,expected,...input}=row;expect(concurrentGrowthV1(input,fixture.policy),id).toEqual(expected as never);expect(independent[id],id).toEqual(expected);}
});

test("the incident of worker m16 (1396 MiB free of a 32 GiB image, 2099 MiB needed, 77 GB host free) grows by one 4 GiB step, and the policy fits a 256 GB host",()=>{
 const plan=concurrentGrowthV1({capacityBytes:34359738368,freeBytes:1464520704,requiredBytes:2200642356,hostFreeBytes:77544751104,hostFloorBytes:25769803776});
 expect(plan).toEqual({kind:"grow",fromBytes:34359738368,toBytes:38654705664,addedBytes:4294967296});
 const policy=schema.$defs.Protocol.const.admission.growth;
 expect(policy.maximumBytes).toBeLessThanOrEqual(256*1024**3/4);expect(policy.stepBytes).toBeLessThan(policy.maximumBytes);expect(policy.maximumBytes%policy.alignBytes).toBe(0);
});

test("a measurement that is not a whole byte count is refused and every growth text exists in English and German",()=>{
 expect(()=>concurrentGrowthV1({capacityBytes:1.5,freeBytes:0,requiredBytes:1,hostFreeBytes:1,hostFloorBytes:0})).toThrow();
 for(const name of["growing","grown","retained","receiptReconciled","growthRefusedMaximum","growthRefusedHost","growthRefusedUnsupported"]){
  for(const language of["en","de"])expect(concurrentTextV1(language,name,{from:1,to:2,needed:3,free:4,count:5,reason:"x"}).length,language+name).toBeGreaterThan(20);
  expect(concurrentTextV1("en",name,{from:1,to:2,needed:3,free:4,count:5,reason:"x"})).not.toBe(concurrentTextV1("de",name,{from:1,to:2,needed:3,free:4,count:5,reason:"x"}));
 }
});


test("growth events accept the planned extents and unsafe arithmetic is refused",()=>{
 for(const event of ["growing","grown"] as const)expect(concurrentEventV1({event,scope:"fixture",capacityBytes:34359738368,toBytes:38654705664}).toBytes).toBe(38654705664);
 expect(()=>concurrentGrowthV1({capacityBytes:Number.MAX_SAFE_INTEGER+1,freeBytes:0,requiredBytes:1,hostFreeBytes:1,hostFloorBytes:0})).toThrow();
 expect(concurrentGrowthV1({capacityBytes:Number.MAX_SAFE_INTEGER-1,freeBytes:0,requiredBytes:10,hostFreeBytes:Number.MAX_SAFE_INTEGER,hostFloorBytes:0},{stepBytes:10,maximumBytes:Number.MAX_SAFE_INTEGER,alignBytes:1})).toEqual({kind:"none",reason:"maximum"});
});

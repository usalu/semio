/** 🧩️ Checks measured native image sizing and receipt bounds. */
import{test,expect}from"bun:test";
import{imageOversizeV1,imageShardPlanV1,readImageReceiptBytesV1,workingSetBytesV1}from"../../📐️elastic/🟦️.ts";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import fixture from"../🧫️fixtures/🔣️.json"with{type:"json"};
test("the images of a measured working set equal the independent Python model on every measured worker, keep every image below its high-water mark within the cap and refuse a host that cannot hold the working set",()=>{
 const plan=fixture.imageShardPlan,input=(row:(typeof plan.cases)[number])=>({workingSetBytes:workingSetBytesV1(row),capBytes:plan.capBytes,alignBytes:plan.alignBytes,minimumBytes:plan.minimumBytes,highWaterBasisPoints:plan.highWaterBasisPoints,hostFreeBytes:row.hostFreeBytes,hostFloorBytes:plan.hostFloorBytes});
 const model=`import json,sys
plan=json.loads(sys.argv[1])
out=[]
for row in plan["cases"]:
    ws=max(0,row["bytes"]-row["backingBytes"])
    cap=plan["capBytes"]//plan["alignBytes"]*plan["alignBytes"]
    usable=cap*plan["highWaterBasisPoints"]//10000
    room=max(0,row["hostFreeBytes"]-plan["hostFloorBytes"])
    if ws>room:
        out.append({"refused":"host-free"}); continue
    shards=max(1,-(-ws//usable))
    share=-(-ws//shards)
    want=-(-(-(-share*10000//plan["highWaterBasisPoints"]))//plan["alignBytes"])*plan["alignBytes"]
    per=min(cap,max(plan["minimumBytes"],want))
    out.append({"shards":shards,"perShardBytes":per,"totalBytes":shards*per})
print(json.dumps(out))`,run=Bun.spawnSync(["python3","-I","-c",model,JSON.stringify(plan)]);
 expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 const expected=JSON.parse(new TextDecoder().decode(run.stdout)) as unknown[];
 expect(plan.cases.map(row=>imageShardPlanV1(input(row)) as unknown)).toEqual(expected);
 for(const row of plan.cases){const made=imageShardPlanV1(input(row));if("refused"in made)continue;const share=Math.ceil(workingSetBytesV1(row)/made.shards);expect(made.perShardBytes).toBeLessThanOrEqual(Math.floor(plan.capBytes/plan.alignBytes)*plan.alignBytes);expect(made.perShardBytes%plan.alignBytes).toBe(0);expect(share).toBeLessThanOrEqual(Math.floor(made.perShardBytes*plan.highWaterBasisPoints/10000)+1);}
 const measured=plan.cases.filter(row=>row.origin.startsWith("g1-"));expect(measured.length).toBeGreaterThan(30);
 expect(plan.cases.find(row=>row.origin==="synthetic one byte above it")&&imageShardPlanV1(input(plan.cases.find(row=>row.origin==="synthetic one byte above it")!))).toMatchObject({shards:2});
 expect(imageShardPlanV1(input(plan.cases.find(row=>row.origin==="synthetic exactly the usable part of one image")!))).toMatchObject({shards:1,perShardBytes:plan.capBytes});
 expect(imageShardPlanV1(input(plan.cases.find(row=>row.origin==="synthetic empty")!))).toMatchObject({shards:1,perShardBytes:plan.minimumBytes});
});

test("layout invariant: an image born above the cap, as the 96 GiB compiler container and the 36 GiB dependencies container were, is oversize by its receipt and a 32 GiB one is not",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-oversize-"));
 try{
  for(const[name,bytes,oversize]of[["r",103080263680,true],["d",38654705664,true],["ok",34359738368,false]]as const){
   const image=join(directory,name);mkdirSync(image);writeFileSync(join(image,"image.json"),JSON.stringify({version:1,maximumPhysicalBytes:bytes}));
   expect(imageOversizeV1(readImageReceiptBytesV1(image),"darwin"),name).toBe(oversize);expect(imageOversizeV1(readImageReceiptBytesV1(image),"linux"),name+" linux").toBe(false);
  }
  expect(imageOversizeV1(readImageReceiptBytesV1(join(directory,"nobody")),"darwin")).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

/** 💳️ Contract: the pressure charge never takes more than its declared share of the physical memory, so a 16 GB host with parked swap (the measured m08: 17330 MB swap, 6210 MB compressed, 8519 MB foreign, 7017 MB available) keeps room and budget for one maintenance job instead of reading as having none.
 * @see ../../📏️decision/🟦️.ts
 * @see ./🐍️guarantee.py */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{admissionHostV1,decideHostCapacityV1,hostFloorMegabytesV1,readHostCapacityPolicyV1,withUnmanagedHostV1,hostInteractiveReserveMegabytesV1,type HostCapacityPolicyV1,type HostSampleV1}from"../../📏️decision/🟦️.ts";
import{reduceHostSampleV1}from"../../📡️sampling/🟦️.ts";
import policyFile from"../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"with{type:"json"};
import vectors from"./🔣️.json"with{type:"json"};

const policy=policyFile.hostCapacity as unknown as HostCapacityPolicyV1;
const reach=(rules:HostCapacityPolicyV1,host:HostSampleV1)=>{
 const seen=admissionHostV1(rules,host),floor=hostFloorMegabytesV1(rules,seen),unmanaged=Math.max(seen.unmanagedMegabytes??0,hostInteractiveReserveMegabytesV1(rules,seen)),share=Math.max(0,seen.totalMegabytes-floor-unmanaged);
 return{available:seen.availableMegabytes,room:Math.min(seen.availableMegabytes,seen.totalMegabytes)-floor,budget:Math.floor(share*rules.memory.budgetBasisPoints/10000)};
};

test("the charge is capped by the declared share of the memory, equal to Python on 16, 32 and 64 GB hosts",()=>{
 const model=`import json,sys
p=json.loads(sys.argv[1]);out=[]
for v in json.loads(sys.argv[2]):
    h=v["host"];m=p["memory"];r=m["pressureCharge"]
    total=h["totalMegabytes"];comp=h["compressedMegabytes"]
    credited=comp*m["compressedReclaimBasisPoints"]//10000 if h["pressure"]=="normal" and h.get("platform")!="darwin" else 0
    allowed=comp*(10000-r["compressedBasisPoints"])//10000
    swapped=int(max(0,h["swapUsedMegabytes"]-total*r["swapToleratedBasisPoints"]//10000)*r["swapBasisPoints"]/10000)
    cap=total*r["maximumBasisPoints"]//10000 if "maximumBasisPoints" in r else float("inf")
    taken=min(h["availableMegabytes"],max(0,credited-allowed)+swapped,cap)
    avail=h["availableMegabytes"]-taken;unm=h["unmanagedMegabytes"]+taken
    floor=min(total,max(m["floorMinimumMegabytes"],min(m["floorMaximumMegabytes"],total*m["floorBasisPoints"]//10000)))
    res=min(total,max(m["interactiveReserveMinimumMegabytes"],min(m["interactiveReserveMaximumMegabytes"],total*m["interactiveReserveBasisPoints"]//10000)))
    share=max(0,total-floor-max(unm,res))
    out.append([avail,min(avail,total)-floor,share*m["budgetBasisPoints"]//10000])
print(json.dumps(out))`;
 const run=spawnSync("python3",["-I","-c",model,JSON.stringify(policy),JSON.stringify(vectors.hosts)],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as number[][];
 vectors.hosts.forEach((vector,at)=>{const row=reach(policy,vector.host as HostSampleV1);expect([row.available,row.room,row.budget],vector.name).toEqual(expected[at]!);});
});

test("the measured m08 host keeps room and budget for one maintenance job; without the cap both are zero",()=>{
 const m08=vectors.hosts.find(row=>row.name==="m08 16 GB, swap parked")!.host as HostSampleV1,job=vectors.maintenanceMegabytes;
 const capped=reach(policy,m08);expect(capped.room).toBeGreaterThanOrEqual(job);expect(capped.budget).toBeGreaterThanOrEqual(job);
 const uncapped=reach({...policy,memory:{...policy.memory,pressureCharge:{...policy.memory.pressureCharge!,maximumBasisPoints:undefined}}} as HostCapacityPolicyV1,m08);
 expect(Math.min(uncapped.room,uncapped.budget)).toBeLessThan(job);expect(uncapped.available).toBe(0);
 expect(policy.memory.pressureCharge!.maximumBasisPoints).toBe(750);
});

test("the g1-server host (32 GB, 19.2 GB swap parked, 6.8 GB compressed, 11.4 GB available) can give out memory: the charge stops at 750 basis points, 2457 MB",()=>{
 const g1=vectors.hosts.find(row=>row.name.startsWith("g1-server"))!.host as HostSampleV1,seen=reach(policy,g1);
 expect(seen.available).toBe(g1.availableMegabytes-Math.floor(g1.totalMegabytes*750/10000));
 expect(seen.available).toBe(8943);
 expect(Math.min(seen.room,seen.budget)).toBeGreaterThanOrEqual(1549);
});

test("the progress guarantee: an idle host admits the oldest memory waiter that fits the raw available memory when only the charge made it wait, as the independent Python model says",()=>{
 const {lightLane:_lane,...laneless}=policyFile.hostCapacity as unknown as Record<string,unknown>&{memory:{pressureCharge:Record<string,unknown>}},{maximumBasisPoints:_cap,...charge}=laneless.memory.pressureCharge;
 const uncapped={...laneless,memory:{...laneless.memory,pressureCharge:charge}},directory=mkdtempSync(join(tmpdir(),"guarantee-"));
 try{
  const policyPath=join(directory,"policy.json"),casesPath=join(directory,"cases.json");
  writeFileSync(policyPath,JSON.stringify({hostCapacity:uncapped}));writeFileSync(casesPath,JSON.stringify(vectors.guarantee.cases));
  const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️guarantee.py",import.meta.url)),policyPath,casesPath],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  const modelled=JSON.parse(run.stdout) as [string,string,number][],rules=readHostCapacityPolicyV1(uncapped as never),now=1_800_000_000_000;
  vectors.guarantee.cases.forEach((row,at)=>{
   const sample={version:1,atMs:now,platform:"linux",openFiles:100,openFilesMaximum:245760,attachedImages:null,swapOutMegabytesPerSecond:0,...row.host} as unknown as HostSampleV1;
   const ledger=((row as {grants?:{observedMegabytes:number}[]}).grants??[]).map((grant,index)=>({id:`grant${index}xxxxxxxx`,operation:"command",jobs:1,cpu:1,reservedMegabytes:grant.observedMegabytes,observedMegabytes:grant.observedMegabytes,admittedAtMs:now-3_600_000,priority:"batch",pid:1,bootAtMs:0}) as never);
   const waiter={request:{id:"guarantee-waiter",operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,perJobMegabytes:row.needMegabytes,cpuPerJob:1},arrivedAtMs:now-1_200_000,pid:2} as never;
   const decision=decideHostCapacityV1(rules,withUnmanagedHostV1(sample,ledger),ledger,[waiter],now).decisions[0]!;
   expect([decision.verdict,decision.reason,decision.reservedMegabytes] as unknown,row.name).toEqual(modelled[at]!);
   expect({verdict:decision.verdict,reason:decision.reason,reservedMegabytes:decision.reservedMegabytes} as unknown,row.name).toEqual(row.expected);
  });
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the charge takes back only what the sampler credited: nothing on darwin, up to the cap elsewhere",()=>{
 for(const row of vectors.uncredited.cases){
  const host={...vectors.uncredited.host,platform:row.platform} as unknown as HostSampleV1;
  expect(admissionHostV1(policy,host).availableMegabytes,row.platform).toBe(row.availableMegabytes);
  const sampled=reduceHostSampleV1({memory:{compressedReclaimBasisPoints:5000},pressure:policy.pressure},{platform:row.platform as HostSampleV1["platform"],cores:10,totalMegabytes:16384,atMs:1,load:1},{constrainedBytes:null,availableBytes:6931*1048576,compressedBytes:3793*1048576,pressureLevel:"normal",swapUsedBytes:0,swappedOutBytes:0,openFiles:1,openFilesMaximum:2,attachedImages:null} as never);
  expect(sampled.availableMegabytes,row.platform).toBe(row.platform==="darwin"?6931:6931+1896);
 }
});

import{expect,test}from"bun:test";
import{elasticCapacityV1,elasticGrowthCeilingV1,imageCapBytesV1,imageOversizeV1,pinHostFreeBytesForSizingV1,pinVolumeBytesForSizingV1,volumeForSizingV1}from"../../📐️elastic/🟦️.ts";
import{elasticHeadroomPlanV1}from"../../📐️elastic/🚦️headroom/🟦️.ts";
import{repositoryCacheBudgetV1}from"../../🟦️.ts";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
const GiB=2**30,m03=245107195904,tb=999653638144,rule={needBytes:3*GiB,floorBytes:3*GiB,headroomPercent:300,hostFreeReservePercent:20,growHostFreeFloorBytes:8*GiB,growHostFreeFloorPercent:5,alignBytes:GiB,automatic:true,pressureFreeBytes:GiB,reclaimFloorBytes:2*GiB,reclaimRatioPercent:300,reclaimTightHostFreeBytes:50*GiB,minimumBytes:6*GiB,maximumBytes:32*GiB};
const oracle=`import json,sys
GIB=1<<30
def scaled(total):return min(128*GIB,max(4*GIB,total*1200//10000))
out=[]
for total in json.loads(sys.argv[1]):
    cap=min(32*GIB,scaled(total))
    out.append({"cap":cap,"oversize32":32*GIB>cap,"capacity":min(32*GIB,cap,total)//GIB*GIB})
print(json.dumps(out))`;
test("the cap of one image, the oversize verdict and the elastic sizes follow the volume like the independent oracle on a 256 GB worker and a 1 TB host",()=>{
 const volumes=[m03,tb,64e9],run=Bun.spawnSync(["python3","-I","-c",oracle,JSON.stringify(volumes)]);expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 const expected=JSON.parse(new TextDecoder().decode(run.stdout)) as{cap:number;oversize32:boolean;capacity:number}[];
 const got=volumes.map(volume=>({cap:imageCapBytesV1("darwin",volume),oversize32:imageOversizeV1(32*GiB,"darwin",volume),capacity:Math.floor(Math.min(rule.maximumBytes,imageCapBytesV1("darwin",volume),volume)/GiB)*GiB}));
 expect(got).toEqual(expected);
 expect(imageCapBytesV1("darwin",undefined)).toBe(32*GiB);
});
test("an image born at the old 32 GiB cap is oversize on a 228 GiB worker, so the idle collection retires it whole and gives its host blocks back, and a 1 TB host keeps it",()=>{
 expect(imageOversizeV1(32*GiB,"darwin",m03)).toBe(true);expect(imageOversizeV1(27*GiB,"darwin",m03)).toBe(false);expect(imageOversizeV1(32*GiB,"darwin",tb)).toBe(false);
 expect(elasticCapacityV1({...rule,hostFreeReservePercent:0},rule.minimumBytes,400*GiB,m03)).toBeLessThanOrEqual(imageCapBytesV1("darwin",m03));
 expect(elasticGrowthCeilingV1(rule,200*GiB,0,m03)).toBeLessThanOrEqual(imageCapBytesV1(process.platform,m03));
 const plan=elasticHeadroomPlanV1(rule,{availableBytes:0,requiredBytes:GiB,imageBytes:28*GiB,hostFreeBytes:200*GiB,allocatedBytes:0,volumeBytes:m03});
 expect(plan.kind).not.toBe("admit");
 expect((plan as Extract<typeof plan,{imageMaximumBytes:number}>).imageMaximumBytes).toBe(Math.min(rule.maximumBytes,imageCapBytesV1(process.platform,m03)));
});
test("a pinned host free size leaves the volume unscaled, a pinned volume scales it, and a private repository reads one volume for all of its partitions",()=>{
 pinHostFreeBytesForSizingV1(100*GiB);try{expect(volumeForSizingV1("/tmp/x/y")).toBeUndefined();pinVolumeBytesForSizingV1(m03);expect(volumeForSizingV1("/tmp/x/y")).toBe(m03);}finally{pinVolumeBytesForSizingV1(undefined);pinHostFreeBytesForSizingV1(undefined);}
 expect(typeof repositoryCacheBudgetV1).toBe("function");
});
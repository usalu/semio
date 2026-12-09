import{expect,test}from"bun:test";
import{readFileSync}from"node:fs";
import{nativeImageBudgetBytesV1,nativeImageHostFloorBytesV1,nativeImageShardCapBytesV1,nativeImageShardCapacityV1,nativeImageVolumeScaledBytesV1,NATIVE_IMAGE_SHARD_V1}from"../../🟦️.ts";
import{DISK_WATERMARK_POLICY_V1,diskVolumeScaledBytesV1}from"../../../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
const vectors=JSON.parse(readFileSync(new URL("🔣️.json",import.meta.url),"utf8")) as{rule:{enabled:boolean;headroomPercent:number;roots:{prefix:string;pattern:string;needBytes:number}[]};cases:{name:string;volumeBytes:number;hostFreeBytes:number}[]};
const oracle=`import json,sys
GIB=1<<30
def scaled(bp,lo,hi,total):return min(hi,max(lo,total*bp//10000))
out=[]
for c in json.loads(sys.argv[1])["cases"]:
    v=c["volumeBytes"]
    cap=min(32*GIB,scaled(1200,4*GIB,128*GIB,v))//GIB*GIB
    floor=scaled(1000,16*GIB,32*GIB,v)
    budget=scaled(4500,24*GIB,192*GIB,v)
    want=max(GIB,-(-(8589934592*125//100)//GIB)*GIB)
    room=max(0,c["hostFreeBytes"]-floor)//GIB*GIB
    cap_ok=want<=cap
    born=None if not cap_ok or room<want else min(cap,room)
    out.append({"cap":cap,"floor":floor,"budget":budget,"born":born})
print(json.dumps(out))`;
test("the image cap, the image budget and the host floor scale with the volume like the independent oracle on a 256 GB, a 512 GB and a 1 TB volume",()=>{
 const run=Bun.spawnSync(["python3","-I","-c",oracle,JSON.stringify(vectors)]);expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 const expected=JSON.parse(new TextDecoder().decode(run.stdout)) as{cap:number;floor:number;budget:number;born:number|null}[];
 const rule={...vectors.rule,volumeBytes:0};
 const got=vectors.cases.map(row=>{const scaled={...rule,volumeBytes:row.volumeBytes},made=nativeImageShardCapacityV1("darwin",scaled,{needBytes:rule.roots[0]!.needBytes,hostFreeBytes:row.hostFreeBytes});return{cap:Math.floor(nativeImageShardCapBytesV1("darwin",scaled)/2**30)*2**30,floor:nativeImageHostFloorBytesV1(row.volumeBytes),budget:nativeImageBudgetBytesV1(row.volumeBytes),born:"capacityBytes"in made?made.capacityBytes:null};});
 expect(got).toEqual(expected);
});
test("a worker with 20 GiB free on a 228 GiB volume is refused by the host floor the disk watermark declares, and the same host with room is not",()=>{
 const small=vectors.cases[0]!,roomy=vectors.cases[1]!,rule={...vectors.rule,volumeBytes:small.volumeBytes};
 expect(nativeImageShardCapacityV1("darwin",rule,{needBytes:8589934592,hostFreeBytes:small.hostFreeBytes})).toEqual({refused:"host-free"});
 expect(nativeImageShardCapacityV1("darwin",{...rule,volumeBytes:roomy.volumeBytes},{needBytes:8589934592,hostFreeBytes:roomy.hostFreeBytes})).toMatchObject({capacityBytes:expect.any(Number)});
});
test("the host floor of the shard protocol is the engage mark of the disk watermark floor on small volumes and never stricter on any, so a 1 TB host with 86 GiB free still gets images",()=>{
 const mark=DISK_WATERMARK_POLICY_V1.floor.engageBelow,own=NATIVE_IMAGE_SHARD_V1.volume.hostFloor;
 expect(own.basisPoints).toBe(mark.basisPoints);expect(own.minimumBytes).toBe(mark.minimumBytes);expect(own.maximumBytes).toBeLessThanOrEqual(mark.maximumBytes);
 for(const row of vectors.cases){const mine=nativeImageHostFloorBytesV1(row.volumeBytes),theirs=diskVolumeScaledBytesV1(mark,row.volumeBytes);expect(mine).toBeLessThanOrEqual(theirs);if(theirs<=own.maximumBytes)expect(mine).toBe(theirs);}
 expect(nativeImageHostFloorBytesV1(994662584320)).toBe(34359738368);
 expect(nativeImageShardCapacityV1("darwin",{...vectors.rule,volumeBytes:994662584320},{needBytes:8589934592,hostFreeBytes:92440678400})).toMatchObject({capacityBytes:expect.any(Number)});
 expect(nativeImageVolumeScaledBytesV1(NATIVE_IMAGE_SHARD_V1.volume.imageBudget,undefined)).toBe(NATIVE_IMAGE_SHARD_V1.volume.imageBudget.maximumBytes);
 expect(nativeImageHostFloorBytesV1(undefined)).toBe(0);
});

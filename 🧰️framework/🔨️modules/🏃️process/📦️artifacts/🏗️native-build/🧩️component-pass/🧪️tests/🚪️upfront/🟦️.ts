/** 🚪️ Tests for the upfront storage admission of a native build. */
import { expect, test } from "bun:test";
import {spawnSync} from "node:child_process";
import {nativeImageVolumeUsedBytesV1} from "../../../💾️storage/🍎️image/⚖️availability/🟦️.ts";
import backingCases from "./🔣️backing.json" with {type:"json"};
import { admitNativeBuildUpfrontV1 } from "../../🟦️.ts";
import { renderRepoErrorV1 } from "../../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";

const GIB=1024**3,upfront={upfrontPlanShareBasisPoints:5000,upfrontSlackCreditBasisPoints:5000};
test("upfront admission: a build that cannot fit is refused in both languages before any pass, a roomy host admits, and a shortfall is first offered to the cache collector",async()=>{
 const batches=[{bytes:20*GIB},{bytes:10*GIB}],base={partition:"/System/Volumes/Data",batches,reserveBytes:2*GIB,slack:()=>4*GIB,policy:upfront};
 await admitNativeBuildUpfrontV1({...base,free:()=>100*GIB});
 const refused=await admitNativeBuildUpfrontV1({...base,free:()=>11*GIB}).catch(error=>error);
 expect(refused.code).toBe("refused");expect(renderRepoErrorV1(refused,"de")).toContain("Nicht genug Speicherplatz für diesen Build: Partition /System/Volumes/Data hat noch 11 GiB frei, der Build braucht etwa 18 GiB neuen Platz");expect(renderRepoErrorV1(refused,"en")).toContain("so 9 GiB are missing. Nothing was started");
 const asked:number[]=[],lines:string[]=[];let free=11*GIB;
 await admitNativeBuildUpfrontV1({...base,free:()=>free,log:line=>lines.push(line),reclaim:async request=>{asked.push(request.needBytes);free=40*GIB;}});
 expect(asked).toEqual([9*GIB]);expect(lines[0]).toContain("9 GiB short");
 const still=await admitNativeBuildUpfrontV1({...base,free:()=>11*GIB,reclaim:async()=>undefined}).catch(error=>error);
 expect(still.code).toBe("refused");
 let cancelled=false;
 await expect(admitNativeBuildUpfrontV1({...base,free:()=>11*GIB,reclaim:async()=>undefined,check:()=>{cancelled=true;throw Error("cancelled");}})).rejects.toThrow("cancelled");expect(cancelled).toBe(true);
});

test("upfront admission credits measured APFS backing space and retains its reserve",async()=>{
 const oracle=spawnSync("python3",["-I","-c","import json,sqlite3,sys; rows=json.load(sys.stdin); db=sqlite3.connect(':memory:'); print(json.dumps([bool(db.execute('select ? >= max(20, (20 + 10) / 2.0) - max(0, (22 - coalesce(?, 22)) / 2.0) + 2',(row['freeGiB'],row['usedGiB'])).fetchone()[0]) for row in rows]))"],{input:JSON.stringify(backingCases),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(backingCases.map(row=>row.admitted));
 const mount="/rust",volume={blocks:96*GIB/4096,bfree:32*GIB/4096,bsize:4096};
 for(const row of backingCases){
  const readImage=async()=>row.usedGiB===null?undefined:`<?xml version="1.0"?><plist version="1.0"><dict><key>MountPoint</key><string>${mount}</string><key>FilesystemType</key><string>apfs</string><key>CapacityInUse</key><integer>${row.usedGiB*GIB}</integer></dict></plist>`;
  const result=await admitNativeBuildUpfrontV1({
   partition:"/",batches:[{bytes:20*GIB},{bytes:10*GIB}],policy:upfront,reserveBytes:2*GIB,free:()=>row.freeGiB*GIB,
   slack:async()=>{const used=await nativeImageVolumeUsedBytesV1(mount,volume,"darwin",readImage);return used===undefined?0:Math.max(0,22*GIB-used);},
  }).then(()=>true,error=>{expect(error.code).toBe("refused");return false;});
  expect(result).toBe(row.admitted);
 }
});

test("an opted-in release may use one pass at a time after the whole-build reclaim attempt", async () => {
  const batches = [20, 20, 20].map(size => ({bytes: size * GIB}));
  const base = {partition: "/", batches, reserveBytes: 2 * GIB, slack: () => 4 * GIB, policy: upfront};
  let free = 21 * GIB;
  const claimed: number[] = [];
  const fallback = await admitNativeBuildUpfrontV1({
    ...base, free: () => free, allowSerialFallback: true,
    reclaim: async ({needBytes}) => { claimed.push(needBytes); free = 22 * GIB; },
  });
  expect(claimed).toEqual([9 * GIB]);
  expect(fallback).toBe("serial-passes");
  expect(await admitNativeBuildUpfrontV1({...base, allowSerialFallback: true, free: () => 30 * GIB})).toBe("whole-build");
  await expect(admitNativeBuildUpfrontV1({...base, free: () => 22 * GIB})).rejects.toMatchObject({code: "refused"});
  await expect(admitNativeBuildUpfrontV1({...base, allowSerialFallback: true, free: () => 21 * GIB})).rejects.toMatchObject({code: "refused"});
});

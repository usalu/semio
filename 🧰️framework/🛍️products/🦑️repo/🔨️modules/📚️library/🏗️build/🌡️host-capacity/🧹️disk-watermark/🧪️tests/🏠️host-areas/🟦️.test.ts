/** 🏠️ Contract: a reclaim that answers host pressure names only areas whose bytes live on the host volume; deleting inside a fixed image frees no host blocks, so no image-resident area (nested or partition) is ever asked for, and a host-resident `--host` scope resolves to exactly the controls and trees of the ledger.
 * @see ./🔣️.json
 * @see ../../🔣️.json `levels.*.areas`, `inodes.areas` */
import {expect,test} from "bun:test";
import {cacheArgumentsV1} from "../../../../🧹️cache-gc/⌨️command/🟦️.ts";
import {cacheHostAreaIdsV1,cacheLedgerV1,type CacheLedgerV1} from "../../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1,diskWatermarkReclaimV1,resolveDiskWatermarksV1} from "../../🟦️.ts";
import fixture from "./🔣️.json";

const real=cacheLedgerV1(),residentOf=(id:string)=>real.areas.find(area=>area.id===id),hostResident=(id:string)=>{const area=residentOf(id);return area!==undefined&&(area.kind==="control"||area.kind==="tree");};

test("the host-resident scope of a ledger is its controls and trees, never a nested area or a partition",()=>{
 expect([...cacheHostAreaIdsV1({areas:fixture.ledger} as unknown as CacheLedgerV1)]).toEqual(fixture.hostIds);
 for(const id of fixture.imageResident)expect(cacheHostAreaIdsV1({areas:fixture.ledger} as unknown as CacheLedgerV1)).not.toContain(id);
});

test("every area a host level or the inode driver names is host-resident in the real ledger",()=>{
 for(const level of ["soft","hard"] as const)for(const id of DISK_WATERMARK_POLICY_V1.levels[level].areas)expect(hostResident(id),`${level}:${id}`).toBe(true);
 for(const id of DISK_WATERMARK_POLICY_V1.inodes.areas)expect(hostResident(id),`inodes:${id}`).toBe(true);
});

test("the host reclaim of both levels is a command `repo cache gc` accepts and selects no image-resident area",()=>{
 const marks=resolveDiskWatermarksV1({platform:"darwin",totalBytes:228<<30});
 for(const level of ["soft","hard"] as const){
  const plan=diskWatermarkReclaimV1(level,17<<30,marks),parsed=cacheArgumentsV1(plan.arguments.slice(1));
  expect(parsed.operation).toBe("gc");
  expect(parsed.only,level).toBeDefined();
  for(const id of parsed.only!)expect(["retired","undeclared"].includes(id)||hostResident(id),`${level}:${id}`).toBe(true);
 }
 expect(diskWatermarkReclaimV1("hard",17<<30,marks).arguments.at(-1)).toBe("--host");
});

test("`--host` excludes `--area` and selects the host areas of the real ledger",()=>{
 expect([...cacheArgumentsV1(["gc","--host"]).only!]).toEqual([...cacheHostAreaIdsV1(real)]);
 expect(()=>cacheArgumentsV1(["gc","--host","--area=source-snapshots"])).toThrow();
 expect(()=>cacheArgumentsV1(["status","--host"])).toThrow();
});

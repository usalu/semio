import {expect,test} from "bun:test";
import {mkdtemp,readdir,rm} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import cases from "./capture.json";
import {snapshotRecordCaptureEntriesV1,withSnapshotScratchEntriesV1,type SnapshotCaptureEntriesV1} from "./🔌️capture.ts";

const order=(a:string,b:string)=>Buffer.compare(Buffer.from(a),Buffer.from(b));

function check(store:SnapshotCaptureEntriesV1){
  store.transaction(()=>{for(const [path,fingerprint,digest,written] of cases.paths)store.set(path!,[fingerprint!,digest??null],written??undefined);});
  expect(store.size).toBe(cases.paths.length);
  expect([...store.paths()].sort(order)).toEqual(cases.sorted);
  expect([...store.unknownHashPaths()]).toEqual(cases.unknown);
  expect(store.writtenMtime("😀")).toBe("10");
  expect(store.get("__proto__")).toEqual(["own","literal"]);
  for(const path of store.unknownHashPaths()){store.setHash(path,"repaired");}
  expect([...store.unknownHashPaths()]).toEqual([]);
  expect(store.writtenMtime("\ue000")).toBe("20");
  for(const path of store.paths())if(path===cases.removed)store.forget(path);
  expect(store.has(cases.removed)).toBe(false);
  expect([...store.digestRows()].map(([path])=>path)).toEqual(cases.sorted.filter(path=>path!==cases.removed));
  return {digest:[...store.digestRows()],manifest:[...store.publicationRows()].sort((a,b)=>order(a[0],b[0])),rows:[...store.rows()].sort((a,b)=>order(a[0],b[0]))};
}

test("record and owned scratch entries preserve the same snapshot rows",async()=>{
  const directory=await mkdtemp(join(tmpdir(),"snapshot-entry-law-"));
  try{
    const record=check(snapshotRecordCaptureEntriesV1({}));
    const scratch=await withSnapshotScratchEntriesV1(directory,async make=>{
      const first=await make(), second=await make();
      const result=check(first);
      expect(second.size).toBe(0);
      expect(()=>first.transaction(()=>{first.forget("😀");throw Error("rollback");})).toThrow("rollback");
      expect(first.get("😀")).toEqual(["emoji","shape"]);
      return result;
    });
    expect(scratch).toEqual(record);
    expect(await readdir(directory)).toEqual([]);
    await expect(withSnapshotScratchEntriesV1(directory,async make=>{await make();throw Error("cancel");})).rejects.toThrow("cancel");
    expect(await readdir(directory)).toEqual([]);
  }finally{await rm(directory,{recursive:true,force:true});}
});

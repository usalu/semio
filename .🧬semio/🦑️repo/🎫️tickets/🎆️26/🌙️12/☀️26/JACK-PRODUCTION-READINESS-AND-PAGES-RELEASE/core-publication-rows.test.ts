import { expect, test } from "bun:test";
import { join } from "node:path";
import { readJackPublicationRowsV1 } from "./o1-final-proof";
import { publicationRowsForCoreV1 } from "./core-publication-rows";
import pins from "./core-steady-pins.json";

const generated=join(import.meta.dirname,"🗑️generated");
test("the successor only changes its six exact files and preserves the full release cut",async()=>{
 const original=await readJackPublicationRowsV1(generated);
 const before=await publicationRowsForCoreV1(generated,"before");
 const after=await publicationRowsForCoreV1(generated,"after");
 const indexed=(rows:typeof before.files)=>new Map(rows.map(row=>[row.path,row.sha]));
 const old=indexed(before.files),next=indexed(after.files);
 const changes=new Set(pins.candidate.map(row=>row.path));
 expect([...next.keys()].filter(path=>old.get(path)!==next.get(path)).sort()).toEqual([...changes].sort());
 expect(after.deletes).toEqual(original.deletes);
 expect(before.deletes.filter(path=>!after.deletes.includes(path)).sort()).toEqual(pins.candidate.filter(row=>row.base===null).map(row=>row.path).sort());
 for(const row of pins.candidate){
  expect(old.get(row.path)??null).toEqual(row.base);
  expect(next.get(row.path)).toEqual(row.after);
 }
 for(const row of [...original.files,...original.transport,...original.peers]){
  if(!changes.has(row.path))expect(next.get(row.path)).toEqual(row.sha);
 }
});

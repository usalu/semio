import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { encodeDocumentArchiveBytes } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts";
import { verifyHistoryArchiveV1, readHistoryArchiveV1, stageHistoryArchiveV1 } from "./catalog-history-handoff.ts";

const parent={artifact_id:"parent",artifact_kind:"s.sourcing.curation",standard:"1",subset:"any"};
const child={artifact_id:"kit",artifact_kind:"s.stdio.semio",standard:"1",subset:"any"};
const make=(members=true)=>encodeDocumentArchiveBytes({parent_pack:[1,2],parent_spr:[3],members:members?[{ordinal:0,reference:child,owner:{parent,slot:"catalog",child_id:"kit"},envelope_pack:[4,5]}]:[]});
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const evidence=(bytes:Uint8Array)=>({step:"en: export document downloads a semio archive that carries the curated rows",pass:true,evidence:{name:"curation-20261210T200000Z.semio-archive",archiveFile:"history-en-12345678-1234-1234-1234-123456789abc-curation-20261210T200000Z.semio-archive",size:bytes.length,sha256:digest(bytes),uiCounts:[{id:"beam-kvh-c24",count:1},{id:"beam-steel-ipe200",count:1}]}});
test("binds a passing export verdict to exact archive bytes and the catalog member",()=>{
 const bytes=make();const result=verifyHistoryArchiveV1([evidence(bytes)],"en",bytes);
 expect(result.sha256).toBe(digest(bytes));expect(result.members).toBe(1);expect(result.uiCounts).toEqual([{id:"beam-kvh-c24",count:1},{id:"beam-steel-ipe200",count:1}]);
});
test("refuses ambiguous, legacy, swapped, malformed and childless evidence",()=>{
 const bytes=make(),row=evidence(bytes);
 expect(()=>verifyHistoryArchiveV1([row,row],"en",bytes)).toThrow();
 expect(()=>verifyHistoryArchiveV1([{...row,evidence:{...row.evidence,sha256:undefined}}],"en",bytes)).toThrow();
 expect(()=>verifyHistoryArchiveV1([row],"de",bytes)).toThrow();
 expect(()=>verifyHistoryArchiveV1([row],"en",Uint8Array.from([...bytes,0]))).toThrow();
 const missing=make(false);expect(()=>verifyHistoryArchiveV1([evidence(missing)],"en",missing)).toThrow();
 expect(()=>verifyHistoryArchiveV1([{...row,pass:false}],"en",bytes)).toThrow();
});

test("stages exact captured bytes once and rejects changed or linked downloads",async()=>{
 const generated=join(import.meta.dir,"🗑️generated");await mkdir(generated,{recursive:true});const temp=await mkdtemp(join(generated,"handoff-")),history=join(temp,"history"),bundle=join(temp,"bundle");
 await mkdir(history);await mkdir(bundle);const bytes=make(),row=evidence(bytes),source=join(history,row.evidence.archiveFile);
 try {
  await writeFile(source,bytes);const read=await readHistoryArchiveV1([row],"en",history);expect(read.evidence.sha256).toBe(digest(bytes));
  const staged=await stageHistoryArchiveV1([row],"en",history,temp,bundle);expect(await readFile(staged.destination)).toEqual(Buffer.from(bytes));
  await expect(stageHistoryArchiveV1([row],"en",history,temp,bundle)).rejects.toThrow();
  await writeFile(source,make(false));await expect(readHistoryArchiveV1([row],"en",history)).rejects.toThrow();
  await rm(source);await symlink(staged.destination,source);await expect(readHistoryArchiveV1([row],"en",history)).rejects.toThrow();
 }finally{await rm(temp,{recursive:true,force:true});}
});

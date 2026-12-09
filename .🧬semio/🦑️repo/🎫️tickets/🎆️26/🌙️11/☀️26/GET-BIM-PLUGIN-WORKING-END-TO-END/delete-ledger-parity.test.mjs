import {test, expect} from "bun:test";
import {mkdtemp,readFile,rm} from "node:fs/promises";
import {join} from "node:path";
import {writeDeleteBatchV1,readDeleteBatchV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧯️delete-breaker/🗑️ledger/🟦️.ts";
const fixture=JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧯️delete-breaker/🧪️tests/ledger-parity.json",import.meta.url),"utf8"));
test("shared ledger row vectors match TypeScript publication",async()=>{
 const store=await mkdtemp(join(import.meta.dirname,"🗑️generated/ledger-parity-"));
 try{for(const [i,row] of fixture.cases.entries()){
  const id=`0000000001000-case-${i}`, batch={version:1,id,origin:fixture.origin,wallMs:1000,count:1,sample:["x"]};
  if(row.valid){await writeDeleteBatchV1(store,batch,[row.row]);expect((await readDeleteBatchV1(store,fixture.origin,id)).rows).toEqual([row.row])}
  else await expect(writeDeleteBatchV1(store,batch,[row.row])).rejects.toThrow();
 }}finally{await rm(store,{recursive:true,force:true})}
});

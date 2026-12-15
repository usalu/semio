import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./audit-contract.json" with {type:"json"};
import parity from "./ledger-parity.json" with {type:"json"};
import ledgerSchema from "../🗑️ledger/🧬️schema/🔣️.json" with {type:"json"};
import type {DeleteBatchV1} from "../🗑️ledger/🟦️.ts";
import {deleteBatchDirectoryV1,appendDeleteDecisionV1,deleteMachineV1,listDeleteBatchesV1,readDeleteBatchV1,readDeleteDecisionsV1,trashHashesV1,writeDeleteBatchV1} from "../🗑️ledger/🟦️.ts";

test("caller audit records are closed, append-only and preserve restore rows",async()=>{
 const oracle=(name:string)=>new Ajv({strict:true}).compile({definitions:schema.definitions,$ref:`#/definitions/${name}`});
 expect(oracle("Batch")(fixture.batch)).toBe(true);
 const batchSchema=oracle("Batch"),isBatchV1=(value:unknown):value is DeleteBatchV1=>batchSchema(value)===true;
 if(!isBatchV1(fixture.batch))throw Error("Closed delete batch required");
 for(const row of fixture.rows)expect(oracle("Row")(row)).toBe(true);
 const ledgerRow=new Ajv({strict:true}).compile({definitions:ledgerSchema.definitions,$ref:"#/definitions/Row"});
 for(const row of parity.cases){expect(oracle("Row")(row.row),row.name).toBe(row.valid);expect(ledgerRow(row.row),row.name).toBe(row.valid);}
 for(const row of fixture.decisions)expect(oracle("Decision")(row)).toBe(true);
 expect(oracle("Batch")({...fixture.batch,extra:true})).toBe(false);
 const ledgerHeader=new Ajv({strict:true}).compile({definitions:ledgerSchema.definitions,$ref:"#/definitions/Header"});
 expect(ledgerHeader(fixture.batch)).toBe(true);
 expect(ledgerHeader({...fixture.batch,reason:"unapproved"})).toBe(false);
 const root=await mkdtemp(join(tmpdir(),"delete-audit-"));
 try {
  await expect(writeDeleteBatchV1(root,{...fixture.batch,count:4} as never,fixture.rows as never)).rejects.toThrow();
  await expect(readDeleteBatchV1(root,"../outside",fixture.batch.id)).rejects.toThrow();
  await expect(readDeleteBatchV1(root,"a","../outside")).rejects.toThrow();
  await expect(appendDeleteDecisionV1(root,{...fixture.decisions[0],kind:"unknown"} as never)).rejects.toThrow();
  await writeDeleteBatchV1(root,fixture.batch as never,fixture.rows as never);
  expect(await listDeleteBatchesV1(root,0)).toEqual([fixture.batch]);
  expect(await readDeleteBatchV1(root,"a",fixture.batch.id)).toEqual(({batch:fixture.batch,rows:fixture.rows}) as never);
  const hashes:string[]=[];await trashHashesV1(root,1001,x=>hashes.push(x));expect(hashes).toEqual(["a".repeat(64)]);
  for(const row of fixture.decisions)await appendDeleteDecisionV1(root,row as never);
  expect(await readDeleteDecisionsV1(root,3)).toEqual((fixture.decisions.slice(-3)) as never);
  expect(deleteMachineV1().length).toBeGreaterThan(0);
  const file=join(deleteBatchDirectoryV1(root,"a"),fixture.batch.id+".jsonl");
  const text=await readFile(file,"utf8");await writeFile(file,text.replace('"kind":"file"','"kind":"bad"'));
  await expect(trashHashesV1(root,1001,()=>{})).rejects.toThrow();
 } finally {await rm(root,{recursive:true,force:true});}
});

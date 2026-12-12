/** 🗑️ Contract: the delete ledger lists the batches of every origin newest first, keeps the blobs of the last 24 hours for the restore, reads back what it wrote, skips what is unreadable, and records and expires declared intents; the shared fixture and an independent Python model agree.
 * @see ../🧬️schema/🔣️.json
 * @see ./🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {storePathsV1} from "../../../../📒️journal/🟦️.ts";
import {DELETE_TRASH_RETENTION_MILLISECONDS_V1,listDeleteBatchesV1,readDeleteBatchV1,readDeleteIntentsV1,trashHashesV1,writeDeleteBatchV1,writeDeleteIntentV1,type DeleteBatchV1,type DeleteRowV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const scratch:string[]=[],python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const store=():string=>{const root=mkdtempSync(join(tmpdir(),"ledger-"));scratch.push(root);return root;};

test("the fixture is closed against the schema and the retention is one day",()=>{
 expect(compileJsonSchemaSubset({$ref:"#/definitions/Fixture"},schema).validate(fixture)).toEqual([]);
 expect(DELETE_TRASH_RETENTION_MILLISECONDS_V1).toBe(86_400_000);
});

test("every case lists and keeps what the independent Python model says",async()=>{
 const run=Bun.spawnSync([python,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(fixture))});
 expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 const model=JSON.parse(new TextDecoder().decode(run.stdout)) as {listed:string[];trash:string[]}[];
 for(const [index,row] of fixture.cases.entries()){
  const root=store();
  for(const batch of row.batches)await writeDeleteBatchV1(root,batch.header as DeleteBatchV1,batch.rows as DeleteRowV1[]);
  expect((await listDeleteBatchesV1(root,row.listSinceMs)).map(header=>header.id),row.name).toEqual(row.listed);
  expect(row.listed,`stored expectation of ${row.name}`).toEqual(model[index]!.listed);
  const kept=new Set<string>();await trashHashesV1(root,row.nowMs,sha=>{kept.add(sha);});
  expect([...kept].sort(),row.name).toEqual(row.trash);
  expect(row.trash,`stored expectation of ${row.name}`).toEqual(model[index]!.trash);
 }
});

test("a batch reads back as written, an unreadable one and a stray file are skipped, a damaged row ends the batch and fails a strict read",async()=>{
 const root=store(),batch=fixture.cases[0]!.batches[2]!;
 await writeDeleteBatchV1(root,batch.header as DeleteBatchV1,batch.rows as DeleteRowV1[]);
 expect(await readDeleteBatchV1(root,"b","0000000005000-cccccc")).toEqual({batch:batch.header as DeleteBatchV1,rows:batch.rows as DeleteRowV1[]});
 expect(await readDeleteBatchV1(root,"b","missing")).toBeUndefined();
 const directory=join(storePathsV1(root).root,"deletes","b");
 writeFileSync(join(directory,"0000000009999-ffffff.jsonl"),"not json\n");writeFileSync(join(directory,"._0000000005000-cccccc.jsonl"),"apple double");writeFileSync(join(directory,"0000000009998-000000.jsonl.1.tmp"),"torn");
 expect((await listDeleteBatchesV1(root,0)).map(header=>header.id)).toEqual(["0000000005000-cccccc"]);
 const file=join(directory,"0000000005000-cccccc.jsonl");writeFileSync(file,`${JSON.stringify(batch.header)}\n{broken\n${JSON.stringify(batch.rows[0])}\n`);
 expect((await readDeleteBatchV1(root,"b","0000000005000-cccccc"))!.rows).toEqual([]);
 await expect(readDeleteBatchV1(root,"b","0000000005000-cccccc",true)).rejects.toThrow("Closed delete batch required");
});

test("an intent is recorded for its origin and expires",async()=>{
 const root=store(),intent={version:1 as const,id:"k-111111",origin:"a",prefix:"x",maximum:5,wallMs:1000,untilMs:5000,reason:"tidy",agent:"lane"};
 mkdirSync(storePathsV1(root).root,{recursive:true});
 await writeDeleteIntentV1(root,intent);
 await writeDeleteIntentV1(root,{...intent,id:"k-222222",origin:"b"});
 expect(await readDeleteIntentsV1(root,"a",4999)).toEqual([intent]);
 expect(await readDeleteIntentsV1(root,"a",5000)).toEqual([]);
 expect(await readDeleteIntentsV1(root,"nobody",0)).toEqual([]);
});

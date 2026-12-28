import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{mkdtemp,readFile,rm}from"node:fs/promises";
import{isAbsolute,join}from"node:path";
import fixture from"../../../../../../🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧪️tests/🧫️fixtures/prune.json";
import schema from"../../../🧬️schema/🔣️.json";
import{lossCauseV1,recordLossesV1}from"../🟦️.ts";

test("unit-cache loss reasons agree with shared native and Python vectors",()=>{
 const db=new Database(":memory:");try{for(const row of fixture.cases){const present=new Set([...row.present,...(row.packed??[])]),got=lossCauseV1(row.entry,digest=>present.has(digest));expect(got,row.name).toEqual(row.why);const oracle=db.query("select json(?1)=json(?2) as ok").get(JSON.stringify(got),JSON.stringify(row.why))as{ok:number};expect(oracle.ok,row.name).toBe(1);}}finally{db.close();}
});

test("loss reporting follows the shared schema and skips empty passes",async()=>{
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts||!isAbsolute(artifacts))throw Error("Issued test artifacts required");const root=await mkdtemp(join(artifacts,"loss-"));
 try{recordLossesV1(root,root,0,[]);await expect(readFile(join(root,"y","losses.jsonl"),"utf8")).rejects.toThrow();const loss={entry:"e/ab/key/1.json",cause:"missing" as const,role:"output" as const,digest:"a".repeat(64),again:false};recordLossesV1(root,root,1,[loss]);const pass=JSON.parse(await readFile(join(root,"y","losses.jsonl"),"utf8"));const validate=new Ajv({strict:false}).compile({...schema.definitions.LossPass,definitions:schema.definitions});expect(validate(pass),JSON.stringify(validate.errors)).toBe(true);expect(pass).toMatchObject({version:1,pruner:"script",store:root,removed:1,losses:[loss]});}finally{await rm(root,{recursive:true,force:true});}
});

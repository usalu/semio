import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {mkdtemp,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import schema from "./flow-content-schema.json";
import fixture from "./flow-content-fixture.json";
import flagSchema from "./flow-content-flag-schema.json";
import flagFixture from "./flow-content-flag-fixture.json";
import {flowContentReceiptV1,flowPublishedContentReceiptV1,inspectFlowHeldContentV1,matchFlowContentReceiptV1} from "./flow-content-proof";
import {reconcileFlowReceiptOutputsV1} from "./flow-forward-receipt";

test("schema, independent canonical order and mismatch refusals",()=>{
 const receipt=flowContentReceiptV1(fixture.owner,[...fixture.files].reverse()),ajv=new Ajv({strict:true});expect(ajv.validate(schema,receipt)).toBe(true);
 const db=new Database(":memory:");try{const rows=db.query("SELECT json_group_array(path) AS paths FROM (SELECT json_extract(value,'$.path') AS path FROM json_each(?) ORDER BY path)").get(JSON.stringify(fixture.files)) as {paths:string};expect(receipt.files.map(x=>x.path)).toEqual(JSON.parse(rows.paths))}finally{db.close()}
 expect(matchFlowContentReceiptV1(receipt,flowContentReceiptV1(fixture.owner,fixture.files))).toBe(true);
 const changed=fixture.files.map((x,i)=>i?x:{...x,bytes:x.bytes+1});expect(matchFlowContentReceiptV1(receipt,flowContentReceiptV1(fixture.owner,changed))).toBe(false);
 const forged={...receipt,sha256:"0".repeat(64)};expect(()=>matchFlowContentReceiptV1(forged,forged)).toThrow();
 for(const name of fixture.invalid){const rows=structuredClone(fixture.files);if(name==="duplicate")rows.push(rows[0]!);if(name==="traversal")rows[0]!.path="../escape";if(name==="negative")rows[0]!.bytes=-1;if(name==="badDigest")rows[0]!.sha256="bad";if(name==="empty")rows.length=0;expect(()=>flowContentReceiptV1(fixture.owner,rows)).toThrow()}
});

test("held inspection checks the entire roster and refuses a failed final recheck",async()=>{
 const root=await mkdtemp(join(import.meta.dirname,"🗑️generated","flow-proof-"));try{await writeFile(join(root,"a"),"abc");let checks=0;const artifact={path:root,owner:"fixture",files:["a"],control:{signal:new AbortController().signal},recheck:async()=>{checks++}};const receipt=await inspectFlowHeldContentV1(artifact);expect(checks).toBe(2);expect(receipt.files[0]?.bytes).toBe(3);expect(receipt.files[0]?.sha256).toBe("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");await expect(inspectFlowHeldContentV1({...artifact,recheck:async()=>{if(++checks>3)throw Error("drift")}})).rejects.toThrow("drift")}finally{await rm(root,{recursive:true})}
});

test("forward acceptance requires one equal canonical producer and held receipt",()=>{
 const a=flowContentReceiptV1(fixture.owner,fixture.files),b=flowContentReceiptV1(fixture.owner,fixture.files.map((x,i)=>i?x:{...x,bytes:x.bytes+1}));
 const line=(x:unknown)=>"FLOW_CONTENT_RECEIPT "+JSON.stringify(x)+"\n",out="progress\n"+line(a);
 expect(reconcileFlowReceiptOutputsV1(out,out)).toEqual(a);
 expect(()=>reconcileFlowReceiptOutputsV1(out,line(b))).toThrow();
 expect(()=>reconcileFlowReceiptOutputsV1(out,"progress\n")).toThrow();
 expect(()=>reconcileFlowReceiptOutputsV1(out,out+line(a))).toThrow();
 expect(()=>reconcileFlowReceiptOutputsV1(out,line({...a,sha256:"0".repeat(64)}))).toThrow();
});

test("receipt opt-in uses the same exact array law in Repo and Ajv",async()=>{
 const {validateJsonSchemaSubset}=await import(join(process.cwd(),"🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
 const check=new Ajv({strict:true}).compile(flagSchema);
 for(const row of flagFixture){expect(validateJsonSchemaSubset(flagSchema,row.args).length===0).toBe(row.valid);expect(check(row.args)).toBe(row.valid)}
});

test("publisher projects exactly one reserved metadata marker",()=>{
 const marker={path:".semio-artifact.json",bytes:1,sha256:"a".repeat(64)},expected=flowContentReceiptV1(fixture.owner,fixture.files);
 expect(flowPublishedContentReceiptV1(fixture.owner,[...fixture.files,marker])).toEqual(expected);
 expect(()=>flowPublishedContentReceiptV1(fixture.owner,fixture.files)).toThrow();
 expect(()=>flowPublishedContentReceiptV1(fixture.owner,[...fixture.files,marker,marker])).toThrow();
});

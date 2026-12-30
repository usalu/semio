/** 📅️ Contract: a stored promotion record is read exactly when it is a fresh `Promoted` of the origin, the same in TypeScript, in an independent Python model and in Ajv; a worker publishes it atomically beside its verdict and only into a store that answers.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {publishReadyPromotedV1,READY_PROMOTED_POLICY_V1,readyPromotedOfV1} from "../🟦️.ts";
import type {StoreGateV1} from "../../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";

const here=join(import.meta.dir,".."),roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const valid=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Promoted"});
const gate=(access:"ok"|"stalled"):StoreGateV1=>({settle:async()=>access,open:()=>access==="ok",access:()=>access,text:()=>undefined,skip:()=>undefined});

test("every record is read as the vectors and the Python model say, and Ajv agrees on its shape",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🧬️schema","🔣️.json"),join(here,"..","..","🧬️schema","🔣️.json"),join(here,"🧪️vectors.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as unknown[];
 vectors.cases.forEach((row,index)=>{
  const got=readyPromotedOfV1(row.record,vectors.origin,vectors.nowMs);
  expect<unknown>(got,row.name).toEqual(row.expected);
  expect<unknown>(got,row.name).toEqual(model[index]);
  expect(valid(row.record),row.name).toBe(row.schemaValid);
 });
});

test("a worker publishes the record atomically into a store that answers, and nothing without a store or a promotion",async()=>{
 const store=mkdtempSync(join(tmpdir(),"ready-promoted-"));roots.push(store);
 const input={store,origin:"g1-m11",promotion:{digest:"b".repeat(64),promotedAtMs:5},behindSinceMs:null,nowMs:9000,gate:gate("ok")};
 expect(await publishReadyPromotedV1({...input,gate:gate("stalled")})).toBe(false);
 expect(await publishReadyPromotedV1({...input,store:undefined})).toBe(false);
 expect(await publishReadyPromotedV1({...input,promotion:undefined})).toBe(false);
 expect(await publishReadyPromotedV1(input)).toBe(true);
 const folder=join(store,"v1","origins","g1-m11"),record=JSON.parse(readFileSync(join(folder,READY_PROMOTED_POLICY_V1.name),"utf8")) as unknown;
 expect(readdirSync(folder)).toEqual([READY_PROMOTED_POLICY_V1.name]);
 expect(valid(record)).toBe(true);
 expect(record).toEqual({version:1,origin:"g1-m11",updatedMs:9000,promotedAtMs:5,digest:"b".repeat(64),behindSinceMs:null});
});

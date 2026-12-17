import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Ajv from "ajv";
import vectors from "./warden-attaches-vectors.json" with {type:"json"};
import vectorSchema from "./warden-attaches-vectors.schema.json" with {type:"json"};

const root=process.cwd();
const base=resolve(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const owner=await import(resolve(base,"📏️decision/🟦️.ts"));
const schema=JSON.parse(readFileSync(resolve(base,"🧬️schema/🔣️.json"),"utf8"));
const authored=JSON.parse(readFileSync(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"),"utf8"));
const sample=JSON.parse(readFileSync(resolve(import.meta.dir,"🗑️generated/host-capacity-observed-2026-12-16.json"),"utf8"));
const ajv=new Ajv({strict:false});

test("authored attach ceiling accepts the observed host and agrees with independent validators",()=>{
 expect(ajv.validate(vectorSchema,vectors)).toBe(true);
 const policy=owner.readHostCapacityPolicyV1(authored.hostCapacity);
 expect(policy.attaches.maximum).toBe(vectors.maximum);
 expect(sample.attachedImages).toBe(10);
 const hostValidator=ajv.compile({...schema,$ref:"#/definitions/Host"});
 expect(hostValidator(sample)).toBe(true);
 expect(owner.isHostCapacityV1("Host",sample)).toBe(true);
 expect(hostValidator({...sample,unknown:true})).toBe(false);
 expect(owner.isHostCapacityV1("Host",{...sample,unknown:true})).toBe(false);
 const db=new Database(":memory:");
 const query=db.query("SELECT CASE WHEN ?1 IS NOT NULL AND ?1 >= ?2 THEN 'attaches' ELSE NULL END AS reason");
 for(const row of vectors.cases){
  const host={...sample,attachedImages:row.count};
  expect(hostValidator(host)).toBe(true);
  expect(owner.isHostCapacityV1("Host",host)).toBe(true);
  expect(owner.softHostReasonV1(policy,host)??null).toBe(row.reason);
  expect((query.get(row.count,vectors.maximum) as {reason:string|null}).reason).toBe(row.reason);
 }
 db.close();
 for(const attaches of [undefined,{maximum:0},{maximum:32,extra:1}]) expect(()=>owner.readHostCapacityPolicyV1({...authored.hostCapacity,attaches})).toThrow();
});

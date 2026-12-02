/** 🧬️ Contract: a staged land policy is judged by the schema the same stage carries (else the live one), so a stage that adds a policy key and declares it in the schema lands; an undeclared key or a wrong shape still refuses.
 * @see ../../🪟️overlay/🟦️.ts
 * @see ../../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import type {LandChangesetV1} from "../../🟦️.ts";
import {landPolicyFileV1,landSchemaFileV1,landStagedPolicyV1} from "../../🪟️overlay/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const encode=(value:unknown):Uint8Array=>new TextEncoder().encode(JSON.stringify(value));
const staged=(add:Record<string,unknown>,extra:Record<string,unknown>):LandChangesetV1=>{
 const edited=structuredClone(schema) as {definitions:{Policy:{properties:Record<string,unknown>}}};
 Object.assign(edited.definitions.Policy.properties,extra);
 const bytes=new Map<string,Uint8Array>([[landPolicyFileV1,encode({...policy,...add})]]);
 if(Object.keys(extra).length)bytes.set(landSchemaFileV1,encode(edited));
 return {stage:{version:1,id:"s",lane:"l",title:"t",bases:{},deletes:[]},entries:[],bytes};
};
const ajv=new Ajv({strict:false,allowUnionTypes:true});

test("a staged policy is judged by the staged schema, the live one when none is staged, under the in-repo validator, Ajv and the Python oracle",()=>{
 for(const row of fixture.cases){
  const changeset=staged(row.add,row.schema);
  const verdict=(()=>{try{return landStagedPolicyV1(changeset)!==undefined;}catch(failure){expect(String(failure)).toContain("land-policy-invalid");return false;}})();
  expect(verdict,row.name).toBe(row.valid);
  const edited=structuredClone(schema) as {definitions:{Policy:{properties:Record<string,unknown>}}};
  Object.assign(edited.definitions.Policy.properties,row.schema);
  const check=ajv.compile({definitions:edited.definitions,$ref:"#/definitions/Policy"});
  expect(check({...policy,...row.add}),row.name).toBe(row.valid);
 }
 expect(landStagedPolicyV1({stage:{version:1,id:"s",lane:"l",title:"t",bases:{},deletes:[]},entries:[],bytes:new Map()})).toBeUndefined();
 if(spawnSync("python3",["-c","import jsonschema"],{encoding:"utf8"}).status!==0)return;
 const run=spawnSync("python3",[join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stdout+run.stderr).toBe("\n");expect(run.status).toBe(0);
});

/** 🧾️ Contract: the stub rows of the owner table that a wave hands to the computation equal the stubs built from scratch (the independent Python model in `./🐍️.py` derives them from the same cases) after every wave, and a wave rebuilds only the owners it replaced: an unchanged owner keeps the very same stub object, a dropped owner is gone, the object a wave received is never changed by a later wave.
 * @see ../../🧮️carry-rows/🟨️.mjs `stubRowsV1` */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import Ajv from "ajv";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {stubRowsV1} from "../../🧮️carry-rows/🟨️.mjs";
import cases from "./🔣️.json";
import schema from "./🧬️schema/🔣️.json";

const python=requireTestToolV1("python"),oracle=join(import.meta.dir,"🐍️.py");
const model=()=>{const run=spawnSync(python,["-I",oracle],{input:JSON.stringify(cases),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};

test("the cases are well formed",()=>{
 const ajv=new Ajv({allErrors:true,strict:false});
 expect(ajv.validate(schema,cases),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate(schema,{...cases,steps:[]})).toBe(false);
 expect(ajv.validate(schema,{...cases,initial:{a:{root:"a"}}})).toBe(false);
});

test("every wave hands over the stubs of a full rebuild and rebuilds only what it replaced",()=>{
 const expected=model();
 let owners:Record<string,any>=structuredClone(cases.initial),held=stubRowsV1(undefined,owners);
 expect(held.rows).toEqual(expected.initial);
 let rebuiltTotal=0;
 for(const[index,step]of cases.steps.entries()){
  const received=held.rows,previous={...held.rows},next={...owners};
  for(const name of step.remove)delete next[name];
  for(const[name,row]of Object.entries<any>(step.upsert))next[name]=structuredClone(row);
  owners=next;held=stubRowsV1(held,owners);
  expect(held.rows,step.name).toEqual(expected.steps[index].stubs);
  const rebuilt=Object.keys(held.rows).filter(name=>previous[name]!==held.rows[name]).sort();
  expect(rebuilt,step.name).toEqual(expected.steps[index].rebuilt.filter((name:string)=>Object.hasOwn(held.rows,name)));
  expect(held.rows,step.name+": a new object for every wave").not.toBe(received);
  expect(received,step.name+": the object of the last wave is untouched").toEqual(previous);
  rebuiltTotal+=rebuilt.length;
 }
 expect(rebuiltTotal).toBe(cases.steps.reduce((sum,step)=>sum+Object.keys(step.upsert).length,0));
});

test("a table that is not the one the rows came from is read in full",()=>{
 const first=stubRowsV1(undefined,{a:{root:"a",kind:"project",targets:{}}});
 const other=stubRowsV1(first,{b:{root:"b",kind:"project",targets:{}}});
 expect(Object.keys(other.rows)).toEqual(["b"]);
 expect(Object.keys(first.rows)).toEqual(["a"]);
});

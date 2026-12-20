/** 🌱️ Contract: `evolveToSchemaV1` fills defaults, drops unknown properties of closed objects and waives required root properties without default, exactly as the independent Python oracle does on every vector; the evolved value validates against the relaxed schema (Ajv, a third-party validator) where the strict schema refused the old value.
 * @see ../🟦️.ts, ./🐍️oracle.py */
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import Ajv from"ajv";
import{expect,test}from"bun:test";
import{evolveToSchemaV1}from"../🟦️.ts";
import vectors from"./🔣️.json"with{type:"json"};

const oracle=JSON.parse((()=>{const done=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️oracle.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});if(done.status!==0)throw Error(done.stderr);return done.stdout;})()) as readonly Readonly<{value:unknown;filled:string[];dropped:string[];waived:string[];required:string[]}>[];

test("every vector evolves exactly as the independent oracle says",()=>{
 vectors.cases.forEach((row,index)=>{
  const got=evolveToSchemaV1(row.schema,row.value),want=oracle[index]!;
  expect(got.value,row.name).toEqual(want.value);
  expect([...got.filled],row.name).toEqual(want.filled);
  expect([...got.dropped],row.name).toEqual(want.dropped);
  expect([...got.waived],row.name).toEqual(want.waived);
  expect(got.schema.required??[],row.name).toEqual(want.required.length===0&&row.schema.required===undefined?[]:want.required);
 });
});

test("a value that the strict schema refuses validates once evolved, and the input is never modified",()=>{
 const ajv=new Ajv({strict:false}),row=vectors.cases[2]!,before=JSON.stringify(row.value);
 expect(ajv.validate(row.schema,row.value)).toBe(false);
 const evolved=evolveToSchemaV1(row.schema,row.value);
 expect(ajv.validate(evolved.schema,evolved.value),JSON.stringify(ajv.errors)).toBe(true);
 expect(JSON.stringify(row.value)).toBe(before);
 const newer=vectors.cases[3]!;
 expect(ajv.validate(newer.schema,newer.value)).toBe(false);
 const dropped=evolveToSchemaV1(newer.schema,newer.value);
 expect(ajv.validate(dropped.schema,dropped.value)).toBe(true);
});

test("a nested required property without default is still refused by the validator",()=>{
 const row=vectors.cases[6]!,evolved=evolveToSchemaV1(row.schema,row.value);
 expect(new Ajv({strict:false}).validate(evolved.schema,evolved.value)).toBe(false);
});

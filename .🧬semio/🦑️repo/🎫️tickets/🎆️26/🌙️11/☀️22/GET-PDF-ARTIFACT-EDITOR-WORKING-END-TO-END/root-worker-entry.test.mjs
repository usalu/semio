import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import { test } from "node:test";
import assert from "node:assert/strict";
import { rootWorkerEntry, ROOT_WORKER_PATH } from "./root-worker-entry.mjs";
const cases=JSON.parse(await readFile(new URL("./root-worker-cases.json",import.meta.url)));
const schema=JSON.parse(await readFile(new URL("./root-worker-cases.schema.json",import.meta.url)));
const Ajv=createRequire(import.meta.url)("ajv"), validate=new Ajv().compile(schema);
test("neutral path fixture validates with AJV",()=>assert.ok(validate(cases),JSON.stringify(validate.errors)));
const origin="https://pdf.example.test", emitted=new Set(["/assets/worker-1.js"]);
test("same-origin emitted worker generates a root module entry",()=>{
 for(const path of cases.valid) assert.equal(rootWorkerEntry(origin,path,emitted),'import "/assets/worker-1.js";\n');
 assert.equal(ROOT_WORKER_PATH,"/semio-origin-worker.js");
});
test("unsafe, cross-origin and unbuilt paths fail closed",()=>{for(const path of cases.invalid)assert.throws(()=>rootWorkerEntry(origin,path,emitted),path)});
test("out3 emitted worker yields a syntactically valid entry",async()=>{
 const m=JSON.parse(await readFile(new URL("./🗑️generated/out3-offline-manifest.json",import.meta.url)));
 const found=m.assets.filter(a=>a.url.includes("plugin-module-store-")&&a.url.endsWith(".js"));assert.equal(found.length,1);
 const text=rootWorkerEntry(origin,found[0].url,new Set(m.assets.map(a=>a.url)));
 const result=spawnSync(process.execPath,["--input-type=module","--check"],{input:text,encoding:"utf8"});assert.equal(result.status,0,result.stderr);
});

test("changed emitted worker changes the stable entry bytes",()=>{
 const files=new Set(["/assets/a.js","/assets/b.js"]);assert.notEqual(rootWorkerEntry(origin,"/assets/a.js",files),rootWorkerEntry(origin,"/assets/b.js",files));
});

import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import assert from "node:assert/strict";
import { test } from "node:test";
import { receiptAliases } from "./offline-receipt-alias.mjs";
const base=new URL("./🗑️generated/out3/🔌️plugin-modules/📘️stdio-pdf/",import.meta.url), bytes=await readFile(new URL("🧾️receipt.json",base));
const m=JSON.parse(await readFile(new URL("./🗑️generated/out3-offline-manifest.json",import.meta.url))), cases=JSON.parse(await readFile(new URL("./offline-receipt-alias-cases.json",import.meta.url)));
const prefix="/"+["🔌️plugin-modules","📘️stdio-pdf"].map(encodeURIComponent).join("/")+"/";
const receipt={url:prefix+encodeURIComponent("🧾️receipt.json"),length:bytes.length,sha256:createHash("sha256").update(bytes).digest("hex")};
const cores=m.assets.filter(x=>x.url.startsWith(prefix)&&/\.core\d*\.wasm\.gz\.bin$/.test(x.url));
const schema=JSON.parse(await readFile(new URL("./offline-receipt-alias.schema.json",import.meta.url)));
const Ajv=createRequire(import.meta.url)("ajv"),validate=new Ajv().compile(schema);
const origin="https://pdf.example.test",policy=receiptAliases({origin,receipt,receiptBytes:bytes,cores}),core=cores[0];
test("real verified receipt admits only its exact component-tag aliases",()=>{
 assert.ok(validate(cases),JSON.stringify(validate.errors));assert.ok(cores.length>=1);
 assert.deepEqual(policy.resolve(origin+receipt.url),receipt);
 for(const row of cases.cases){const suffix=row.suffix.replaceAll("$TAG",policy.componentTag).replaceAll("$TAIL",policy.componentTag.slice(1));assert.deepEqual(policy.resolve(origin+core.url+suffix),row.accepted?core:null,row.name);}
 assert.equal(policy.resolve(origin+prefix+"unknown.core.wasm.gz.bin?h="+policy.componentTag),null);
 assert.equal(policy.resolve("https://other.example.test"+core.url+"?h="+policy.componentTag),null);
 assert.throws(()=>receiptAliases({origin,receipt:{...receipt,sha256:"0".repeat(64)},receiptBytes:bytes,cores}));
 assert.throws(()=>receiptAliases({origin,receipt:{...receipt,length:bytes.length-1},receiptBytes:bytes,cores}));
});
test("Python independently verifies receipt and compressed core hash domains",async()=>{
 const code="import hashlib,json,sys\nx=json.load(sys.stdin)\nfor k in ('receipt','core'):\n h=hashlib.sha256()\n with open(x[k],'rb') as f:\n  while True:\n   b=f.read(1048576)\n   if not b: break\n   h.update(b)\n print(h.hexdigest())";
 const coreName=decodeURIComponent(core.url.slice(prefix.length));const r=spawnSync("python3",["-c",code],{input:JSON.stringify({receipt:fileURLToPath(new URL("🧾️receipt.json",base)),core:fileURLToPath(new URL(coreName,base))}),encoding:"utf8"});assert.equal(r.status,0,r.stderr);const [rh,ch]=r.stdout.trim().split("\n");assert.equal(rh,receipt.sha256);assert.equal(ch,core.sha256);assert.notEqual(ch.slice(0,32),policy.componentTag);
});

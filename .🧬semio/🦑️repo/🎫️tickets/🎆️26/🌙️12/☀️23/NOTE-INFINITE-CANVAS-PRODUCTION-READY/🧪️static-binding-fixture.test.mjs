import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { webcrypto } from "node:crypto";
import Ajv from "ajv";
import { fixture, revisionA, revisionB } from "./🧪️static-binding-fixture.mjs";
const read=async n=>JSON.parse(await readFile(new URL(n,import.meta.url),"utf8"));const data=await read("./🧫️static-binding-browser.json"),schema=await read("./🧬️static-binding-browser.schema.json");const validate=new Ajv().compile(schema);assert(validate(data),JSON.stringify(validate.errors));const releases=fixture();
for(const name of ["A","B"]){const release=releases[name];new Function(release.worker);for(const row of release.inventory){const body=row.path==="/index.html"?release.index:row.path==="/bridge.js"?release.bridge:release.core;const bytes=Buffer.from(body);const digest=Buffer.from(await webcrypto.subtle.digest("SHA-256",bytes)).toString("hex");assert.equal(row.bytes,bytes.length);assert.equal(row.sha256,digest);assert(release.worker.includes(JSON.stringify(row)));}}
assert.notEqual(revisionA,revisionB);assert.equal(releases.A.core.toString(),data.coreA);assert.equal(releases.B.core.toString(),data.coreB);assert.equal(data.coreA.slice(3,7),data.range.response);assert.notEqual(releases.A.worker,releases.B.worker);console.log("fixture schema, source syntax, inventory digest and range oracle passed");

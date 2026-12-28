import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
const read=n=>JSON.parse(readFileSync(new URL(n,import.meta.url),"utf8"));
const f=read("🧫️brep-page-receive.json");assert.ok(new Ajv().validate(read("🧬️brep-page-receive.schema.json"),f));
for(const row of f.cases){const parts=row.pages.map(p=>Buffer.from(p,"hex")),whole=Buffer.concat(parts);let output=null;if(whole.length>=13&&whole.length<=f.maximumBytes&&!row.ownerChanges&&row.cancelAfter===null)output=whole;assert.equal(output?"complete":row.cancelAfter!==null?"cancelled":"refused",row.result,row.id);if(output)assert.equal(output.toString("hex"),row.expectedHex)}
console.log("Ajv/Node reference: cross-page exact bytes, cancellation, owner change and empty refusal passed");

import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
import Ajv from "ajv";
import {fromByteArray,toByteArray} from "base64-js";
const data=JSON.parse(readFileSync(".cache/svguri/tree/🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️uri/🧪️tests/🔣️.json","utf8"));const schema=JSON.parse(readFileSync(".cache/svguri/tree/🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️uri/🧪️tests/🧬️schema/🔣️.json","utf8"));const ajv=new Ajv({strict:true});const valid=ajv.compile(schema);assert.equal(valid(data),true,JSON.stringify(valid.errors));
const twin=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🚪️io/🔤️base64/🟦️.ts")).href);
for(const row of data.cases){const input=Uint8Array.from({length:row.size},(_,i)=>(i*17+3)&255);const external=fromByteArray(input);assert.equal(twin.base64StandardEncode(input),external,row.name);assert.equal(external.length,row.encodedLength,row.name);assert.equal(createHash("sha256").update(external).digest("hex"),row.sha256,row.name);if(row.encoded!==undefined)assert.equal(external,row.encoded,row.name);assert.deepEqual(toByteArray(external),input,row.name);}
console.log(`third-party base64-js and TypeScript twin: ${data.cases.length} vectors passed`);

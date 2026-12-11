import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import Ajv2020 from "ajv/dist/2020.js";
import { encodeClientFrame, decodeClientFrame, encodeServerFrame, decodeServerFrame } from "../../🚪️io/💾️binary/📡️wire/🟦️.ts";
const fixture=JSON.parse(await readFile(new URL("../🧫️fixtures/📦️original-wire/🔣️.json",import.meta.url),"utf8"));
const schema=JSON.parse(await readFile(new URL("../../📡️wire/🧬️original/🔣️.json",import.meta.url),"utf8"));
const ajv=new Ajv2020({strict:false});
const client=ajv.compile({...schema,$ref:"#/$defs/client"});const server=ajv.compile({...schema,$ref:"#/$defs/server"});
for(const row of fixture.client){const bytes=Uint8Array.from(Buffer.from(row.hex,"hex"));const {frame,lane}=decodeClientFrame(bytes);assert.deepEqual(frame,row.frame,row.name);assert.equal(client(frame),true,JSON.stringify(client.errors));assert.deepEqual(encodeClientFrame(frame,lane),bytes,row.name);}
for(const row of fixture.server){const bytes=Uint8Array.from(Buffer.from(row.hex,"hex"));const {frame,lane}=decodeServerFrame(bytes);assert.deepEqual(frame,row.frame,row.name);assert.equal(server(frame),true,JSON.stringify(server.errors));assert.deepEqual(encodeServerFrame(frame,lane),bytes,row.name);}
for(const hex of fixture.invalidClient)assert.throws(()=>decodeClientFrame(Uint8Array.from(Buffer.from(hex,"hex"))));
for(const hex of fixture.invalidServer)assert.throws(()=>decodeServerFrame(Uint8Array.from(Buffer.from(hex,"hex"))));
console.log("original wire fixture passed");

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import Ajv from "ajv";
import { selectOnlineCoreV1, stalledFirstRequestV1, verifyObservedOnlineCandidateV1 } from "./online-fallback-dec30.mjs";
const f=JSON.parse(await readFile(new URL("./online-fallback-dec30.json",import.meta.url),"utf8"));
const manifest=()=>({schema:"semio.release/v1",kind:"release",version:f.version,entry:f.entry,files:[{path:f.core,bytes:f.bytes,sha256:f.sha256,start:true}]});
test("requires one pinned production startup core",async()=>{
 const schema=JSON.parse(await readFile(new URL("./online-fallback-dec30.schema.json",import.meta.url),"utf8"));assert.equal(new Ajv().validate(schema,f),true);
 const selected=selectOnlineCoreV1(manifest(),f.origin,f.version);assert.equal(selected.file.path,f.core);assert.equal(selected.pin.version,f.version);
 verifyObservedOnlineCandidateV1(manifest(),f.origin,selected);
 assert.throws(()=>verifyObservedOnlineCandidateV1({...manifest(),files:[{...manifest().files[0],sha256:"c".repeat(64)}]},f.origin,selected),/startup core changed/);
 assert.throws(()=>verifyObservedOnlineCandidateV1({...manifest(),entry:"assets/other.js"},f.origin,selected),/entry changed/);
 assert.throws(()=>selectOnlineCoreV1({...manifest(),kind:"preview"},f.origin,f.version),/production release/);
 assert.throws(()=>selectOnlineCoreV1({...manifest(),version:"c".repeat(64)},f.origin,f.version),/version changed/);
 assert.throws(()=>selectOnlineCoreV1({...manifest(),files:[]},f.origin,f.version),/one startup core/);
 assert.throws(()=>selectOnlineCoreV1({...manifest(),files:[{...manifest().files[0],start:false}]},f.origin,f.version),/Invalid startup core/);
 assert.throws(()=>selectOnlineCoreV1({...manifest(),files:[...manifest().files,...manifest().files]},f.origin,f.version),/one startup core/);
});
test("only the first exact core request stalls; release admits later requests",async()=>{
 const core=selectOnlineCoreV1(manifest(),f.origin,f.version),events=[],gate=stalledFirstRequestV1(core.url);
 const route=url=>({request:()=>({url:()=>url}),abort:async()=>events.push("abort"),continue:async()=>events.push("continue")});
 const first=gate.handle(route(core.url));await gate.entered;assert.deepEqual(events,[]);
 await gate.handle(route(f.origin+"unrelated"));await gate.handle(route(core.url+"?v=2"));assert.deepEqual(events,["continue","continue"]);
 gate.release();gate.release();await first;assert.deepEqual(events,["continue","continue","abort"]);assert.equal(gate.count(),2);
});

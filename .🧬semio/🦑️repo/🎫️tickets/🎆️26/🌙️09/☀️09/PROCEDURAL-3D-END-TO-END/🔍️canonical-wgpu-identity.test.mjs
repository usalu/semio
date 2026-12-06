import { test } from "bun:test";
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧬️schema/wgpu-ready.json";
import cases from "./wgpu-prepared-record-cases.json";
import activationCases from "./canonical-component-activation-cases.json";
import { validateWgpuIdentity, validateWgpuWitness, parsePreparedWgpuRecord, rendererRoute, requireCanonicalComponentActivation } from "./🔍️canonical-wgpu-identity.mjs";

test("identity and witness reject stale and substituted evidence", () => {
  const base = { pid: 42, after: 10000, expectedPort: 6118, port: 6118, logModified: 12000, log: "WGPU browser ready: http://127.0.0.1:6118/?plugin=generation3d\n", listenerPids: [42], process: {pid:42,startMs:10000} };
  using db = new Database(":memory:");
  for (const [patch, expected] of [[{},true],[{listenerPids:[43]},false],[{listenerPids:[42,43]},false],[{port:6119},false],[{logModified:9999},false],[{log:"old"},false],[{process:{pid:42,startMs:8000}},false]]) {
    const input={...base,...patch};
    const oracle=Boolean(db.query("select ? = ? and ? = ? and ? >= ? and ? >= ? and ? = 1 and ? = ? as ok").get(input.port,6118,input.listenerPids[0],input.pid,input.logModified,input.after,input.process.startMs,input.after-1000,input.listenerPids.length,input.log,base.log).ok);
    assert.equal(oracle,expected);
    if(expected) assert.doesNotThrow(()=>validateWgpuIdentity(input)); else assert.throws(()=>validateWgpuIdentity(input));
  }
  const witness={kind:"wgpu-renderer-current-source-witness",current:true,id:"run-1",started:11000,finished:12000,files:{"semio-renderer-wgpu-component_bg.wasm":"a".repeat(64),"semio-renderer-wgpu-component.js":"b".repeat(64)}};
  assert.doesNotThrow(()=>validateWgpuWitness(witness,"run-1",10000,witness.files));
  for (const change of [{current:false},{id:"old"},{started:9999},{files:{}},{finished:10500}]) assert.throws(()=>validateWgpuWitness({...witness,...change},"run-1",10000,witness.files));
});


test("prepared renderer record has exact selected identity and hashes", () => {
  const files={"semio-renderer-wgpu-component_bg.wasm":"a".repeat(64),"semio-renderer-wgpu-component.js":"b".repeat(64)};
  const value={version:1,sourceDigest:"c".repeat(64),sourceRoot:"/snapshot",renderer:"/product",files};
  const line="WGPU prepared source: "+JSON.stringify(value);
  assert.deepEqual(parsePreparedWgpuRecord(line,value.sourceDigest,"/snapshot","/product"),value);
  for(const log of ["",line+"\n"+line,"WGPU prepared source: {}"])assert.throws(()=>parsePreparedWgpuRecord(log,value.sourceDigest,"/snapshot","/product"));
  for(const patch of [{sourceDigest:"d".repeat(64)},{sourceRoot:"/other"},{renderer:"/other"},{files:{}},{extra:true}])assert.throws(()=>parsePreparedWgpuRecord("WGPU prepared source: "+JSON.stringify({...value,...patch}),value.sourceDigest,"/snapshot","/product"));
});


test("language-neutral prepared identity cases agree with SQLite", () => {
  const row={version:1,sourceDigest:"c".repeat(64),sourceRoot:"/snapshot",renderer:"/product",files:{"semio-renderer-wgpu-component_bg.wasm":"a".repeat(64),"semio-renderer-wgpu-component.js":"b".repeat(64)}};
  const log="WGPU prepared source: "+JSON.stringify(row);
  using db=new Database(":memory:");
  for(const item of cases.cases){
    const oracle=Boolean(db.query("select ? = ? and ? = ? and ? = ? as ok").get(item.digest,row.sourceDigest,item.root,row.sourceRoot,item.renderer,row.renderer).ok);
    assert.equal(oracle,item.expected,item.name);
    if(item.expected) assert.doesNotThrow(()=>parsePreparedWgpuRecord(log,item.digest,item.root,item.renderer));
    else assert.throws(()=>parsePreparedWgpuRecord(log,item.digest,item.root,item.renderer));
  }
});


test("prepared record agrees with the shared schema under Ajv", () => {
  const valid=new Ajv({strict:false}).compile(schema);
  const row={version:1,sourceDigest:"c".repeat(64),sourceRoot:"/snapshot",renderer:"/product",files:{"semio-renderer-wgpu-component_bg.wasm":"a".repeat(64),"semio-renderer-wgpu-component.js":"b".repeat(64)}};
  const variants=[[row,true],[{...row,files:{...row.files,"snippets/one/a #?.js":"d".repeat(64)}},true],[{...row,files:{...row.files,"snippets/../evil.js":"d".repeat(64)}},false],[{...row,files:{...row.files,"snippets//evil.js":"d".repeat(64)}},false],[{...row,files:{...row.files,"snippets/a\\evil.js":"d".repeat(64)}},false],[{...row,sourceRoot:"/"+"a".repeat(255)},true],[{...row,sourceRoot:"/"+"a".repeat(256)},false],[{...row,renderer:"/"+"a".repeat(256)},false],[{...row,version:2},false],[{...row,sourceDigest:"C".repeat(64)},false],[{...row,files:{...row.files,extra:"a".repeat(64)}},false],[{...row,files:{"semio-renderer-wgpu-component.js":"b".repeat(64)}},false],[{...row,extra:true},false]];
  for(const [value,expected] of variants){
    assert.equal(valid(value),expected);
    const parse=()=>parsePreparedWgpuRecord("WGPU prepared source: "+JSON.stringify(value));
    if(expected)assert.doesNotThrow(parse);else assert.throws(parse);
  }
  const full={...row,files:{...row.files,...Object.fromEntries(Array.from({length:2046},(_,i)=>["snippets/"+i+".js","d".repeat(64)]))}};
  assert.equal(valid(full),true);assert.doesNotThrow(()=>parsePreparedWgpuRecord("WGPU prepared source: "+JSON.stringify(full)));
  const tooMany={...full,files:{...full.files,"snippets/extra.js":"d".repeat(64)}};
  assert.equal(valid(tooMany),false);assert.throws(()=>parsePreparedWgpuRecord("WGPU prepared source: "+JSON.stringify(tooMany)));
  assert.equal(rendererRoute("snippets/one/a #?.js"),"/renderer-modules/wgpu/snippets/one/a%20%23%3F.js");
  const relative={...row,sourceRoot:"relative"};
  assert.equal(valid(relative),true);
  assert.throws(()=>parsePreparedWgpuRecord("WGPU prepared source: "+JSON.stringify(relative)));
});

test("canonical component wire proof binds the receipt to the selected bytes", () => {
  using db = new Database(":memory:");
  for (const row of activationCases.cases) {
    const componentDigest = activationCases.componentDigests[row.component];
    const supportDigest = row.support === null ? undefined : activationCases.supportDigests[row.support];
    const receipt = row.receipt === "qualified" ? activationCases.qualifiedDigest : activationCases.componentDigests[row.receipt];
    const oracle = db.query(`select case
      when ?1 = 'react' then ?2 = ?3
      when ?4 = 'selected' and ?5 = 'selected' then ?2 = ?6
      else 0 end as accepted`).get(row.renderer, receipt, componentDigest, row.component, row.support, activationCases.qualifiedDigest);
    assert.equal(Boolean(oracle.accepted), row.accepted, row.name);
    const read = () => requireCanonicalComponentActivation(row.renderer, "procedural", receipt, componentDigest, supportDigest);
    if (row.accepted) assert.doesNotThrow(read, row.name);
    else assert.throws(read, /Activation digest differs: procedural/, row.name);
  }
});

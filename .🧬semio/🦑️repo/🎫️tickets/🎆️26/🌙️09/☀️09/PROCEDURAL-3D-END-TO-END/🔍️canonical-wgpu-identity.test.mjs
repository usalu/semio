import { test } from "bun:test";
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { validateWgpuIdentity, validateWgpuWitness } from "./🔍️canonical-wgpu-identity.mjs";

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

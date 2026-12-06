/** 🌊 Checks the source-bound Rust output actor without a scheduler or remote submission. */
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { createInterface } from "node:readline";
import { once } from "node:events";

const [binary, fixture, protocol, checkpointFixture = new URL("./fleet-output-checkpoints.json", import.meta.url)] = process.argv.slice(2);
const {version, nonce, cases} = JSON.parse(readFileSync(fixture, "utf8"));
const {argument, definitions} = JSON.parse(readFileSync(protocol, "utf8"));
const acceptedFields = definitions.accepted.required.slice().sort();
assert.equal(definitions.accepted.additionalProperties, false);
const checkpoints = acceptedFields.includes("checkpoint") ? JSON.parse(readFileSync(checkpointFixture, "utf8")) : undefined;
assert.equal(version, 1);
assert.equal(argument, "--native-fleet-output-stream");
const encode = value => JSON.stringify(value) + "\n";
function exchange(rows) {
  const result = spawnSync(binary, [argument], { input: rows.map(encode).join(""), timeout: 5000, maxBuffer: 256 * 1024, encoding: "utf8" });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  return [result.status, result.stdout.trim().split("\n").filter(Boolean).map(JSON.parse)];
}
for (const test of cases) {
  const [status, [ready, ...rows]] = exchange([{nonce}, ...test.frames.map(frame => ({chunk:frame.raw ?? JSON.stringify(frame)}))]);
  assert.equal(status, 0, test.name);
  assert.deepEqual(ready, {ready:true});
  const accepted = rows.filter(row => row.accepted);
  assert.equal(accepted.map(row => row.text).join(""), test.expected.streamed, test.name);
  assert.equal(accepted.at(-1)?.offset ?? 0, test.expected.bytes, test.name);
  if (checkpoints !== undefined) {
    assert.deepEqual(accepted.map(response => response.checkpoint), checkpoints[test.name], test.name);
  }
  for (const [index, response] of accepted.entries()) {
    assert.deepEqual(Object.keys(response).sort(), acceptedFields);
    assert.equal(response.index, index + 1);
    assert.equal(response.origin, test.frames[index].origin);
  }
  for (const refused of rows.filter(row => !row.accepted)) assert.deepEqual(refused,{accepted:false,ended:true});
}
assert.deepEqual(exchange([{nonce:"bad"}]), [2,[]]);
assert.deepEqual(exchange([{nonce},{chunk:"x".repeat(200000)}]), [2,[{ready:true}]]);
const actor = spawn(binary,[argument],{stdio:["pipe","pipe","inherit"],signal:AbortSignal.timeout(5000)});
const settled = once(actor,"exit");
const lines = createInterface({input:actor.stdout})[Symbol.asyncIterator]();
const read = async () => JSON.parse((await lines.next()).value);
try {
  actor.stdin.write(encode({nonce}));
  assert.deepEqual(await read(),{ready:true});
  actor.stdin.write(encode({chunk:JSON.stringify({version,nonce,index:0,offset:0,origin:"worker",data:"eA==",last:false})}));
  const live = {accepted:true,ended:false,index:1,offset:1,origin:"worker",text:"x"};
  assert.deepEqual(await read(),checkpoints === undefined ? live : {...live, checkpoint:{pending:[], started:true}});
  actor.stdin.end();
  assert.deepEqual(await settled,[0,null]);
} finally {
  await lines.return();
  if(actor.exitCode === null) actor.kill();
}
console.log(`SEMIO_LINUX_NATIVE_FLEET_OUTPUT_PASS vectors=${cases.length} invalid=2 live=1`);

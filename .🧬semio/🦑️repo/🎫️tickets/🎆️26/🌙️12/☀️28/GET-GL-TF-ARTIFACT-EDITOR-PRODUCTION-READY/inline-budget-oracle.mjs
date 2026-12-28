import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import base64 from "base64-js";

const nativeArgs = [];
const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
for (const { name, uri, resourceLimit, accepted, decoded, payloadValid = true } of fixture.inlineBudgets) {
  const source = Buffer.concat([Buffer.from(fixture.utf8Bom), Buffer.from(JSON.stringify({ uri }))]);
  assert.equal(JSON.parse(new TextDecoder().decode(source)).uri, uri, name);
  const comma = uri.indexOf(",");
  const payload = uri.slice(comma + 1);
  let bytes;
  let valid = true;
  try {
    bytes = uri.slice(0, comma).endsWith(";base64")
      ? base64.toByteArray(payload.replace(/\s/g, ""))
      : Buffer.from(decodeURIComponent(payload), "utf8");
  } catch (error) {
    assert.ok(error instanceof URIError, name);
    valid = false;
    bytes = [];
  }
  assert.equal(valid, payloadValid, name);
  assert.equal(Buffer.byteLength(uri) + bytes.length <= resourceLimit, accepted, name);
  if (accepted) assert.deepEqual(Array.from(bytes), decoded, name);
  const nativeOutcome = !accepted ? "over" : !valid ? "invalid" : Buffer.from(bytes).toString("hex");
  nativeArgs.push(uri, String(resourceLimit - Buffer.byteLength(uri)), nativeOutcome);
}
console.log(fixture.inlineBudgets.length + " inline budgets matched base64-js and the URL codec");

if (process.argv[3]) {
  const native = spawnSync(process.argv[3], nativeArgs, { stdio: "inherit" });
  if (native.error) throw native.error;
  assert.equal(native.status, 0);
}

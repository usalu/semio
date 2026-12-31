import { toByteArray } from "base64-js";
import { strict as assert } from "node:assert";

const fixture = await Bun.file(process.argv[2]).json();
const fnv = (bytes: Uint8Array) => {
  let value = 0xcbf29ce484222325n;
  for (const byte of bytes) value = BigInt.asUintN(64, (value ^ BigInt(byte)) * 0x100000001b3n);
  return value.toString(16).padStart(16, "0");
};
for (const item of [fixture, fixture.second, fixture.replacement]) {
  const owner = fnv(Buffer.from(item.window + "\0" + fixture.surface + "/framework.scene.content"));
  const bytes = Buffer.from(item.payload);
  assert.equal(item.resource, `framework.resource.v1.${owner}.${fnv(bytes)}.${bytes.length}`);
  const frame = Buffer.from(item.frame);
  const boundary = frame.indexOf(10);
  const [key, count] = frame.subarray(0, boundary).toString().split(" ");
  assert.equal(key, item.resource + ".1");
  assert.equal(Number(count), frame.length - boundary - 1);
  const record = JSON.parse(frame.subarray(boundary + 1).toString());
  assert.deepEqual([...toByteArray(record.image.base64)], item === fixture ? [1, 2, 3] : [4, 5, 6]);
}
assert.equal(fixture.imageId, fixture.second.imageId);
assert.notEqual(fixture.resource, fixture.second.resource);
assert.notEqual(fixture.resource, fixture.replacement.resource);
console.log("carrier fixture: owner, digest, byte framing, same image id and base64 oracle passed");

import assert from "node:assert/strict";
import fs from "node:fs";

const root = new URL(".", import.meta.url);
const vectors = JSON.parse(fs.readFileSync(new URL("selected-media-submit-vectors.json", root)));

function encode(value, validate = true) {
  const output = [37];
  function unsigned(number) {
    number = BigInt(number);
    do {
      const digit = Number(number & 127n);
      number >>= 7n;
      output.push(digit | (number ? 128 : 0));
    } while (number);
  }
  function text(input) {
    const bytes = Buffer.isBuffer(input) ? input : Buffer.from(input);
    unsigned(bytes.length);
    output.push(...bytes);
  }
  unsigned(value.seq);
  text(value.port);
  text(value.document);
  unsigned(value.revision);
  output.push(value.checkpoint === null ? 0 : 1);
  if (value.checkpoint !== null) text(value.checkpoint);
  output.push(value.selector === null ? 0 : 1);
  if (value.selector !== null) {
    const { kind, id, canonicalRevision } = value.selector;
    if (validate) {
      assert.equal(value.checkpoint, null);
      assert.equal(kind, "attachment");
      const bytes = Buffer.from(id);
      assert.ok(bytes.length > 0 && bytes.length <= 4096 && bytes.toString("utf8") === id);
      assert.ok(Array.isArray(canonicalRevision) && canonicalRevision.length === 32);
      assert.ok(canonicalRevision.every(byte => Number.isInteger(byte) && byte >= 0 && byte <= 255));
    }
    text(id);
    output.push(...canonicalRevision);
  }
  return Buffer.from(output);
}

const baseline = vectors.valid.find(row => row.name === "attachment");
for (const { overrides, selectorOverrides } of vectors.invalidArguments) {
  const candidate = { ...baseline, ...overrides, selector: { ...baseline.selector, ...selectorOverrides } };
  assert.throws(() => encode(candidate));
}
const selected = encode(baseline);
const native = encode(vectors.valid[0]);
const unchecked = (selector, checkpoint = null) =>
  encode({ ...baseline, checkpoint, selector: { ...baseline.selector, ...selector } }, false);
const invalid = {
  "unknown-tag": Buffer.concat([native.subarray(0, -1), Buffer.from([2])]),
  "truncated-revision": selected.subarray(0, -1),
  "trailing-byte": Buffer.concat([selected, Buffer.from([0])]),
  "invalid-utf8": unchecked({ id: Buffer.from([255]) }),
  "empty-id": unchecked({ id: "" }),
  "oversize-id": unchecked({ id: "x".repeat(4097) }),
  "checkpoint-and-selector": unchecked({}, "cp"),
};
assert.deepEqual(Object.keys(invalid), vectors.invalidWire);
const trace = {
  valid: vectors.valid.map(row => ({ ...row, hex: encode(row).toString("hex") })),
  invalid: Object.entries(invalid).map(([name, bytes]) => ({ name, hex: bytes.toString("hex") })),
  authority: vectors.authority,
};
const generated = new URL("🗑️generated/selected-media/", root);
fs.mkdirSync(generated, { recursive: true });
fs.writeFileSync(new URL("wire.json", generated), JSON.stringify(trace));
console.log(`${trace.valid.length} accepted encodings, ${vectors.invalidArguments.length} invalid inputs, ${trace.invalid.length} malformed frames`);

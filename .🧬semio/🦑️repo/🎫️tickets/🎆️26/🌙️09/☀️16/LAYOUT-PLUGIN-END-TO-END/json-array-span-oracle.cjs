const assert = require("node:assert/strict");
const fs = require("node:fs");
const fixture = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const bytes = Buffer.from(fixture.wire);
const values = JSON.parse(fixture.wire);
assert.equal(values.length, fixture.spans.length);
for (let i = 0; i < values.length; i++) {
  const span = fixture.spans[i];
  assert.deepEqual(JSON.parse(bytes.subarray(span[0], span[1]).toString("utf8")), values[i]);
}
for (const wire of fixture.invalid) {
  if (wire.includes("\\uD800")) {
    const value = JSON.parse(wire)[0];
    assert.equal(value.charCodeAt(0), 0xD800);
  } else {
    assert.throws(() => JSON.parse(wire), SyntaxError);
  }
}
process.stdout.write("array span independent oracle passed\n");

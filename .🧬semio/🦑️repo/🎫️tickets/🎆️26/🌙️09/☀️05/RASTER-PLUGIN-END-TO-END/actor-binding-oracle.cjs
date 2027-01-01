const assert = require("node:assert/strict");
const fs = require("node:fs");
const isEqual = require("lodash-es/isEqual.js").default;

const fixture = fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/🧩️binding.json", "utf8");
const { instance, expectedHex } = JSON.parse(fixture);
const generation = BigInt(fixture.match(/"generation":\s*(\d+)/u)[1]);
const encode = (epoch, id) => {
  const token = Buffer.alloc(32);
  token.writeBigUInt64BE(epoch);
  token.writeUInt32BE(id, 8);
  return token;
};
const exact = encode(generation, instance);
assert.equal(exact.toString("hex"), expectedHex);
const endpoint = { uri: "actor://ordinary", token: exact };
assert.ok(isEqual(endpoint, { uri: endpoint.uri, token: encode(generation, instance) }));
assert.ok(!isEqual(endpoint, { uri: endpoint.uri, token: encode(generation + 1n, instance) }));
assert.ok(!isEqual(endpoint, { uri: "actor://another", token: exact }));
console.log("Shared actor binding bytes and exact endpoint reference cases passed");

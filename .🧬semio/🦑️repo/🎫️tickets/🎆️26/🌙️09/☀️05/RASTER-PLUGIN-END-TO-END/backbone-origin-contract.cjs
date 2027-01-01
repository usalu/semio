const fs = require('node:fs');
const assert = require('node:assert/strict');
const fixture = JSON.parse(fs.readFileSync('🧰️framework/🔨️modules/🎠️kernel/📤️return/📦️content/💌️message/🧪️tests/🧬️backbone-origin.json', 'utf8'));
const valid = text => typeof text === 'string' && /^(0|[1-9][0-9]{0,19})$/.test(text) && BigInt(text) <= (1n << 64n) - 1n;
for (const value of fixture.validDecimals) assert.equal(valid(value), true, value);
for (const value of fixture.invalidDecimals) assert.equal(valid(value), false, value);
for (const row of fixture.cases) if (row.origin !== null) {
  assert.equal(valid(row.origin.operation), true);
  assert.equal(valid(row.origin.admissionGeneration), true);
  const encoded = JSON.stringify(row.origin);
  assert.deepEqual(JSON.parse(encoded), row.origin);
}
const kernel = fs.readFileSync('🧰️framework/🔨️modules/🎠️kernel/🦀️.rs', 'utf8');
const shape = fs.readFileSync('🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🎠️kernel/🦀️.rs', 'utf8');
const wit = fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/📜️effects.wit', 'utf8');
for (const text of [kernel, shape]) { assert.match(text, /struct BackboneEffectOrigin/); assert.match(text, /origin:\s*Option<BackboneEffectOrigin>/); }
assert.match(wit, /origin:\s*option<backbone-effect-origin>/);
const guest = fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs', 'utf8');
const host = fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔗️wit-bindings/🔀️conversion/🦀️.rs', 'utf8');
const cursor = fs.readFileSync('🧰️framework/🔨️modules/🎠️kernel/📤️return/📦️content/💌️message/🦀️.rs', 'utf8');
const transport = fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/⚡️effects/💾️storage-capabilities-backbone-and-metrics/🦀️.rs', 'utf8');
assert.match(guest, /origin:\s*origin\.map\(\|value\|/);
assert.match(host, /origin:\s*inner\.origin\.map\(\|value\|/);
assert.match(cursor, /if origin\.is_some\(\)/);
assert.match(transport, /transport\.send\(uri, payload, origin\)/);
console.log('origin fixture decimal boundaries and kernel/JSON/WIT declarations agree');

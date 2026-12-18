import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../..");
const require = createRequire(join(root, "package.json"));
const Ajv = require("ajv");
const equal = require("lodash/isEqual");
const directory = join(root, "🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧵️retained/🎯️focus-ack");
const schema = await Bun.file(join(directory, "🧬️schema/🔣️.json")).json();
const cases = await Bun.file(join(directory, "🧪️tests/🧫️fixtures/🔣️cases.json")).json();
const validate = new Ajv().compile(schema);
assert(validate(cases), JSON.stringify(validate.errors));
const validateSequence = new Ajv().compile(schema.$defs.sequence);
for (const value of ["0", "9", "18446744073709551615"]) assert(validateSequence(value), value);
for (const value of ["00", "-1", "18446744073709551616", "99999999999999999999"]) assert(!validateSequence(value), value);
const max = (1n << 64n) - 1n;
function validAddress(a: any) {
  return BigInt(a.activation) <= max && BigInt(a.guestLifetime) <= max && BigInt(a.viewSequence) <= max;
}
for (const law of cases) {
  let current: any = null, requested = false, failed = false, receipt: any = null, installed: any = null;
  const retired = new Set<string>();
  const sequences = new Map<string, bigint>();
  const owner = (a: any) => a.activation + "/" + a.instance + "/" + a.guestLifetime;
  for (const event of law.events) {
    const address = event.address ?? event.resolution?.address;
    assert(validAddress(address), law.name + ": invalid u64");
    if (event.resolution) assert(BigInt(event.resolution.treeRevision) <= max);
    switch (event.kind) {
      case "focus":
        if (retired.has(owner(address))) break;
        const scope = owner(address) + "/" + address.surface;
        if (sequences.has(scope) && BigInt(address.viewSequence) <= sequences.get(scope)!) break;
        sequences.set(scope, BigInt(address.viewSequence));
        current = address; requested = false; failed = false; receipt = null; installed = null; break;
      case "retire":
        retired.add(owner(address));
        if (current && owner(current) === owner(address)) { current = null; requested = false; receipt = null; installed = null; }
        break;
      case "request":
        if (equal(current, address) && !failed) requested = true;
        break;
      case "failed":
      case "cancelled":
        if (equal(current, address)) { failed = true; receipt = null; installed = null; }
        break;
      case "resolved":
        if (requested && !failed && equal(current, address)) receipt = event.resolution;
        break;
      case "installed":
        if (requested && !failed && equal(current, address)) installed = event.resolution;
        break;
      case "dispatch": {
        const actual = !!current && current.window !== null && requested && !failed && equal(current, address) && !!receipt && !!installed && equal(receipt, installed) && receipt.treeRevision === event.treeRevision;
        assert.equal(actual, event.allowed, law.name);
        break;
      }
    }
  }
}
console.log(`PASS ${cases.length} focus acknowledgement causal vectors (Ajv + Lodash)`);

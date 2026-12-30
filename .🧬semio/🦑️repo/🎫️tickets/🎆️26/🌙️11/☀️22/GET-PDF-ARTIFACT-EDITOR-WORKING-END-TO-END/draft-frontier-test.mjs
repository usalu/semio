import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const fixture = JSON.parse(readFileSync(new URL("./draft-frontier-cases.json", import.meta.url), "utf8"));
const Ajv = createRequire(process.cwd() + "/package.json")("ajv");
const validate = new Ajv().compile(JSON.parse(readFileSync(new URL("./draft-frontier.schema.json",import.meta.url))));
assert.ok(validate(fixture), JSON.stringify(validate.errors));
const same = (a,b) => a[0] === b[0] && a[1] === b[1];
function fold(base, current, receipts) {
  let frontier = base;
  if (!receipts.length) return base[0];
  for (const receipt of receipts) {
    if (!same(frontier, receipt.base)) return base[0];
    frontier = receipt.published;
  }
  return same(frontier,current) ? frontier[0] : base[0];
}
for (const c of fixture.cases) assert.equal(fold(c.base,c.current,c.receipts),c.expect,c.id);
console.log("contiguous exact receipt frontier: " + fixture.cases.length + " cases");

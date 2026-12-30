import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { validOcrCustody, admitOcrCustody } from "./ocr-custody.mjs";
const {base,cases} = JSON.parse(readFileSync(new URL("./ocr-custody-vectors.json",import.meta.url), "utf8"));
for (const row of cases) {
  const claim = {...base,...row.patch,geometry:{...base.geometry,...row.geometryPatch}};
  assert.equal(admitOcrCustody(claim,base),row.accept,row.name);
}
assert.ok(validOcrCustody(JSON.parse(JSON.stringify(base))));
assert.equal(admitOcrCustody({...base,other:1},base),false);
assert.equal(admitOcrCustody({...base,geometry:{...base.geometry,pixelToPage:[NaN,0,0,1,0,0]}},base),false);
console.log(cases.length + " custody implementation vectors passed");

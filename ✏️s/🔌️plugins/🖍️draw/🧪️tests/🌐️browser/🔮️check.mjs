/** 🧪️ Exercises neutral PDF oracle refusal and content-change laws through independent rasterization. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { assertPdfDifference, assertPdfPainting } from "./🔮️oracle.mjs";
const fixture = JSON.parse(readFileSync(new URL("./🔮️cases.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("./📐️oracle.json", import.meta.url), "utf8"));
const validate = new Ajv({ strict: true, allErrors: true }).compile(schema);
assert(validate(fixture), JSON.stringify(validate.errors));
const schemaCases = JSON.parse(readFileSync(new URL("./🔮️schema-cases.json", import.meta.url), "utf8"));
assert.equal(schemaCases.schema, "semio.draw.pdf-oracle-schema-cases.v1");
for (const test of schemaCases.cases) {
  const candidate = structuredClone(fixture);
  if (test.replace !== undefined) candidate.cases[test.index] = structuredClone(candidate.cases[test.replace]);
  if (test.set) Object.assign(candidate.cases[test.index], test.set);
  if (test.delete) delete candidate.cases[test.index][test.delete];
  if (test.copyRightFromLeft) candidate.cases[test.index].right = structuredClone(candidate.cases[test.index].left);
  if (test.copyLeftFrom !== undefined) candidate.cases[test.index].left = structuredClone(candidate.cases[test.copyLeftFrom].left);
  assert.equal(validate(candidate), false, `Schema accepted ${test.name}`);
}
const document = page => {
  const stream = page.rectangles.map(rectangle => rectangle.join(" ") + " re f").join("\n");
  const objects = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>", "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Resources << >> /Contents 4 0 R >>", "<< /Length " + Buffer.byteLength(stream) + " >>\nstream\n" + stream + "\nendstream", "<< /Title (" + page.title + ") >>"];
  let pdf = "%PDF-1.4\n";
  const offsets = [0];
  for (const [index, object] of objects.entries()) {
    offsets.push(Buffer.byteLength(pdf));
    pdf += (index + 1) + " 0 obj\n" + object + "\nendobj\n";
  }
  const xref = Buffer.byteLength(pdf);
  pdf += "xref\n0 6\n0000000000 65535 f \n" + offsets.slice(1).map(offset => String(offset).padStart(10, "0") + " 00000 n \n").join("") + "trailer\n<< /Size 6 /Root 1 0 R /Info 5 0 R >>\nstartxref\n" + xref + "\n%%EOF\n";
  return Buffer.from(pdf);
};
let passed = 0;
for (const row of fixture.cases) {
  if (row.name === "metadata only") {
    assert.deepEqual(row.left.rectangles, row.right.rectangles);
    assert.notEqual(row.left.title, row.right.title);
  }
  if (row.name === "empty page") assert.equal(row.left.rectangles.length, 0);
  const left = row.malformed ? Buffer.from("invalid PDF") : document(row.left);
  if (row.relation === "refuse") await assert.rejects(() => assertPdfPainting(left, 1));
  else {
    const right = document(row.right);
    if (row.name === "same PDF") assert.deepEqual(left, right);
    else assert.notDeepEqual(left, right, "Metadata and geometry cases must differ in source bytes");
    const before = await assertPdfPainting(left, 1);
    const after = await assertPdfPainting(right, 1);
    if (row.relation === "same") {
      assert.equal(before.digest, after.digest);
      assert.throws(() => assertPdfDifference(before, after));
    } else assert(assertPdfDifference(before, after).changedPixels > 0);
  }
  console.log("[draw-pdf-oracle] passed: " + row.name);
  passed++;
}
assert.equal(passed, 5);
console.log("[draw-pdf-oracle] 5 passed");

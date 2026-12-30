import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const plugin = pathToFileURL(resolve("✏️s/🔌️plugins/📑️tender") + "/");
const output = new URL("🗑️generated/subedit/", import.meta.url);
const fixture = JSON.parse(readFileSync(new URL("formats/tests/gaeb-subedit.json", plugin), "utf8"));
const parts = JSON.parse(readFileSync(new URL("formats/tests/gaeb-subdescriptions.json", plugin), "utf8"))[fixture.index].parts;
const { document } = JSON.parse(readFileSync(new URL("🧪️tests/cases.json", plugin), "utf8"));
const { writeXml } = await import(new URL("formats/xml.ts", plugin));
const { subRows, reviseSub } = await import(new URL("formats/gaeb-subedit.ts", plugin));
const read = (name) => readFileSync(new URL(name, output));
const write = (name, value) => writeFileSync(new URL(name, output), value);
const parent = /(<Item ID="b" RNoPart="01">[\s\S]*?)(<\/Item>)/u;
const unpriced = { ...document, tax: 0, items: document.items.map((item) => ({ ...item, price: 0 })) };
mkdirSync(output, { recursive: true });
for (const phase of ["80", "81", "82", "83"]) {
  const source = writeXml(phase === "83" ? unpriced : document, "gaeb", phase).replace(/^<!--semio-tender-v2:[^\n]*\n/mu, "");
  assert.match(source, parent);
  const bytes = new TextEncoder().encode(source.replace(parent, (_match, opening, close) => opening + "<SumDescr>Yes</SumDescr>" + parts + close));
  write(`source.x${phase}`, bytes);
  assert.deepEqual(reviseSub(bytes, []), bytes);
  for (const [index, edit] of fixture.edits.entries()) {
    assert.equal(subRows(bytes).find((row) => row.code === edit.code && row.number === edit.number)?.[edit.field], edit.before);
    const revised = reviseSub(bytes, [edit]);
    assert.equal(subRows(revised).find((row) => row.code === edit.code && row.number === edit.number)?.[edit.field], edit.after);
    write(`edit-${index}.x${phase}`, revised);
  }
  const revised = reviseSub(bytes, fixture.edits);
  for (const edit of fixture.edits) assert.equal(subRows(revised).find((row) => row.code === edit.code && row.number === edit.number)?.[edit.field], edit.after);
  write(`combined.x${phase}`, revised);
  if (phase === "82") {
    const priced = new TextEncoder().encode(new TextDecoder().decode(bytes).replace("<QU>m</QU></SubDescr>", "<QU>m</QU><UP>16.450</UP></SubDescr>"));
    assert.equal(subRows(priced).find((row) => row.number === 3)?.price, fixture.price.before);
    const changed = reviseSub(priced, [fixture.price]);
    assert.equal(subRows(changed).find((row) => row.number === 3)?.price, fixture.price.after);
    write("priced.x82", priced);
    write("price-edited.x82", changed);
  }
}
console.log("Prepared and checked subordinate edits for X80–X83 and the X82 existing price.");

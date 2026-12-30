import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const plugin = pathToFileURL(resolve("✏️s/🔌️plugins/📑️tender") + "/");
const output = new URL("🗑️generated/sub/", import.meta.url);
const fixture = JSON.parse(readFileSync(new URL("formats/tests/gaeb-subdescriptions.json", plugin), "utf8")).slice(0, 2);
const { decode, encode } = await import(new URL("exchange.ts", plugin));
const read = (name) => readFileSync(new URL(name, output));
const write = (name, data) => writeFileSync(new URL(name, output), data);
const first = (document) => document.items.find(({ code }) => code === "01.01");
const visible = (text) => text.replace(/\s+/gu, " ").trim();

if (process.argv[2] === "prepare") {
  const { document } = JSON.parse(readFileSync(new URL("🧪️tests/cases.json", plugin), "utf8"));
  const estimate = encode(document,"gaeb",false).replace(/^<!--semio-tender-v2:[^\n]*\n/mu,"");
  const original = estimate.replace("</Item>", "<SumDescr>Yes</SumDescr>" + fixture[0].parts + "</Item>");
  const bytes = new TextEncoder().encode(original);
  const [priced] = await decode(bytes,"estimate.x82");
  first(priced).price = 8.52;
  const {preserveXml} = await import(new URL("formats/preserve.ts",plugin));
  mkdirSync(output,{recursive:true});
  write("estimate.x82",bytes);
  write("revised.x82",preserveXml(bytes,priced));
  document.tax = 0;
  for (const item of document.items) item.price = 0;
  first(document).description = "Parent work";
  const source = encode(document, "x83", false).replace(/^<!--semio-tender-v2:[^\n]*\n/mu, "");
  const parent = /(<Item ID="b" RNoPart="01">[\s\S]*?)(<\/Item>)/u;
  assert.match(source, parent);
  mkdirSync(output, { recursive: true });
  for (const [index, { parts }] of fixture.entries()) {
    write((index + 1) + ".x83", source.replace(parent, (_match, openings, close) =>
      openings + "<SumDescr>Yes</SumDescr>" + parts + close));
  }
} else if (process.argv[2] === "verify") {
  const require = createRequire(new URL("build.mjs", plugin));
  const { getDocument } = await import(pathToFileURL(require.resolve("pdfjs-dist/legacy/build/pdf.mjs")));
  const { invitations, publication } = await import(new URL("model.ts", plugin));
  const { preserveXml } = await import(new URL("formats/preserve.ts", plugin));

  for (const [index, { name, expected }] of fixture.entries()) {
    assert.ok(expected?.startsWith("Parent work\n"), name);
    const stem = String(index + 1);
    const source = read(stem + ".x83");
    const [opened, inputFormat] = await decode(source, stem + ".x83");
    assert.equal(inputFormat, "x83", name);
    assert.ok(invitations.has(opened), name);
    assert.equal(first(opened).description, expected, name);
    assert.equal(first(opened).quantity, 1.5, name);
    assert.equal(first(opened).unit, "m²", name);
    assert.deepEqual(preserveXml(source, opened), source, name);

    for (const [suffix, edits] of [
      ["quantity", { quantity: 2.75 }],
      ["text", { description: expected.replace(/^Parent work\n/u, "Updated & inspected\n") }],
    ]) {
      const updatedItems = opened.items.map((row) => row === first(opened) ? { ...row, ...edits } : row);
      const filename = stem + "-" + suffix + ".x83";
      write(filename, preserveXml(source, publication({ ...opened, items: updatedItems }, true)));
      const [edited, editedFormat] = await decode(read(filename), filename);
      assert.equal(editedFormat, "x83", filename);
      assert.ok(invitations.has(edited), filename);
      assert.deepEqual(edited.items, updatedItems, filename);
    }

    const onlvName = stem + ".onlv";
    write(onlvName, encode(opened, "onormRequest", false));
    const [onlv, onlvFormat] = await decode(read(onlvName), onlvName);
    assert.equal(onlvFormat, "onormRequest", name);
    assert.ok(invitations.has(onlv), name);
    assert.equal(first(onlv).description, expected, name);
    assert.equal(first(onlv).quantity, 1.5, name);
    assert.ok(onlv.items.every(({ price }) => price === 0), name);

    const pdfName = stem + ".pdf";
    write(pdfName, encode(opened, "pdf", false));
    const task = getDocument({ data: Uint8Array.from(read(pdfName)), useSystemFonts: true });
    try {
      const pdf = await task.promise;
      const text = [];
      for (let page = 1; page <= pdf.numPages; page++) {
        const { items } = await (await pdf.getPage(page)).getTextContent();
        text.push(...items.map(({ str }) => visible(str ?? "")));
      }
      assert.ok(text.includes("INVITATION TO BID"), pdfName);
      const start = text.indexOf("01.01");
      const end = text.indexOf("01.02");
      assert.ok(start >= 0 && end > start, pdfName);
      const printed = visible(text.slice(start + 1, end).join(" "));
      assert.ok(printed.includes(visible(expected)), pdfName + " " + printed);
      const files = await pdf.getAttachments();
      const embedded = JSON.parse(new TextDecoder().decode(files["tendering.json"].content));
      assert.equal(first(embedded).description, expected, pdfName);
      assert.equal(first(embedded).quantity, 1.5, pdfName);
    } finally {
      await task.destroy();
    }
  }
  console.log("Verified X83 projection, preserved parent quantity and text edits, ONLV reopening and PDF.js content for two subdescription fixtures.");
} else {
  throw Error("Use prepare or verify");
}

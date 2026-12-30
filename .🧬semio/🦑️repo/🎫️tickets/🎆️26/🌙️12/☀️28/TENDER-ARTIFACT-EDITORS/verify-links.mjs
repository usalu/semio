import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const plugin = pathToFileURL(resolve("✏️s/🔌️plugins/📑️tender") + "/");
const output = new URL("🗑️generated/links/", import.meta.url);
const fixture = JSON.parse(readFileSync(new URL("formats/tests/gaeb-description-links.json", plugin), "utf8"));
const { decode, encode } = await import(new URL("exchange.ts", plugin));
const read = (name) => readFileSync(new URL(name, output));
const write = (name, data) => writeFileSync(new URL(name, output), data);
const descriptions = (document) => Object.fromEntries(
  document.items.filter(({ kind }) => kind === "item").map(({ code, description }) => [code, description]),
);
const visible = (text) => text.replace(/\s+/gu, " ").trim();

if (process.argv[2] === "prepare") {
  const { document } = JSON.parse(readFileSync(new URL("🧪️tests/cases.json", plugin), "utf8"));
  document.tax = 0;
  for (const item of document.items) item.price = 0;
  const source = encode(document, "x83", false).replace(/^<!--semio-tender-v2:[^\n]*\n/mu, "");
  const list = /(<Itemlist>)[\s\S]*?(<\/Itemlist>)/u;
  assert.match(source, list);
  mkdirSync(output, { recursive: true });
  for (const [index, { body }] of fixture.entries()) {
    write((index + 1) + ".x83", source.replace(list, (_match, open, close) => open + body + close));
  }
} else if (process.argv[2] === "verify") {
  const require = createRequire(new URL("build.mjs", plugin));
  const { getDocument } = await import(pathToFileURL(require.resolve("pdfjs-dist/legacy/build/pdf.mjs")));
  const { invitations, publication } = await import(new URL("model.ts", plugin));
  const { preserveXml } = await import(new URL("formats/preserve.ts", plugin));

  for (const [index, { name, expected }] of fixture.slice(0, 2).entries()) {
    assert.ok(expected, name);
    const stem = String(index + 1);
    const source = read(stem + ".x83");
    const [opened, inputFormat] = await decode(source, stem + ".x83");
    assert.equal(inputFormat, "x83", name);
    assert.ok(invitations.has(opened), name);
    assert.deepEqual(descriptions(opened), expected, name);
    assert.deepEqual(preserveXml(source, opened), source, name);

    const updatedItems = opened.items.map((row) => row.kind === "item" && row.code === "01.02"
      ? { ...row, quantity: row.quantity + 1 }
      : row);
    const preservedName = stem + "-preserved.x83";
    write(preservedName, preserveXml(source, publication({ ...opened, items: updatedItems }, true)));
    const [preserved] = await decode(read(preservedName), preservedName);
    assert.deepEqual(preserved.items, updatedItems, name);
    assert.ok(invitations.has(preserved), name);

    const textItems = opened.items.map((row) => row.kind === "item" && row.code === "01.02"
      ? { ...row, description: row.description.replace(/Use brass$/u, "Use bronze & brass") }
      : row);
    const textName = stem + "-text.x83";
    write(textName, preserveXml(source, publication({ ...opened, items: textItems }, true)));
    const [textEdited] = await decode(read(textName), textName);
    assert.deepEqual(textEdited.items, textItems, name);
    assert.ok(invitations.has(textEdited), name);

    const onlvName = stem + ".onlv";
    write(onlvName, encode(opened, "onormRequest", false));
    const [onlv, onlvFormat] = await decode(read(onlvName), onlvName);
    assert.equal(onlvFormat, "onormRequest", name);
    assert.ok(invitations.has(onlv), name);
    assert.deepEqual(descriptions(onlv), expected, name);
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
      const rows = opened.items.filter(({ kind }) => kind === "item");
      const indexes = rows.map(({ code }) => text.indexOf(code));
      for (const [i, { code }] of rows.entries()) {
        assert.ok(indexes[i] > (indexes[i - 1] ?? -1), pdfName + " " + code);
        const printed = visible(text.slice(indexes[i] + 1, indexes[i + 1]).join(" "));
        assert.ok(printed.includes(visible(expected[code])), pdfName + " " + code + " " + printed);
      }
      const files = await pdf.getAttachments();
      const document = JSON.parse(new TextDecoder().decode(files["tendering.json"].content));
      assert.deepEqual(descriptions(document), expected, pdfName);
    } finally {
      await task.destroy();
    }
  }
  console.log("Verified X83 projection, preserved quantity and text edits, ONLV reopening and PDF.js content for two description-reference fixtures.");
} else {
  throw Error("Use prepare or verify");
}

import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const plugin = pathToFileURL(resolve("✏️s/🔌️plugins/📑️tender") + "/");
const out = new URL("🗑️generated/structured-text/", import.meta.url);
const fixture = JSON.parse(readFileSync(new URL("formats/tests/structured-text.json", plugin), "utf8"));
const { decode, encode } = await import(new URL("exchange.ts", plugin));
const { invitations } = await import(new URL("model.ts", plugin));
const read = (name) => readFileSync(new URL(name, out));
const write = (name, data) => writeFileSync(new URL(name, out), data);

if (process.argv[2] === "prepare") {
  const { document } = JSON.parse(readFileSync(new URL("🧪️tests/cases.json", plugin), "utf8"));
  document.tax = 0;
  for (const item of document.items) item.price = 0;
  const source = encode(document, "x83", false).replace(/^<!--semio-tender-v2:[^\n]*\n/mu, "");
  const detail = /(<DetailTxt>)<Text>[\s\S]*?<\/Text>(<\/DetailTxt>)/u;
  assert.match(source, detail);
  mkdirSync(out, { recursive: true });
  for (const [index, { xml }] of fixture.entries()) {
    write((index + 1) + ".x83", source.replace(detail, (_match, open, close) => open + xml + close));
  }
} else if (process.argv[2] === "verify") {
  const require = createRequire(new URL("build.mjs", plugin));
  const { getDocument } = await import(pathToFileURL(require.resolve("pdfjs-dist/legacy/build/pdf.mjs")));
  const description = (document) => document.items.find(({ id }) => id === "b").description;
  const visible = (text) => text.replace(/\s+/gu, " ").trim();
  for (const [index, { text }] of fixture.entries()) {
    const [opened, inputFormat] = await decode(read((index + 1) + ".x83"), "schedule.x83");
    assert.equal(inputFormat, "x83");
    assert.ok(invitations.has(opened));
    assert.equal(description(opened), text, "X83 fixture " + (index + 1));
    for (const [format, extension] of [["sia","crbx"],["e1s","e1s"]]) {
      const basename = (index + 1) + "." + extension;
      write(basename, encode(opened,format,false));
      const [copy] = await decode(read(basename),basename);
      assert.equal(copy.items.find(item => item.kind === "item").description,text);
      if (format === "sia") assert.ok(invitations.has(copy));
    }
    for (const [format, extension] of [["onormRequest", "onlv"], ["layout", "layout.json"], ["pdf", "pdf"]]) {
      const basename = (index + 1) + "." + extension;
      write(basename, encode(opened, format, false));
      const [reopened, outputFormat] = await decode(read(basename), basename);
      assert.equal(outputFormat, format);
      assert.ok(invitations.has(reopened));
      const row = reopened.items.find(({ kind }) => kind === "item");
      assert.equal(row.description, text, basename);
      assert.equal(row.price, 0, basename);
      if (format === "layout") {
        const layout = JSON.parse(read(basename));
        const story = layout.stories.find(({ content }) => content === text);
        assert.ok(story, basename);
        assert.ok(layout.pages.some(({ frames }) => frames.some(({ storyId, visible }) => storyId === story.id && visible)), basename);
      }
      if (format === "pdf") {
        const task = getDocument({ data: Uint8Array.from(read(basename)), useSystemFonts: true });
        try {
          const pdf = await task.promise;
          const contents = [];
          for (let page = 1; page <= pdf.numPages; page++) {
            const { items } = await (await pdf.getPage(page)).getTextContent();
            contents.push(items.map(({ str }) => str).join(" "));
          }
          assert.ok(visible(contents.join(" ")).includes(visible(text)), basename);
          const files = await pdf.getAttachments();
          const document = JSON.parse(new TextDecoder().decode(files["tendering.json"].content));
          assert.equal(description(document), text, basename);
        } finally {
          await task.destroy();
        }
      }
    }
  }
  console.log("Verified X83 projection, ONLV and Layout reopening, and PDF.js text and enclosure for " + fixture.length + " fixtures.");
} else {
  throw Error("Use prepare or verify");
}

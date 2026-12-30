import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";

const tender = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/", import.meta.url);
const { validate } = await import(new URL("model.ts", tender));
const { parseTree } = await import(new URL("formats/tree.ts", tender));
const { readGaeb, writeGaeb } = await import(new URL("formats/gaeb.ts", tender));
const { readOnorm, writeOnorm } = await import(new URL("formats/onorm.ts", tender));
const { readCrbx, writeCrbx } = await import(new URL("formats/sia-archive.ts", tender));
const utf8 = new TextDecoder("utf-8", { fatal: true });

const formats = [
  { value: "tendering", label: "semio Tendering", extension: ".tendering", app: "s.tender.tendering@1/*#editor",
    write: JSON.stringify, read: bytes => JSON.parse(utf8.decode(bytes)) },
  { value: "gaeb", label: "GAEB X82", extension: ".x82", app: "s.tender.gaeb@1/*#editor",
    write: doc => writeGaeb(doc, "82", doc.date), read: bytes => readGaeb(parseTree(utf8.decode(bytes))) },
  { value: "onorm", label: "ÖNORM ONLV", extension: ".onlv", app: "s.tender.onorm@1/*#editor",
    write: doc => writeOnorm(doc, doc.date), read: bytes => readOnorm(parseTree(utf8.decode(bytes))) },
  { value: "crbx", label: "SIA CRBX", extension: ".crbx", app: "s.tender.sia@1/*#editor",
    write: writeCrbx, read: readCrbx },
];

function bill(document) {
  const { title, number, client, currency, date, tax, items } = validate(document);
  return { title, number, client, currency, date, tax,
    items: items.map(({ id, ...position }) => position) };
}

export async function assertExchangeBill(format, bytes, expected, route) {
  const decoded = await format.read(bytes);
  assert.deepEqual(bill(decoded), bill(expected), route);
}

export async function crossFormatSamples() {
  const expected = validate(JSON.parse(await readFile(new URL("browser-cross-format.json", import.meta.url), "utf8")));
  return Promise.all(formats.map(async format => {
    const bytes = Buffer.from(format.write(expected));
    await assertExchangeBill(format, bytes, expected, "Fixture " + format.label);
    return { ...format, expected, bytes, file: "portable" + format.extension };
  }));
}

if (import.meta.main) {
  const output = new URL("🗑️generated/portable-wire/", import.meta.url);
  await mkdir(output, { recursive: true });
  for (const sample of await crossFormatSamples()) {
    await writeFile(new URL(sample.file, output), sample.bytes);
  }
}

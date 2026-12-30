import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { decodePackValue, encodePackValue, packValueToExactJson } from "@semio-tech/framework/packs";

const owner = new URL("../../../../../../../🌎️hub/🧩️compositions/📑️tender/🧩️component/", import.meta.url);
const jsonFile = new URL("🔣️.json", owner);
const packFile = new URL("🛂️.descriptor.semio", owner);
const pack = await readFile(packFile);
const record = decodePackValue(pack);
assert.deepEqual(packValueToExactJson(record), JSON.parse(await readFile(jsonFile, "utf8")));
assert.ok(Buffer.from(encodePackValue(record)).equals(pack));
const editors = record.manifest.apps.filter(({role}) => role === "editor");
assert.equal(editors.length,12);
for (const app of editors) {
  const format = app.commands.find(({id}) => id === "exportTenderCopy")?.args.find(({id}) => id === "format");
  assert.ok(format && format.schema.kind === "string" && Array.isArray(format.schema.options), app.id);
  const options = format.schema.options;
  for (const [value,en,de] of [["layoutEn","Layout · English","Layout · Englisch"],["layoutDe","Layout · German","Layout · Deutsch"]]) {
    const label = { native:{en,de}, reuse:{en,de} };
    const entry = options.find(row => row.value === value);
    if (entry) assert.deepEqual(entry,{value,label});
    else options.push({value,label});
  }
}
const updated = encodePackValue(record);
const json = JSON.stringify(packValueToExactJson(record),null,2)+"\n";
assert.deepEqual(packValueToExactJson(decodePackValue(updated)), JSON.parse(json));
await writeFile(packFile,updated);
await writeFile(jsonFile,json);

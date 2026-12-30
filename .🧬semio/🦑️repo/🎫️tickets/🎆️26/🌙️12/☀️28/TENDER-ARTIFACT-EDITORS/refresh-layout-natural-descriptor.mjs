import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { decodePackValue, encodePackValue, packUInt, packValueToExactJson } from "@semio-tech/framework/packs";

const root = new URL("../../../../../../../", import.meta.url);
const target = new URL("🌎️hub/🧩️compositions/📏️layout/🧩️component/", root);
const templatePath = new URL("🌎️hub/🧩️compositions/📑️tender/🧩️component/🛂️.descriptor.semio", root);
const jsonFile = new URL("🔣️.json", target);
const packFile = new URL("🛂️.descriptor.semio", target);
const original = await readFile(packFile);
const record = decodePackValue(original);
assert.ok(Buffer.from(encodePackValue(record)).equals(original));
assert.deepEqual(packValueToExactJson(record), JSON.parse(await readFile(jsonFile, "utf8")));
const app = record.manifest.apps.find(row => row.id === "s.layout.layout@1/*#editor");
const template = decodePackValue(await readFile(templatePath)).manifest.apps.find(row => row.id === "s.tender.tendering@1/*#editor");
assert.ok(app && template);
const label = (en, de) => ({ native: { de, en }, reuse: { de, en } });
const open = "openArtifactFile";
const save = "saveArtifactFile";
const retainedExport = "exportMediaFile";
const portId = "artifact:native";
const kind = app.dialect.artifactKind;
const extension = ".layout.json";
const mediaType = "application/json";
const nativePort = structuredClone(template.io.ports.find(row => row.id === portId));
Object.assign(nativePort, { kindId: kind, label: label("Editable Layout JSON", "Bearbeitbares Layout-JSON") });
app.io.ports = [...app.io.ports.filter(port => port.id !== portId), nativePort];
app.io.importFormats = [...app.io.importFormats.filter(format => format !== kind), kind];
app.io.exportFormats = app.io.exportFormats.filter(format => format !== kind);
app.io.exportFormats.splice(app.io.exportFormats.indexOf("json") + 1, 0, kind);
app.commands = app.commands.filter(command => ![retainedExport, save, open].includes(command.id));

for (const id of [retainedExport, save, open]) {
  const command = structuredClone(template.commands.find(command => command.id === id));
  const values = { formatKind: kind, mediaType, extension, filename: "document" + extension };
  for (const arg of command.args) {
    if (Object.hasOwn(values, arg.id)) arg.default = values[arg.id];
  }
  if (id === retainedExport) command.label = label("Export Layout file", "Layout-Datei exportieren");
  if (id === open) {
    const argument = structuredClone(command.args.find(arg => arg.id === "binary"));
    Object.assign(argument, { id: "pagedMaximumBytes", default: packUInt(8n * 1024n * 1024n), label: label("Paged source limit", "Seitengrenze") });
    command.args.push(argument);
  }
  app.commands.push(command);
}

const updated = encodePackValue(record);
const json = JSON.stringify(packValueToExactJson(record), null, 2) + "\n";
assert.deepEqual(packValueToExactJson(decodePackValue(updated)), JSON.parse(json));
await writeFile(packFile, updated);
await writeFile(jsonFile, json);

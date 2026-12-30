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
const label = (en,de) => ({native:{en,de},reuse:{en,de}});
for (const app of editors) {
  const template = app.commands.find(({id}) => id === "applyGaebBid");
  const fileDefaults = {fileAccept:".layout.json",fileMediaType:"application/json"};
  const cmd = {
    ...template,
    id: "applyTenderLayout",
    label: label("Apply Tender Layout edits","Änderungen aus LV-Layout übernehmen"),
    semantics: {...template.semantics,description:label(
      "Apply edits from a Layout copy of this revision as one undoable change.",
      "Änderungen aus einer Layout-Kopie dieser Revision in einem rückgängig machbaren Schritt übernehmen.",
    )},
    args: template.args.map(field => Object.hasOwn(fileDefaults,field.id)
      ? {...field,default:fileDefaults[field.id]} : field),
  };
  const existing = app.commands.findIndex(({id}) => id === cmd.id);
  if (existing !== -1) assert.deepEqual(app.commands.splice(existing,1)[0],cmd);
  const exportCopy = app.commands.findIndex(({id}) => id === "exportTenderCopy");
  assert.notEqual(exportCopy,-1);
  app.commands.splice(exportCopy + 1,0,cmd);
  for (const [code,en,de] of [
    ["tender.layout.same","The Layout copy has no Tender edits.","Die Layout-Kopie enthält keine Änderungen am LV."],
    ["tender.layout.applied","Layout edits applied to the tender.","Layout-Änderungen wurden ins LV übernommen."],
  ]) {
    const notice = {code,label:label(en,de)};
    const stored = app.faultNotices.find(row => row.code === code);
    if (stored) assert.deepEqual(stored,notice);
    else app.faultNotices.push(notice);
  }
}
const updated = encodePackValue(record);
const json = JSON.stringify(packValueToExactJson(record),null,2)+"\n";
assert.deepEqual(packValueToExactJson(decodePackValue(updated)), JSON.parse(json));
await writeFile(packFile,updated);
await writeFile(jsonFile,json);

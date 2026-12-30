import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { decodePackValue, encodePackValue, packValueToExactJson } from "@semio-tech/framework/packs";

const owner = new URL("../../../../../../../🌎️hub/🧩️compositions/📏️layout/🧩️component/", import.meta.url);
const jsonFile = new URL("🔣️.json",owner);
const packFile = new URL("🛂️.descriptor.semio",owner);
const bytes = await readFile(packFile);
const record = decodePackValue(bytes);
assert.deepEqual(packValueToExactJson(record),JSON.parse(await readFile(jsonFile,"utf8")));
assert.ok(Buffer.from(encodePackValue(record)).equals(bytes));

const app = record.manifest.apps.find(({id}) => id === "s.layout.layout@1/*#editor");
const pdf = app.commands.find(({id}) => id === "exportPdf");
const label = {en:"Attach editable Layout",de:"Bearbeitbares Layout anhängen"};
const description = {en:"Includes the entire editable document, even when only some pages are printed.",de:"Enthält das gesamte bearbeitbare Dokument, auch wenn nur einzelne Seiten ausgegeben werden."};
const includeSource = {id:"includeSource",label:{native:label,reuse:label},description:{native:description,reuse:description},schema:{kind:"boolean"},required:false,default:false};
const existing = pdf.args.findIndex(({id}) => id === includeSource.id);
if (existing === -1) pdf.args.push(includeSource);
else {
  assert.equal(pdf.args[existing].default,false);
  assert.equal(pdf.args[existing].schema.kind,"boolean");
  pdf.args[existing] = includeSource;
}
let at = app.faultNotices.findIndex(row => row.code === "layout.export.file-too-large");
assert.notEqual(at,-1);
for (const [code,en,de] of [
  ["layout.export.pdf-source-owned-drawing","This Layout has Drawing children. Export a Layout package to carry them.","Dieses Layout enthält Zeichnungen. Exportiere sie zusammen mit dem Layout als Layout-Paket."],
  ["layout.export.pdf-source-size","The editable Layout attachment exceeds 2 MiB.","Der bearbeitbare Layout-Anhang ist größer als 2 MiB."],
  ["layout.export.pdf-reopen-size","The PDF with its editable Layout attachment exceeds 8 MiB.","Die PDF-Datei mit ihrem bearbeitbaren Layout-Anhang ist größer als 8 MiB."],
]) {
  const native = {en,de};
  const notice = {code,label:{native,reuse:native}};
  const existing = app.faultNotices.findIndex(row => row.code === code);
  if (existing !== -1) assert.deepEqual(app.faultNotices.splice(existing,1)[0],notice);
  app.faultNotices.splice(++at,0,notice);
}


const next = encodePackValue(record);
const json = JSON.stringify(packValueToExactJson(record),null,2)+"\n";
assert.deepEqual(packValueToExactJson(decodePackValue(next)),JSON.parse(json));
await writeFile(packFile,next);
await writeFile(jsonFile,json);

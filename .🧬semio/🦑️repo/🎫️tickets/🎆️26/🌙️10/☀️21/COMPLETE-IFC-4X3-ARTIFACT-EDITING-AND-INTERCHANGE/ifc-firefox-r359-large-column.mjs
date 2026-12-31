/** 📐 Proves a coordinated native IFC4 column edit in stock Firefox. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { captureExactIfc } from "./ifc-firefox-native-download.mjs";
import { columnQtoFixture } from "./ifc4-column-qto-fixture.ts";
import cases from "./IFC4-COLUMN-QTO-CASE.json" with { type: "json" };

export async function checkLargeColumn(controls) {
  const { context, command, evaluate, until, set, click, run } = controls;
  const { before, after } = columnQtoFixture("inches");
  const boundary = "ENDSEC;\nEND-ISO-10303-21;";
  const rows = Array.from({ length: 5000 }, (_, index) => "#" + (30000 + index) + "=IFCCARTESIANPOINT((0.,0.,0.));\n").join("");
  const input = text => {
    assert.equal(text.split(boundary).length, 2);
    return Buffer.from(text.replace(boundary, rows + boundary));
  };
  const source = input(before), expected = input(after), path = join(run, "column.ifc");
  assert.equal(source.length, 192781);
  await writeFile(path, source, { flag: "wx" });
  const { nodes } = await command("browsingContext.locateNodes", { context, locator: { type: "css", value: "#file" } });
  assert.equal(nodes.length, 1);
  await command("input.setFiles", { context, element: { sharedId: nodes[0].sharedId }, files: [path] });
  const enable = id => until('!!document.getElementById(' + JSON.stringify(id) + ')?.matches(":enabled")');
  const use = async id => { await enable(id); await click(id); };
  await enable("entity-search");
  await set("entity-search", "512");
  await until('!!document.querySelector("#entity option[value=\\"512\\"]")');
  await set("entity", "512");
  await use("fit");
  await enable("download-preview");
  const raster = () => evaluate('document.querySelector("#view").toDataURL()');
  const originalRaster = await raster();
  await use("ifc-column-depth-inspect");
  const readout = 'document.querySelector("#ifc-column-depth-inspection").textContent';
  await until(readout + '.includes("120. in")');
  await enable("ifc-column-depth");
  assert.equal(await evaluate('(()=>{const input=document.querySelector("#ifc-column-depth");input.focus();input.select();return document.activeElement===input})()'), true);
  await command("input.performActions", {
    context,
    actions: [{ type: "key", id: "ifc-column-depth-input", actions: [..."144"].flatMap(value => [{ type: "keyDown", value }, { type: "keyUp", value }]) }],
  });
  const control = await evaluate('JSON.stringify({input:document.querySelector("#ifc-column-depth").value,disabled:document.querySelector("#ifc-column-depth-apply").disabled,status:document.querySelector("#ifc-column-depth-status")?.textContent})');
  assert.equal(JSON.parse(control).input, "144", control);
  const isolationGuidance = process.argv.includes("--r360-guidance");
  if (isolationGuidance) {
    await use("isolate");
    await enable("download-preview");
    const note = 'document.querySelector("#ifc-column-unit-note")';
    await until(note + '.textContent==="Clear isolation to edit extrusion depth."&&!' + note + ".hidden");
    assert.equal(await evaluate('document.querySelector("#ifc-column-depth-apply").disabled'), true);
    assert.ok((await evaluate('document.querySelector("#ifc-column-depth").getAttribute("aria-describedby")')).includes("ifc-column-unit-note"));
    await captureExactIfc({ ...controls, input: source });
    await use("isolate");
    await until(note + ".hidden");
  }
  const hiddenGuidance = process.argv.includes("--r361-hidden-guidance");
  if (hiddenGuidance) {
    await use("hide-selection");
    await enable("show-hidden");
    const note = 'document.querySelector("#ifc-column-unit-note")';
    await until(note + '.textContent==="Choose “Show hidden objects” to edit extrusion depth."&&!' + note + ".hidden");
    assert.equal(await evaluate('document.querySelector("#ifc-column-depth-apply").disabled'), true);
    assert.ok((await evaluate('document.querySelector("#ifc-column-depth").getAttribute("aria-describedby")')).includes("ifc-column-unit-note"));
    await captureExactIfc({ ...controls, input: source });
    await use("show-hidden");
    await until(note + ".hidden");
  }
  try { await use("ifc-column-depth-apply"); } catch (error) { throw new Error(control, { cause: error }); }
  await enable("undo");
  await enable("download-preview");
  const editedRaster = await raster();
  assert.notEqual(editedRaster, originalRaster);
  await use("inspect-properties");
  const values = [cases.inches.lengthAfter, cases.inches.cross, cases.inches.volumeAfter, cases.inches.volumeAfter].map(Number);
  for (const [index, unit] of ["in", "m²", "m³", "m³"].entries()) {
    const key = "o:1043:1042:" + (1038 + index);
    await until('Array.from(document.querySelector("#property-selector").options).some(option=>option.value===' + JSON.stringify(key) + ')');
    await set("property-selector", key);
    const field = JSON.parse(await evaluate('JSON.stringify({value:document.querySelector("#property-value").value,readOnly:document.querySelector("#property-value").readOnly,kind:document.querySelector("#property-type").textContent})'));
    assert.equal(field.readOnly, true);
    assert.equal(Number(field.value), values[index]);
    assert.ok(field.kind.endsWith(": " + unit), field.kind);
  }
  const exact = async bytes => { await enable("export"); return captureExactIfc({ ...controls, input: bytes }); };
  const edited = await exact(expected);
  await use("undo");
  await exact(source);
  await use("redo");
  await exact(expected);
  const digest = createHash("sha256").update(edited).digest("hex");
  assert.equal(digest, "dfc4394b7ed800a1205af8c8630d7b3dec96fdf8d74d378b91e7ceaa82f7569c");
  return { sourceBytes: source.length, digest, quantityLabels: 4, isolationGuidance, hiddenGuidance, nativeDepth: 144, exactUndoRedo: true };
}

/** ⚖️ Verify synthetic IFC4 mass edits and exact history in stock Firefox. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { captureExactIfc } from "./ifc-firefox-native-download.mjs";
import { massFixture } from "./ifc4-mass-fixture.ts";
export async function checkIfc4Mass(c) {
  const { context, command, evaluate, until, set, click, run } = c;
  const source = Buffer.from(await massFixture("kilogram")), file = join(run, "synthetic-mass.ifc");
  const expected = Buffer.from(source.toString().replace("IFCMASSMEASURE(3.)", "IFCMASSMEASURE(45.E-1)"));
  await writeFile(file, source); await set("language", "de");
  const { nodes } = await command("browsingContext.locateNodes", { context, locator: { type: "css", value: "#file" } });
  await command("input.setFiles", { context, element: { sharedId: nodes[0].sharedId }, files: [file] });
  await until('!document.querySelector("#entity-search")?.disabled'); await set("entity-search", "512");
  await until('!!document.querySelector(\'#entity option[value="512"]\')'); await set("entity", "512");
  await click("inspect-properties"); await until('!!document.querySelector(\'#property-selector option[value="o:1201:1200:1197"]\')');
  await set("property-selector", "o:1201:1200:1197");
  assert.ok((await evaluate('document.querySelector("#property-type").textContent')).includes("Projekteinheit: kg"));
  await click("earlier-property-check"); await until('!document.querySelector("#property-apply")?.disabled');
  await set("property-number", "4,5"); await set("language", "en"); assert.equal(await evaluate('document.querySelector("#property-number").value'), "4,5");
  await click("property-apply"); await until('!document.querySelector("#undo")?.disabled');
  const edited = await captureExactIfc({ ...c, input: expected });
  await click("undo"); await until('!document.querySelector("#redo")?.disabled'); await captureExactIfc({ ...c, input: source });
  await click("redo"); await until('document.querySelector("#redo")?.disabled'); await captureExactIfc({ ...c, input: edited });
  return { synthetic: true, exactHistory: true, sha256: createHash("sha256").update(edited).digest("hex") };
}

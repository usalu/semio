/** ⚪ Verify hollow disk edit and byte-exact history in stock Firefox. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { captureExactIfc } from "./ifc-firefox-native-download.mjs";
import { diskRadiusFixture } from "./ifc-disk-radius-fixture.ts";
export async function checkDiskRadius(c) {
  const { context, command, evaluate, until, set, click, run } = c;
  const source = Buffer.from(diskRadiusFixture(true)), file = join(run, "synthetic-pipe.ifc");
  const expected = Buffer.from(source.toString().replace("IFCSWEPTDISKSOLID(#4012,500.,250.,$,$)", "IFCSWEPTDISKSOLID(#4012,700.,250.,$,$)"));
  await writeFile(file, source); await set("language", "de");
  const { nodes } = await command("browsingContext.locateNodes", { context, locator: { type: "css", value: "#file" } });
  await command("input.setFiles", { context, element: { sharedId: nodes[0].sharedId }, files: [file] });
  await until('!document.querySelector("#entity-search")?.disabled'); await set("entity-search", "1000");
  await until('!!document.querySelector(\'#entity option[value="1000"]\')'); await set("entity", "1000");
  await click("inspect-geometry"); await until('!document.querySelector("#disk-radius-form")?.hidden');
  assert.ok((await evaluate('document.querySelector("#disk-radius-label").textContent')).includes("Außenradius"));
  assert.equal(await evaluate('document.querySelector("#disk-radius").value'), "500");
  await set("disk-radius", "700"); await set("language", "en"); await click("disk-radius-apply"); await until('!document.querySelector("#undo")?.disabled');
  const edited = await captureExactIfc({ ...c, input: expected });
  await click("undo"); await until('!document.querySelector("#redo")?.disabled'); await captureExactIfc({ ...c, input: source });
  await click("redo"); await until('document.querySelector("#redo")?.disabled && !document.querySelector("#undo")?.disabled && !document.querySelector("#export")?.disabled'); await captureExactIfc({ ...c, input: edited });
  return { synthetic: true, exactHistory: true, sha256: createHash("sha256").update(edited).digest("hex") };
}

/** 🧪 Verify private station edit and exact native history in stock Firefox. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { captureExactIfc } from "./ifc-firefox-native-download.mjs";
import { makeStraightSectionedSolid } from "./ifc-straight-sectioned-solid-fixture.ts";

export async function checkStationEdit(c) {
  const { context, command, evaluate, until, set, click } = c;
  const source = Buffer.from(await makeStraightSectionedSolid());
  const original = source.toString();
  const expected = Buffer.from(original.replace("IFCLENGTHMEASURE(2.)", "IFCLENGTHMEASURE(1.)").replace("IFCLENGTHMEASURE(8.)", "IFCLENGTHMEASURE(11.)"));
  assert.notDeepEqual(expected, source);
  const file = fileURLToPath(new URL("./🗑️generated/firefox-station-input.ifc", import.meta.url));
  await writeFile(file, source);
  await set("language", "de");
  const { nodes } = await command("browsingContext.locateNodes", { context, locator: { type: "css", value: "#file" } });
  assert.equal(nodes.length, 1);
  await command("input.setFiles", { context, element: { sharedId: nodes[0].sharedId }, files: [file] });
  await until('!document.querySelector("#entity")?.disabled');
  await set("entity", "16");
  await click("inspect-geometry");
  await until('!document.querySelector("#station-form")?.hidden');
  assert.equal(await evaluate('document.querySelector("#station-start").value'), "2");
  assert.equal(await evaluate('document.querySelector("#station-end").value'), "8");
  assert.match(await evaluate('document.querySelector("#station-start-label").textContent'), /Beginn/u);
  await set("station-start", "1");
  await set("station-end", "11");
  await set("language", "en");
  assert.equal(await evaluate('document.querySelector("#station-start").value'), "1");
  await click("station-apply");
  await until('!document.querySelector("#undo")?.disabled');
  const edited = await captureExactIfc({ ...c, input: expected });
  await click("undo");
  await until('!document.querySelector("#redo")?.disabled');
  await captureExactIfc({ ...c, input: source });
  await click("redo");
  await until('!document.querySelector("#undo")?.disabled && document.querySelector("#redo")?.disabled');
  await captureExactIfc({ ...c, input: expected });
  return { originalSha256: createHash("sha256").update(source).digest("hex"), editedSha256: createHash("sha256").update(edited).digest("hex"), exactHistory: true, languages: ["de", "en"] };
}

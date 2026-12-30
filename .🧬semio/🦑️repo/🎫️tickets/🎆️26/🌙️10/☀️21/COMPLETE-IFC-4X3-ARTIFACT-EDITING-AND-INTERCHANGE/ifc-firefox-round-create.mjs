/** 🏗️ Verifies round-column creation and exact native history in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFile} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkRoundCreate({context,evaluate,until,set,click,downloadEvents,downloads,pause}) {
  const save=input=>captureExactIfc({context,click,downloadEvents,downloads,pause,input});
  await set("new-edition","IFC4X3_ADD2");
  await until('!document.querySelector("#new-document")?.disabled');
  await click("new-document");
  await until('!document.querySelector("#export")?.disabled && !document.querySelector("#wall-authoring")?.hidden');
  const blank=await save();
  await click("wall-title");
  await set("prism-kind","round-column");
  await until('!document.querySelector("#wall-length")?.disabled');
  await set("wall-length","0.2");
  await set("wall-height","3");
  await set("wall-x","1");
  await set("wall-y","2");
  await set("language","de");
  await until('document.querySelector("#prism-kind").selectedOptions[0].textContent==="Runde Stütze"');
  assert.equal(await evaluate('document.querySelector("#wall-length").value'),"0.2");
  await click("wall-create");
  await until('!document.querySelector("#undo")?.disabled && !document.querySelector("#inspect-geometry")?.disabled');
  const created=await save();
  assert.match(created.toString(),/IFCCIRCLEPROFILEDEF\(\.AREA\.,\$,#[0-9]+,0\.2\);/u);
  assert.match(created.toString(),/IFCEXTRUDEDAREASOLID\(#[0-9]+,\$,#[0-9]+,3\.\);/u);
  assert.match(created.toString(),/IFCCOLUMN\(/u);
  await click("inspect-geometry");
  await until('!document.querySelector("#round-radius")?.disabled');
  assert.equal(await evaluate('document.querySelector("#round-radius").value'),"0.2");
  assert.equal(await evaluate('document.querySelector("#extrusion-depth").value'),"3");
  await click("undo");
  await until('!document.querySelector("#redo")?.disabled');
  await save(blank);
  await click("redo");
  await until('!document.querySelector("#undo")?.disabled');
  await save(created);
  const output=fileURLToPath(new URL("./🗑️generated/ifc-round-column-create-firefox.ifc",import.meta.url));
  await writeFile(output,created);
  return {sha256:createHash("sha256").update(created).digest("hex"),file:output,radius:0.2,height:3,exactHistory:true};
}

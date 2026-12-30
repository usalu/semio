/** 📏 Verifies exact native IFC2x3 positive-length edit history in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkEarlierPositiveEdit(c) {
  const {context,command,evaluate,until,set,click}=c;
  const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc");
  const source=await readFile(path),before=source.toString();
  const expected=Buffer.from(before.replace(/^#317=.*$/mu,record=>record.replace("IFCPOSITIVELENGTHMEASURE(914.4)","IFCPOSITIVELENGTHMEASURE(9144000000000000001.E-16)")));
  assert.equal(createHash("sha256").update(source).digest("hex"),"727fd6bdef74a7d0a059bc21c24f3c4666b125e80bda64753f19a26b7c6df51e");
  assert.notDeepEqual(expected,source);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity")?.disabled');
  await set("entity","246");
  await click("inspect-properties");
  const option='Array.from(document.querySelectorAll("#property-selector option")).find(o=>o.value==="o:344:318:317"&&o.textContent.includes("Roughness"))';
  await until('!!('+option+')');
  await set("property-selector",await evaluate(option+'?.value'));
  await click("earlier-property-check");
  await until('!document.querySelector("#property-apply")?.disabled');
  assert.equal(await evaluate('document.querySelector("#property-number").value'),"914.4");
  assert.match(await evaluate('document.querySelector("#property-type").textContent'),/Project unit: mm/u);
  await set("property-number","914.4000000000000001");
  await click("property-apply");
  await until('!document.querySelector("#undo")?.disabled && !document.querySelector("#export")?.disabled');
  const edited=await captureExactIfc({...c,input:expected});
  await click("undo");
  await until('!document.querySelector("#redo")?.disabled');
  await captureExactIfc({...c,input:source});
  await click("redo");
  await until('!document.querySelector("#undo")?.disabled && document.querySelector("#redo")?.disabled');
  await captureExactIfc({...c,input:edited});
  const output=fileURLToPath(new URL("./🗑️generated/ifc2x3-positive-firefox-edit.ifc",import.meta.url));
  await writeFile(output,edited);
  return {sha256:createHash("sha256").update(edited).digest("hex"),exactHistory:true};
}

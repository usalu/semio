/** 🔢 Verifies exact native IFC2x3 Count measure edit history in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkEarlierCountEdit(c) {
  const {context,command,evaluate,until,set,click}=c;
  const localized=process.argv.includes("--german-count");
  if(localized)await set("language","de");
  const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc");
  const source=await readFile(path),before=source.toString();
  const expected=Buffer.from(before.replace(/^#659392=.*$/mu,record=>record.replace("IFCCOUNTMEASURE(3.)","IFCCOUNTMEASURE(-25.E-1)")));
  assert.equal(createHash("sha256").update(source).digest("hex"),"727fd6bdef74a7d0a059bc21c24f3c4666b125e80bda64753f19a26b7c6df51e");
  assert.notDeepEqual(expected,source);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity")?.disabled');
  await set("entity","658947");
  await click("inspect-properties");
  const option='Array.from(document.querySelectorAll("#property-selector option")).find(o=>o.value==="o:659434:659396:659392")';
  await until('!!('+option+')');
  await set("property-selector",await evaluate(option+'?.value'));
  await click("earlier-property-check");
  await until('!document.querySelector("#property-apply")?.disabled');
  assert.equal(await evaluate('document.querySelector("#property-number").value'),"3.E0");
  assert.equal(await evaluate('document.querySelector("#property-type").textContent'),"IFCCOUNTMEASURE");
  await set("property-number",localized?"-2,50":"-2.50");
  if(localized){
    await set("language","en");
    assert.equal(await evaluate('document.querySelector("#property-number").value'),"-2,50");
  }
  await click("property-apply");
  await until('!document.querySelector("#undo")?.disabled && !document.querySelector("#export")?.disabled');
  const edited=await captureExactIfc({...c,input:expected});
  await click("undo");
  await until('!document.querySelector("#redo")?.disabled');
  await captureExactIfc({...c,input:source});
  await click("redo");
  await until('!document.querySelector("#undo")?.disabled && document.querySelector("#redo")?.disabled');
  await captureExactIfc({...c,input:edited});
  const output=fileURLToPath(new URL("./🗑️generated/ifc2x3-count-firefox-edit.ifc",import.meta.url));
  await writeFile(output,edited);
  return {sha256:createHash("sha256").update(edited).digest("hex"),exactHistory:true,localized};
}

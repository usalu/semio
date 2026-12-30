/** 🔢 Verifies exact native IFC4 normalized ratio measure edit history in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkIfc4Ratio(c) {
  const {context,command,evaluate,until,set,click}=c;
  const localized=process.argv.includes("--german-count");
  if(localized)await set("language","de");
  const path=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏡️example-house/🏡️example-house.ifc");
  const source=await readFile(path),before=source.toString();
  const expected=Buffer.from(before.replace(/^#5680=.*$/mu,record=>record.replace("IFCNORMALISEDRATIOMEASURE(0.55)","IFCNORMALISEDRATIOMEASURE(1.E0)")));
  assert.notDeepEqual(expected,source);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity")?.disabled');
  await set("entity-search","996");
  await until('Array.from(document.querySelectorAll("#entity option")).some(option=>option.value==="996")');
  await set("entity","996");
  await click("inspect-properties");
  const option='Array.from(document.querySelectorAll("#property-selector option")).find(o=>o.value==="o:5682:5681:5680")';
  await until('!!('+option+')');
  await set("property-selector",await evaluate(option+'?.value'));
  await click("earlier-property-check");
  await until('!document.querySelector("#property-apply")?.disabled');
  assert.equal(await evaluate('document.querySelector("#property-number").value'),"55.E-2");
  assert.equal(await evaluate('document.querySelector("#property-type").textContent'),"IFCNORMALISEDRATIOMEASURE");
  await set("property-number",localized?"1,000000000000000001":"1.000000000000000001");
  await click("property-apply");
  await captureExactIfc({...c,input:source});
  await set("property-number","1");
  if(localized){
    await set("language","en");
    assert.equal(await evaluate('document.querySelector("#property-number").value'),"1");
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
  const output=fileURLToPath(new URL("./🗑️generated/ifc4-ratio-firefox-edit.ifc",import.meta.url));
  await writeFile(output,edited);
  return {sha256:createHash("sha256").update(edited).digest("hex"),exactHistory:true,localized};
}

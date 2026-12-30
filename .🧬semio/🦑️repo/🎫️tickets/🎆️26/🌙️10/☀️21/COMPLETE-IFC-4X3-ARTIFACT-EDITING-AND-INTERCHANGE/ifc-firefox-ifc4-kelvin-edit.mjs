/** 🔢 Verifies exact native IFC4 signed Kelvin edit history in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkIfc4KelvinEdit(c) {
  const {context,command,evaluate,until,set,click}=c;
  const localized=process.argv.includes("--german-kelvin");
  if(localized)await set("language","de");
  const original=await readFile(resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc/🔥️energy/energy-4.ifc"),"utf8");
  assert.equal(createHash("sha256").update(original).digest("hex"),"fc37eb3fe48842376ad4014f0a0b1ca9c16ee9eb5e2cb4ede0ebcbc555d6b8bf");
  const source=Buffer.from(original.replace("(#8,#9,#10,#11)","(#8,#9,#10,#11,#999994)").replace("ENDSEC;\nEND-ISO-10303-21;","#999994=IFCSIUNIT(*,.THERMODYNAMICTEMPERATUREUNIT.,$,.KELVIN.);\nENDSEC;\nEND-ISO-10303-21;"));
  assert.equal(createHash("sha256").update(source).digest("hex"),"f4aefa19c184fde100e78b7df72877c812d39d40ca1737e65e1bfc9a80ffb513");
  const path=fileURLToPath(new URL("./🗑️generated/ifc4-kelvin-firefox-input.ifc",import.meta.url));await writeFile(path,source);
  const expected=Buffer.from(source.toString().replace("IFCTHERMODYNAMICTEMPERATUREMEASURE(291.15)","IFCTHERMODYNAMICTEMPERATUREMEASURE(-25.E-1)"));
  assert.notDeepEqual(expected,source);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity")?.disabled');
  await set("entity-search","3251");
  await set("entity","3251");
  await click("inspect-properties");
  const option='Array.from(document.querySelectorAll("#property-selector option")).find(o=>o.value==="o:5896:5895:5891")';
  await until('!!('+option+')');
  await set("property-selector",await evaluate(option+'?.value'));
  await click("earlier-property-check");
  await until('!document.querySelector("#property-apply")?.disabled');
  assert.equal(await evaluate('document.querySelector("#property-number").value'),"291.15");
  assert.ok((await evaluate('document.querySelector("#property-type").textContent')).includes(localized?"Projekteinheit: K":"Project unit: K"));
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
  const output=fileURLToPath(new URL("./🗑️generated/ifc4-kelvin-firefox-edit.ifc",import.meta.url));
  await writeFile(output,edited);
  return {sha256:createHash("sha256").update(edited).digest("hex"),exactHistory:true,localized};
}

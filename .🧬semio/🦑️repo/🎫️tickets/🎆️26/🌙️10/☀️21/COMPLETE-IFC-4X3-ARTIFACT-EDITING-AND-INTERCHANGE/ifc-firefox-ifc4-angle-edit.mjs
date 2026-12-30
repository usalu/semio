/** 🔢 Verifies exact native IFC4 signed angle edit history in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkIfc4AngleEdit(c) {
  const {context,command,evaluate,until,set,click}=c;
  const localized=process.argv.includes("--german-angle");
  if(localized)await set("language","de");
  const path=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc");
  const source=await readFile(path),before=source.toString();
  const expected=Buffer.from(before.replace(/^#1198=.*$/mu,record=>record.replace("IFCPLANEANGLEMEASURE(0.1)","IFCPLANEANGLEMEASURE(-25.E-1)")));
  assert.equal(createHash("sha256").update(source).digest("hex"),"0fc7870a8c2a9a7883836b3e7445c1a11fe0d8c9f12dccce617754c7341d7e78");
  assert.notDeepEqual(expected,source);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity")?.disabled');
  await set("entity","512");
  await click("inspect-properties");
  const option='Array.from(document.querySelectorAll("#property-selector option")).find(o=>o.value==="o:1201:1200:1198")';
  await until('!!('+option+')');
  await set("property-selector",await evaluate(option+'?.value'));
  await click("earlier-property-check");
  await until('!document.querySelector("#property-apply")?.disabled');
  assert.equal(await evaluate('document.querySelector("#property-number").value'),"0.1");
  assert.ok((await evaluate('document.querySelector("#property-type").textContent')).includes(localized?"Projekteinheit: rad":"Project unit: rad"));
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
  const output=fileURLToPath(new URL("./🗑️generated/ifc4-angle-firefox-edit.ifc",import.meta.url));
  await writeFile(output,edited);
  return {sha256:createHash("sha256").update(edited).digest("hex"),exactHistory:true,localized};
}

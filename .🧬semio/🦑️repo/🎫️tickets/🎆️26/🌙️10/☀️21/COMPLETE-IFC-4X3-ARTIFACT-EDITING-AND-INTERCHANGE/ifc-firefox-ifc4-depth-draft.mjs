/** 🦊 Verifies that stock Firefox preserves depth drafts only for their selected column. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

const fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc");

export async function checkDepthDraft(controls){
  const {context,command,evaluate,until,set,click}=controls;
  const source=await readFile(fixture);
  const oldDepth="#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,3.);";
  const changed=Buffer.from(source.toString().replace(oldDepth,"#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,.5);"));
  assert.notDeepEqual(changed,source);
  await set("language","de");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[fixture]});
  await until('!document.querySelector("#entity")?.disabled');
  await set("entity","512");
  const value=()=>evaluate('document.querySelector("#ifc-column-depth").value');
  const disabled=()=>evaluate('document.querySelector("#ifc-column-depth-apply").disabled');
  const prompt='document.querySelector("#diagnostic-navigation-confirm").open';
  await set("ifc-column-depth",",5");
  await until('!document.querySelector("#ifc-column-depth-apply").disabled');
  await set("entity","520");
  await until(prompt);
  await click("diagnostic-navigation-keep");
  assert.equal(await value(),",5");
  await set("entity","520");
  await until(prompt);
  await click("diagnostic-navigation-discard");
  await set("entity","512");
  assert.equal(await value(),"");
  assert.equal(await disabled(),true);
  await captureExactIfc({...controls,input:source});
  await click("ifc-column-depth-inspect");
  await until('document.querySelector("#ifc-column-depth-inspection").textContent==="Extrusionstiefe: 3. m"');
  await set("ifc-column-depth","0");
  assert.equal(await disabled(),true);
  await set("ifc-column-depth",",5");
  await click("ifc-column-depth-apply");
  await until('!document.querySelector("#undo").disabled');
  assert.equal(await value(),"");
  await captureExactIfc({...controls,input:changed});
  await click("ifc-column-depth-inspect");
  await until('document.querySelector("#ifc-column-depth-inspection").textContent==="Extrusionstiefe: .5 m"');
  await click("undo");
  await until('!document.querySelector("#redo").disabled');
  await captureExactIfc({...controls,input:source});
  const sha=bytes=>createHash("sha256").update(bytes).digest("hex");
  return {kept:true,discarded:true,invalidLocked:true,inspectionExact:true,original:sha(source),edit:sha(changed),exactUndo:true};
}

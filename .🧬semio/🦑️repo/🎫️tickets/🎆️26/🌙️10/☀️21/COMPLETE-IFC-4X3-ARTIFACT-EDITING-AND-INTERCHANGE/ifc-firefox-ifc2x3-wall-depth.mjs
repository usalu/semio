/** 🦊 Verifies IFC2X3 wall-depth authoring and native downloads in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import cases from "./ifc2x3-wall-depth-cases.json" with {type:"json"};
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkWallDepth(controls){
  const {context,command,evaluate,until,set,click}=controls;
  const fixture=resolve(cases.fixture),source=await readFile(fixture);
  const old="#270541= IFCEXTRUDEDAREASOLID(#270539,#270540,#19,450.);";
  const updated=Buffer.from(source.toString().replace(old,old.replace("450.","600.5")));
  assert.notDeepEqual(updated,source);
  await set("language","de");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[fixture]});
  await until('!document.querySelector("#entity-search")?.disabled');
  await set("entity-search","#270549");
  await until('!!document.querySelector(\'#entity option[value="270549"]\')');
  await set("entity","270549");
  await click("ifc-column-depth-inspect");
  await until('document.querySelector("#ifc-column-depth-inspection").textContent==="Extrusionstiefe: 450. mm"');
  assert.equal(await evaluate('document.querySelector("#ifc-column-depth").labels[0].textContent'),"Extrusionstiefe (mm)");
  const canvas=await evaluate('document.querySelector("#view").toDataURL()');
  await set("ifc-column-depth","600,5");
  await click("ifc-column-depth-apply");
  await until('!document.querySelector("#undo").disabled');
  await captureExactIfc({...controls,input:updated});
  assert.notEqual(await evaluate('document.querySelector("#view").toDataURL()'),canvas);
  await click("undo");
  await until('!document.querySelector("#redo").disabled');
  await captureExactIfc({...controls,input:source});
  await click("redo");
  await until('document.querySelector("#redo").disabled');
  await captureExactIfc({...controls,input:updated});
  return {native:true,history:true,sha256:createHash("sha256").update(updated).digest("hex")};
}

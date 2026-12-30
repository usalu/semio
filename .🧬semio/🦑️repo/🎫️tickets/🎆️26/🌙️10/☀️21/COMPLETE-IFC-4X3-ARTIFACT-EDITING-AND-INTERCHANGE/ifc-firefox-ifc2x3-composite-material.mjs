/** 🦊 Verifies exact material edits on the IFC2X3 composite preview in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

const fixture=fileURLToPath(new URL("./🗑️generated/r8334-composite-exports/composite-input.ifc",import.meta.url));
const sha=bytes=>createHash("sha256").update(bytes).digest("hex");

export async function checkMaterialReplace2(controls){
  const {context,command,evaluate,until,set,click}=controls;
  const source=await readFile(fixture),edited=Buffer.from(source.toString().replace("(#104),#13);","(#104),#25);"));
  assert.notDeepEqual(edited,source);
  await set("language","de");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[fixture]});
  await until('!document.querySelector("#entity-search")?.disabled');
  await set("entity-search","104");
  const query=selector=>"!!document.querySelector("+JSON.stringify(selector)+")";
  await until(query('#entity option[value="104"]'));
  await set("entity","104");
  await click("inspect-materials");
  await until(query('#material-rows button[data-material-id="13"]'));
  await click("material-create-title");
  if(await evaluate('document.querySelector("#material-edit-mode").getClientRects().length'))await click("material-edit-mode");
  assert.match(await evaluate('document.querySelector("#material-replace-note").textContent'),/Nur die Materialzuordnung/u);
  await set("material-create-existing","25");
  await click("material-create-apply");
  const capture=async (button,input)=>{
    await until('!document.querySelector("#'+button+'").disabled');
    await until('!document.querySelector("#export").disabled');
    await captureExactIfc({...controls,input});
  };
  await capture("undo",edited);
  await click("inspect-materials");
  await until(query('#material-rows button[data-material-id="25"]'));
  await set("language","en");
  assert.match(await evaluate('document.querySelector("#material-status").textContent'),/assignment can be replaced/u);
  await click("undo");
  await capture("redo",source);
  await click("redo");
  await until('document.querySelector("#redo").disabled');
  await capture("undo",edited);
  return {product:104,relation:233,from:13,to:25,sourceSha256:sha(source),editedSha256:sha(edited),languages:["de","en"],exactHistory:true};
}

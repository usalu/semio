/** 🏗️ Checks the original IPE200 material dimensions and exact native export in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkIProfileMaterial(c){
  const {context,command,evaluate,until,set,click}=c;
  const file=resolve(root,"🧪️fixtures/official/beam-varying-profiles.ifc"),source=await readFile(file);
  await set("language","de");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[file]});
  await until('!document.querySelector("#entity-search")?.disabled');
  await set("entity-search","210");
  await until('!!document.querySelector(\'#entity option[value="210"]\')');
  await set("entity","210");
  assert.equal(await evaluate('document.querySelector("#focus-selection").disabled'),false);
  await click("inspect-materials");
  const row=id=>"document.querySelector("+JSON.stringify("#material-rows button[data-material-id="+JSON.stringify(id)+"]")+")";
  await until("!!"+row("219"));
  for(const id of ["219","205","203","202"])await evaluate(row(id)+".click();true");
  assert.match(await evaluate('document.querySelector("#material-title").textContent'),/IPE200/u);
  const fields=await evaluate('document.querySelector("#material-attributes").textContent');
  for(const value of ["Gesamtbreite","Stegdicke","100 mm","200 mm","5.6 mm","8.5 mm","12 mm"])assert.ok(fields.includes(value),fields);
  await click("material-back");
  assert.equal(await evaluate('document.activeElement?.dataset.materialId'),"202");
  assert.match(await evaluate('document.querySelector("#material-rows").textContent'),/S355JR/u);
  assert.equal(await evaluate('document.querySelector("#undo").disabled'),true);
  await captureExactIfc({...c,input:source});
  return {product:210,profile:202,language:"de",sourceSha256:createHash("sha256").update(source).digest("hex")};
}

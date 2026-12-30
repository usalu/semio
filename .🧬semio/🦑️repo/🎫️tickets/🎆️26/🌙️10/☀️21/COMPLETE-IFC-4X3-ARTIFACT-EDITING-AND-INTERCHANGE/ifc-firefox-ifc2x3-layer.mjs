/** 🧱 Checks an original IFC2X3 shared wall's material hierarchy in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkIfc2x3Layer(c){
  const {context,command,evaluate,until,set,click}=c;
  const file=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc/👪️groups/👪️groups.ifc");
  const source=await readFile(file);
  await set("language","de");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[file]});
  await until('!document.querySelector("#entity-search")?.disabled');
  await set("entity-search","46");
  await until('!!document.querySelector(\'#entity option[value="46"]\')');
  await set("entity","46");
  assert.equal(await evaluate('document.querySelector("#focus-selection").disabled'),false);
  await click("inspect-materials");
  const row=id=>"document.querySelector("+JSON.stringify("#material-rows button[data-material-id="+JSON.stringify(id)+"]")+")";
  await until("!!"+row("78"));
  const status=await evaluate('document.querySelector("#material-status").textContent');
  assert.match(status,/4 zugeordnete Objekte/u);
  assert.match(status,/Schreibgeschützt/u);
  await evaluate(row("78")+".click();true");
  assert.match(await evaluate('document.querySelector("#material-attributes").textContent'),/-0[.,]12 m/u);
  for(const id of ["29","28"])await evaluate(row(id)+".click();true");
  assert.match(await evaluate('document.querySelector("#material-attributes").textContent'),/Schichtdicke.*0[.,]24 m/u);
  await click("material-back");
  assert.equal(await evaluate('document.activeElement?.dataset.materialId'),"28");
  assert.equal(await evaluate('document.querySelector("#create-material-assignment").hidden'),true);
  await captureExactIfc({...c,input:source});
  return {product:46,usage:78,layer:28,relatedObjects:4,language:"de",sourceSha256:createHash("sha256").update(source).digest("hex")};
}

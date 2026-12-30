/** 🎨 Verifies direct IFC type material ownership and native export in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkMaterialDirect({context,command,evaluate,until,set,click,downloadEvents,downloads,pause}) {
  const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/column-extruded-solid.ifc");
  const input=await readFile(fixture);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[fixture]});
  await until('!document.querySelector("#entity")?.disabled');
  const buttons='document.querySelectorAll("#material-rows button")';
  const rows=()=>evaluate(`JSON.stringify(Array.from(${buttons},button=>button.textContent))`).then(JSON.parse);
  await set("entity","207");
  await click("inspect-materials");
  await until(`${buttons}.length === 1`);
  const direct=(await rows())[0];
  assert.match(direct,/Type · #206 · #207/u);
  assert.doesNotMatch(direct,/via/u);
  await set("language","de");
  await until(`${buttons}[0]?.textContent.includes("Typ · #206 · #207")`);
  const german=(await rows())[0];
  await set("language","en");
  await set("entity","210");
  await click("inspect-materials");
  await until(`${buttons}.length === 2`);
  const occurrence=await rows();
  assert.match(occurrence[0],/Occurrence · #220/u);
  assert.match(occurrence[1],/Type · #206 · #207 · via #208/u);
  let profile;
  if(process.argv.includes("--profile-name")){
    for(const id of [219,205,203,202]){
      const selector='#material-rows button[data-material-id="'+id+'"]';
      await until(`!!document.querySelector(${JSON.stringify(selector)})`);
      await evaluate(`document.querySelector(${JSON.stringify(selector)}).click()`);
    }
    const title='document.querySelector("#material-title")?.textContent';
    await until(`${title}?.includes("IPE200")`);
    const english=await evaluate(title);
    assert.match(english,/#202 · IFCISHAPEPROFILEDEF · IPE200/u);
    await set("language","de");
    await until(`${title}?.includes("IPE200")`);
    profile={english,german:await evaluate(title)};
  }
  await captureExactIfc({context,click,downloadEvents,downloads,pause,input});
  return {direct,german,occurrence,profile,sha256:createHash("sha256").update(input).digest("hex")};
}

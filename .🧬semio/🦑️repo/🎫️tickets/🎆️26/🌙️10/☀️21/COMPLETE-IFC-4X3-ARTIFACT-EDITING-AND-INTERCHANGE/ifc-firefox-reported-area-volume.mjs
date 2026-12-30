/** 📐 Verifies original IFC2X3 reported area and volume with exact source history in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkReportedAreaVolume(c) {
  const {context,command,evaluate,until,set,click}=c;
  const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
  const source=await readFile(path);
  const area=Buffer.from(source.toString().replace("#55=IFCQUANTITYAREA('NetArea',$,$,25.749999999991743);","#55=IFCQUANTITYAREA('NetArea',$,$,3.E1);"));
  const both=Buffer.from(area.toString().replace("#53=IFCQUANTITYVOLUME('NetVolume',$,$,6.437500000000378);","#53=IFCQUANTITYVOLUME('NetVolume',$,$,75.E-1);"));
  assert.notDeepEqual(area,source);
  assert.notDeepEqual(both,area);
  await set("language","en");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity-search")?.disabled');
  await set("entity-search","44");
  await until('!!document.querySelector(\'#entity option[value="44"]\')');
  await set("entity","44");
  await until('document.querySelector("#download-preview")?.matches(":enabled")');
  const screenshot=()=>evaluate('document.querySelector("#view").toDataURL()');
  const originalView=await screenshot();
  const ready=async()=>until('document.querySelector("#export")?.matches(":enabled")');
  const edit=async(id,unit,value)=>{
    await until('document.querySelector("#inspect-properties")?.matches(":enabled")');
    await click("inspect-properties");
    const option="o:57:56:"+id;
    const selector='#property-selector option[value="'+option+'"]';
    await until("!!document.querySelector("+JSON.stringify(selector)+")");
    await set("property-selector",option);
    await click("earlier-property-check");
    await until('document.querySelector("#property-apply")?.matches(":enabled")');
    const type=await evaluate('document.querySelector("#property-type").textContent');
    assert.ok(type.includes("Project unit: "+unit));
    assert.equal(await evaluate('document.querySelector("#property-number").getAttribute("aria-describedby")'),"property-type earlier-quantity-note");
    assert.equal(await evaluate('document.querySelector("#property-number").labels[0].contains(document.querySelector("#earlier-quantity-note"))'),false);
    await set("property-number",value);
    await click("property-apply");
    await ready();
  };
  await edit(55,"m²","30");
  await captureExactIfc({...c,input:area});
  await edit(53,"m³","7.5");
  await captureExactIfc({...c,input:both});
  await until('document.querySelector("#download-preview")?.matches(":enabled")');
  assert.equal(await screenshot(),originalView);
  for(const input of [area,source]){
    await click("undo");
    await ready();
    await captureExactIfc({...c,input});
  }
  for(const input of [area,both]){
    await click("redo");
    await ready();
    await captureExactIfc({...c,input});
  }
  return {quantities:[55,53],units:["m²","m³"],exactHistory:true,rasterUnchanged:true,sha256:createHash("sha256").update(both).digest("hex")};
}

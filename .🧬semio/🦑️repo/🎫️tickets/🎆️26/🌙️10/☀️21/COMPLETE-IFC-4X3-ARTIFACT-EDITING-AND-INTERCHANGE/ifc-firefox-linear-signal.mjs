/** 🎛️ Verifies the authored IFC signal in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkLinearSignal({context,command,evaluate,until,set,click,downloadEvents,downloads,pause}) {
  const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/linear-placement-of-signal.ifc");
  const input=await readFile(fixture);
  const sha256=createHash("sha256").update(input).digest("hex");
  assert.equal(sha256,"3c6b97f7a82f1a1d114233702e876f387a03701be0d8a621685e5773ce664c97");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[fixture]});
  await until('!document.querySelector("#entity")?.disabled');
  await set("entity-search","#3020");
  await until('!!document.querySelector(\'#entity option[value="3020"]\')');
  await set("entity","3020");
  await until('!document.querySelector("#focus-selection")?.disabled');
  await click("focus-selection");
  await evaluate("new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve(true))))");
  await until('document.querySelector("#frame-controls").hidden');
  const selected=await evaluate(`(()=>{
    const canvas=document.querySelector("#view");
    const pixels=canvas.getContext("2d").getImageData(0,0,canvas.width,canvas.height).data;
    let count=0;
    for(let i=0;i<pixels.length;i+=4) if(pixels[i]>220&&pixels[i+1]>150&&pixels[i+2]<170&&pixels[i+3]) count++;
    return count;
  })()`);
  assert.ok(selected>20,"focused IFC signal did not paint selected pixels");
  await evaluate('(()=>{const panel=document.querySelector("#diagnostics");panel.open=true;panel.dispatchEvent(new Event("toggle"));return true})()');
  const row=`Array.from(document.querySelectorAll("#diagnostic-rows li")).find(node=>node.textContent.includes("geometry.linear-placement-fallback")&&node.textContent.includes("#3020"))`;
  await until(`!!(${row})`);
  assert.match(await evaluate(`(${row}).textContent`),/#3021.*#6303/u);
  const english=await evaluate(`(${row}).querySelector("span").textContent`);
  assert.equal(english,"Preview uses the authored Cartesian fallback for linear placement; it is not independently verified.");
  await set("language","de");
  const german="Die Vorschau verwendet die angegebene kartesische Ersatzplatzierung; sie wurde nicht unabhängig geprüft.";
  await until(`(${row})?.querySelector("span").textContent === ${JSON.stringify(german)}`);
  await captureExactIfc({context,click,downloadEvents,downloads,pause,input});
  return {selected,sha256,english,german,product:3020,placement:3021,cartesianAxis:6303};
}

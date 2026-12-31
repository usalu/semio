/** 🦊 Verifies both authored earlier-edition ceilings in the stock Firefox renderer. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";
import witness from "./ifc-earlier-curved-ceiling-cases.json";

const fixtures=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures");
export async function checkEarlierCeilings(c){
  const {context,command,evaluate,until,set,click}=c,results=[];
  for(const record of witness.cases){
    const fixture=resolve(fixtures,record.file),original=await readFile(fixture);
    assert.equal(createHash("sha256").update(original).digest("hex"),record.sha256);
    await set("language","de");
    const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
    assert.equal(nodes.length,1);
    await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[fixture]});
    await until('!document.querySelector("#entity-search")?.disabled');
    await set("entity-search",String(record.product));
    const option='#entity option[value="'+record.product+'"]';
    await until("!!document.querySelector("+JSON.stringify(option)+")");
    await set("entity",String(record.product));
    assert.equal(await evaluate('document.querySelector("#focus-selection").disabled'),false);
    await click("focus-selection");
    await until('!document.querySelector("#download-preview")?.disabled');
    const pixels=await evaluate(`(()=>{const canvas=document.querySelector("#view");const data=canvas.getContext("2d").getImageData(0,0,canvas.width,canvas.height).data;let count=0;for(let i=3;i<data.length;i+=4)if(data[i])count++;return count;})()`);
    assert.ok(pixels>100);
    await evaluate('document.querySelector("#diagnostics").open=true; true');
    const literal="angenäherte Oberflächenvorschau";
    await until('document.querySelector("#diagnostic-rows")?.textContent?.includes('+JSON.stringify(literal)+')');
    const rows=JSON.parse(await evaluate('JSON.stringify([...document.querySelectorAll("#diagnostic-rows li")].map(row=>row.textContent))'));
    assert.equal(rows.filter(row=>row.includes("#"+record.product)&&row.includes(literal)).length,1);
    await captureExactIfc({...c,input:original});
    results.push({edition:record.schema,occurrence:record.product,visiblePixels:pixels,exactBytes:true});
  }
  return results;
}

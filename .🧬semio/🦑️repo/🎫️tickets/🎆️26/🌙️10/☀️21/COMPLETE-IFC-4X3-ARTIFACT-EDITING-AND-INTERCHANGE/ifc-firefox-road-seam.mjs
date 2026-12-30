/** 🛣️ Checks the original repaired road preview and unchanged source in Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

const cases=Object.freeze({
  terrain:{file:"Building-Landscaping.ifc",sha256:"93253acebf6c2d9bfeb1300c3c8d2fdf663ea24746e5cddb8392aaf50f9a0ca8",product:"66",item:"71"},
  road:{file:"Infra-Road.ifc",sha256:"a3cb29433d7176bd31ff7535a596b5d7cd4eb7f2fb0eb6eee451612063c1f167",product:"553",item:"480"},
  hvac:{file:"Building-Hvac.ifc",sha256:"22891586f153793d098811caec8a510cd404f6c2f1979fb329eeeebc3f475642",product:"99",item:"108"},
});

export async function checkRoadSeam(c,kind="road") {
  const {context,command,evaluate,until,set,click}=c,fixture=cases[kind];
  assert.ok(fixture);
  const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert",fixture.file);
  const input=await readFile(path),sha256=createHash("sha256").update(input).digest("hex");
  assert.equal(sha256,fixture.sha256);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity-search")?.disabled');
  await set("entity-search","#"+fixture.product);
  await until(`!!document.querySelector('#entity option[value="${fixture.product}"]')`);
  await set("entity",fixture.product);
  await until('!document.querySelector("#focus-selection")?.disabled');
  await click("focus-selection");
  await until('!document.querySelector("#download-preview")?.disabled');
  const opaque=await evaluate('(()=>{const canvas=document.querySelector("#view");const pixels=canvas.getContext("2d").getImageData(0,0,canvas.width,canvas.height).data;let count=0;for(let i=3;i<pixels.length;i+=4)if(pixels[i])count++;return count;})()');
  assert.ok(opaque>100);
  await evaluate('document.querySelector("#diagnostics").open=true');
  const warning=await evaluate('Array.from(document.querySelectorAll("#diagnostic-rows li")).find(row=>row.textContent.includes('+JSON.stringify("#"+fixture.item)+'))?.textContent');
  assert.match(warning??"",/Warning.*(repair|split|collinear|degenerate)/iu);
  await captureExactIfc({...c,input});
  return {sha256,entity:fixture.product,opaque,warning,exactDownload:true};
}

/** 🏛️ Checks the original rounded IFC2x3 I-profile preview and unchanged source in Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkWellnessProfile(c) {
  const {context,command,evaluate,until,set,click}=c;
  const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc");
  const input=await readFile(path),sha256=createHash("sha256").update(input).digest("hex");
  assert.equal(sha256,"727fd6bdef74a7d0a059bc21c24f3c4666b125e80bda64753f19a26b7c6df51e");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity-search")?.disabled');
  await set("entity-search","#619887");
  await until(`!!document.querySelector('#entity option[value="619887"]')`);
  await set("entity","619887");
  await until('!document.querySelector("#focus-selection")?.disabled');
  await click("focus-selection");
  await until('!document.querySelector("#download-preview")?.disabled');
  const opaque=await evaluate('(()=>{const canvas=document.querySelector("#view");const pixels=canvas.getContext("2d").getImageData(0,0,canvas.width,canvas.height).data;let count=0;for(let i=3;i<pixels.length;i+=4)if(pixels[i])count++;return count;})()');
  assert.ok(opaque>100);
  await captureExactIfc({...c,input});
  return {sha256,entity:"619887",opaque,exactDownload:true};
}

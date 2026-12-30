/** 🎢 Exercises the authored fixed-reference body in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

export async function checkFixedReference(c) {
  const {context,command,evaluate,until,set,click}=c;
  const file=resolve(root,"🧪️fixtures/official/fixed-reference-swept-area-solid.ifc");
  const source=await readFile(file);
  await set("language","en");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[file]});
  await until('!document.querySelector("#entity-search")?.disabled');
  await set("entity-search","107");
  await until('!!document.querySelector(\'#entity option[value="107"]\')');
  await set("entity","107");
  await click("focus-selection");
  await until('document.querySelector("#download-preview")?.matches(":enabled")');
  const fill=JSON.parse(await evaluate(`(() => {
    const canvas=document.querySelector("#view");
    const rgba=canvas.getContext("2d").getImageData(0,0,canvas.width,canvas.height).data;
    let visible=0;
    for(let i=3;i<rgba.length;i+=4) if(rgba[i]) visible++;
    return JSON.stringify([visible,canvas.width*canvas.height]);
  })()`));
  assert.ok(fill[0]>1000 && fill[0]<fill[1]*0.75, JSON.stringify(fill));
  const bytes=await captureExactIfc({...c,input:source});
  return {visiblePixels:fill[0],exactNativeSha256:createHash("sha256").update(bytes).digest("hex")};
}

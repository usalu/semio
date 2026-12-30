/** 🎞️ Verifies the uncached fixed-reference history repaint in stock Firefox. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import fixture from "./ifc-fixed-station-cases.json";

export async function checkUncachedFixedStations(c) {
  const {context,command,evaluate,until,set,click}=c;
  const file=resolve(root,"🧪️fixtures/official",fixture.file),original=await readFile(file);
  const edited=Buffer.from(original.toString().replace("IFCLENGTHMEASURE(300.), IFCLENGTHMEASURE(600.), #121","IFCLENGTHMEASURE(325.), IFCLENGTHMEASURE(575.), #121"));
  const select=async()=>{
    await until('!document.querySelector("#entity-search")?.disabled');
    await set("entity-search",fixture.product);
    await until('!!document.querySelector(\'#entity option[value="107"]\')');
    await set("entity",fixture.product);
  };
  const fitImage=async()=>{
    await until('document.querySelector("#focus-selection")?.matches(":enabled")');
    await click("focus-selection");
    await until('document.querySelector("#download-preview")?.matches(":enabled")');
    return evaluate(`(async()=>{
      const png=document.querySelector("#view").toDataURL();
      const bytes=await crypto.subtle.digest("SHA-256",new TextEncoder().encode(png));
      return Array.from(new Uint8Array(bytes),n=>n.toString(16).padStart(2,"0")).join("");
    })()`);
  };
  await set("language","en");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[file]});
  await select();
  const before=await fitImage();
  await click("inspect-geometry");
  await until('document.querySelector("#station-apply")?.matches(":enabled")');
  await set("station-start",String(fixture.after[0]));
  await set("station-end",String(fixture.after[1]));
  await click("station-apply");
  await until('document.querySelector("#undo")?.matches(":enabled")');
  const after=await fitImage();
  assert.notEqual(after,before);
  await evaluate('document.querySelector("#delete-occurrence summary").click()');
  await click("delete-occurrence-apply");
  await until('!document.querySelector(\'#entity option[value="107"]\')');
  await click("undo");
  await until('document.querySelector("#redo")?.matches(":enabled")');
  await select();
  assert.equal(await evaluate('document.querySelector("#station-form").hidden'),true);
  assert.equal(await fitImage(),after);
  await click("undo");
  await until('document.querySelector("#undo")?.disabled');
  await until('document.querySelector("#export")?.matches(":enabled") && document.querySelector("#undo")?.disabled');
  await captureExactIfc({...c,input:original});
  assert.equal(await fitImage(),before);
  await click("redo");
  await until('document.querySelector("#undo")?.matches(":enabled")');
  await until('document.querySelector("#export")?.matches(":enabled") && document.querySelector("#undo")?.matches(":enabled")');
  await captureExactIfc({...c,input:edited});
  assert.equal(await fitImage(),after);
  return {before,after,exactSource:true,uncachedHistory:true};
}

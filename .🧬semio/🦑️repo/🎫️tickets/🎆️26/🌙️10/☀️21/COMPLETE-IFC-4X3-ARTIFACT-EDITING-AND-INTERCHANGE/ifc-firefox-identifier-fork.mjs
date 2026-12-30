/** 🧬 Checks the native IFC2x3 local Identifier workflow in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkIdentifierFork(c) {
  const {context,command,evaluate,until,set,click}=c;
  const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc");
  const source=await readFile(path);
  const sha=(bytes)=>createHash("sha256").update(bytes).digest("hex");
  assert.equal(sha(source),"727fd6bdef74a7d0a059bc21c24f3c4666b125e80bda64753f19a26b7c6df51e");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity")?.disabled && !document.querySelector("#export")?.disabled');
  await set("entity","246");
  const inspect=async id=>{
    await click("inspect-properties");
    const option='document.querySelector("#property-selector option[value=\\"o:351:324:'+id+'\\"]")';
    await until("!!"+option);
    await set("property-selector","o:351:324:"+id);
  };
  await inspect("323");
  const field='document.querySelector("#property-value")';
  assert.equal(await evaluate(field+".value"),"Generic 150mm - Filled");
  await set("language","de");
  await click("earlier-property-fork");
  await set("property-value","Lokale Tür");
  await click("earlier-property-fork");
  await until('!document.querySelector("#undo")?.disabled');
  await inspect("715300");
  assert.equal(await evaluate(field+".value"),"Lokale Tür");
  await click("earlier-property-check");
  await until('!document.querySelector("#property-apply")?.disabled');
  await set("property-value","Lokale Tür 2");
  await click("property-apply");
  await until('!document.querySelector("#export")?.disabled');
  const output=await captureExactIfc(c);
  assert.equal(sha(output),"d978e0b6a01386c8b983474310b7a2eabe2af055ddfd91cff3d5d2094c288006");
  for(let turn=0;turn<2;turn++){
    await click("undo");
    await until('!document.querySelector("#export")?.disabled && !document.querySelector("#redo")?.disabled');
  }
  await captureExactIfc({...c,input:source});
  for(let turn=0;turn<2;turn++){
    await click("redo");
    await until('!document.querySelector("#export")?.disabled && !document.querySelector("#undo")?.disabled');
  }
  await captureExactIfc({...c,input:output});
  const file=fileURLToPath(new URL("./🗑️generated/ifc2x3-shared-fork-firefox.ifc",import.meta.url));
  await writeFile(file,output);
  return {original:sha(source),output:sha(output),clone:715300,exactHistory:true};
}

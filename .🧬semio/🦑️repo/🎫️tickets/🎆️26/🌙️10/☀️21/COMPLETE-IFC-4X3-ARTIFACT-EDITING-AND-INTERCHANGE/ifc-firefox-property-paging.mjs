/** 🕹️ Checks IFC4.3 property pagination focus in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkPropertyPaging(c) {
  const {context,command,evaluate,until,set,click}=c;
  const path=fileURLToPath(new URL("./🗑️generated/ifc4x3-property-paging-original.ifc",import.meta.url));
  const source=await readFile(path);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity")?.disabled && document.querySelector("#document-filename")?.textContent==="ifc4x3-property-paging-original.ifc"');
  await set("entity","16");
  await click("inspect-properties");
  await until('!document.querySelector("#property-pages")?.hidden && !document.querySelector("#property-next")?.disabled');
  const focus=()=>evaluate("document.activeElement?.id");
  const selected=()=>evaluate('document.querySelector("#property-selector").value');
  await evaluate('document.querySelector("#property-next").focus()');
  await click("property-next");
  assert.equal(await selected(),"356");
  assert.equal(await focus(),"property-next");
  await set("property-number","9.25");
  await click("property-next");
  assert.equal(await focus(),"diagnostic-navigation-keep");
  await click("diagnostic-navigation-discard");
  assert.equal(await selected(),"612");
  assert.equal(await focus(),"property-selector");
  await click("property-previous");
  await click("property-previous");
  assert.equal(await selected(),"100");
  assert.equal(await focus(),"property-selector");
  await captureExactIfc({...c,input:source});
  return {pages:3,sourceSha256:createHash("sha256").update(source).digest("hex"),exactDownload:true};
}

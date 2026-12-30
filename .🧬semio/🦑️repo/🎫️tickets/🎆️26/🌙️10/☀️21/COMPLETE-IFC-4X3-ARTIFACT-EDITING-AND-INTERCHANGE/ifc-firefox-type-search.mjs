/** 🔎 Verifies exact-byte export and bounded text search in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkTypeSearch(c) {
  const {context,command,evaluate,until,set}=c;
  const path=fileURLToPath(new URL("./🗑️generated/ifc-type-search-original.ifc",import.meta.url));
  const source=await readFile(path);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity")?.disabled && document.querySelector("#document-filename")?.textContent==="ifc-type-search-original.ifc"');
  await set("entity","16");
  await set("language","de");
  await evaluate('(()=>{window.typeWork=0;const lower=String.prototype.toLocaleLowerCase;String.prototype.toLocaleLowerCase=function(locale){if(String(this)==="IFCGROUP"||String(this)==="IFCWALL")window.typeWork++;return lower.call(this,locale);};})()');
  await set("entity-search","ifcgroup");
  await until('document.querySelector("#search-result").textContent.endsWith(" / 6144")');
  const first=await evaluate("window.typeWork");
  assert.equal(first,2);
  await set("entity-search","A\u0308nderung");
  await until('document.querySelector("#search-result").textContent.endsWith(" / 33")');
  assert.equal(await evaluate("window.typeWork"),4);
  assert.equal(await evaluate('document.querySelector("#entity").value'),"16");
  await captureExactIfc({...c,input:source});
  return {normalizedTypesPerQuery:first,groups:6144,names:33,exactDownload:true,sourceSha256:createHash("sha256").update(source).digest("hex")};
}

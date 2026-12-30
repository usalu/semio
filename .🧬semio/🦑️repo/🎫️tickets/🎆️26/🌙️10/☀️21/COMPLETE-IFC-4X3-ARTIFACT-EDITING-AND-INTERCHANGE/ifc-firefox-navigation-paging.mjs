/** 🧭 Checks search and hierarchy focus boundaries in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkNavigationPaging(c) {
  const {context,command,evaluate,until,set,click}=c;
  const path=fileURLToPath(new URL("./🗑️generated/ifc-navigation-paging-original.ifc",import.meta.url));
  const source=await readFile(path);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
  await until('!document.querySelector("#entity")?.disabled && document.querySelector("#document-filename")?.textContent==="ifc-navigation-paging-original.ifc"');
  await set("entity","16");
  await set("entity-search","Paged group");
  await until('document.querySelector("#search-result").textContent==="1–256 / 513"');
  const focused=()=>evaluate("document.activeElement?.id");
  for(const id of ["search-next","search-previous"]){
    await click(id);
    await click(id);
    assert.equal(await focused(),"entity");
  }
  await click("spatial-open");
  await evaluate('document.querySelector(\'[data-spatial-open="8"]\').click()');
  await until('document.querySelector("#spatial-page").textContent==="1–64 / 129"');
  for(const id of ["spatial-next","spatial-previous"]){
    await click(id);
    await click(id);
    assert.equal(await focused(),"spatial-title");
  }
  assert.equal(await evaluate('document.querySelector("#entity").value'),"16");
  await captureExactIfc({...c,input:source});
  return {groups:513,storeys:129,exactDownload:true,sourceSha256:createHash("sha256").update(source).digest("hex")};
}

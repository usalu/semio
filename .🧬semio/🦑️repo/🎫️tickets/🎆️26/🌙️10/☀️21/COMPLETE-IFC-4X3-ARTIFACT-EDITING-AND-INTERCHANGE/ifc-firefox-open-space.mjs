/** 🌐 Checks original open space diagnostics and exact native export in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkOpenSpace(c){
  const {context,command,evaluate,until,set}=c;
  const file=resolve(root,"🧪️fixtures/official-cert/Building-Architecture.ifc"),source=await readFile(file);
  assert.equal(createHash("sha256").update(source).digest("hex"),"96e7103812b15b65eb1fd7802d36b9962833485dce5ead4f440bbf529530881d");
  await set("language","de");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[file]});
  await until('!document.querySelector("#entity-search")?.disabled');
  await evaluate('document.querySelector("#diagnostics").open=true; true');
  const message="Eine offene Polylinie des Raumprofils verhindert die Vorschau dieser Geometrie.";
  const rows=JSON.parse(await evaluate('JSON.stringify([...document.querySelectorAll("#diagnostic-rows li")].map(x=>x.textContent))'));
  for(const id of ["85","135"]){
    assert.ok(rows.some(row=>row.includes("#"+id)&&row.includes(message)),JSON.stringify(rows));
    assert.ok(rows.some(row=>row.includes("#"+id)&&row.includes("geometry.profile-closure")),JSON.stringify(rows));
    await set("entity-search",id);
    await until("!!document.querySelector("+JSON.stringify("#entity option[value="+JSON.stringify(id)+"]")+")");
    await set("entity",id);
    assert.equal(await evaluate('document.querySelector("#focus-selection").disabled'),true);
  }
  await captureExactIfc({...c,input:source});
  return {spaces:[85,135],language:"de",sourceSha256:createHash("sha256").update(source).digest("hex")};
}

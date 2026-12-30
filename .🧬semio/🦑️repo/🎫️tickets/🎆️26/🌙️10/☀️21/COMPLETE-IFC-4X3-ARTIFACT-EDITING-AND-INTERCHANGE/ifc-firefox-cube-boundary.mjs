/** 🔍 Verifies the cube boundary disclosure and untouched IFC in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkCubeBoundary(c){
  const {context,command,evaluate,until,set}=c;
  const file=resolve(root,"🧪️fixtures/official/cube-advanced-brep.ifc"),source=await readFile(file);
  const sourceSha256=createHash("sha256").update(source).digest("hex");
  assert.equal(sourceSha256,"c3c5b0e6f4d659cef6efe7725ff6023d22126e3c471601804b7462f166624161");
  await set("language","de");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[file]});
  await until('!document.querySelector("#entity-search")?.disabled');
  await set("entity-search","181");
  await until('!!document.querySelector(\'#entity option[value="181"]\')');
  await set("entity","181");
  await evaluate('document.querySelector("#diagnostics").open=true; true');
  await until('!!document.querySelector("#diagnostic-rows")?.textContent?.trim()');
  const rows=JSON.parse(await evaluate('JSON.stringify([...document.querySelectorAll("#diagnostic-rows li")].map(row=>row.textContent))'));
  const detail=rows.find(row=>row.includes("geometry.advanced-2d-polyline-boundary"));
  assert.match(detail,/Eine Begrenzungspolylinie verwendet 2D-Punkte/u);
  for(const id of [181,180,49,48,53,52,57,56,61,60])assert.ok(detail.includes("#"+id));
  assert.ok(rows.some(row=>row.includes("geometry.unsupported-item")&&row.includes("IFCADVANCEDBREP")));
  assert.equal(await evaluate('document.querySelector("#focus-selection").disabled'),true);
  assert.equal(await evaluate('document.querySelector("#download-preview").disabled'),true);
  await captureExactIfc({...c,input:source});
  return {product:181,brep:180,language:"de",sourceSha256};
}

/** 🎟️ Verifies exact native curved-section history using the retained stock Firefox driver. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import fixture from "./ifc-gradient-station-edit.json";

function sectionedStations(source){
  return source.replace("#118 = IFCPOINTBYDISTANCEEXPRESSION(IFCLENGTHMEASURE(300.)","#118 = IFCPOINTBYDISTANCEEXPRESSION(IFCLENGTHMEASURE(325.)")
    .replace("#120 = IFCPOINTBYDISTANCEEXPRESSION(IFCLENGTHMEASURE(600.)","#120 = IFCPOINTBYDISTANCEEXPRESSION(IFCLENGTHMEASURE(575.)");
}

export async function checkGradientStation(c,spans=fixture,replaceStations=sectionedStations){
  const {context,command,evaluate,until,set,click}=c;
  const file=resolve(root,"🧪️fixtures/official",spans.file),source=await readFile(file);
  const expected=Buffer.from(replaceStations(source.toString(), spans));
  assert.notDeepEqual(expected,source);
  await set("language","de");
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[file]});
  await until('!document.querySelector("#entity-search")?.disabled');
  await set("entity-search","107");
  await until('!!document.querySelector(\'#entity option[value="107"]\')');
  await set("entity","107");
  await click("inspect-geometry");
  await until('!document.querySelector("#station-form")?.hidden');
  assert.equal(await evaluate('document.querySelector("#station-start").value'),"300");
  assert.equal(await evaluate('document.querySelector("#station-end").value'),"600");
  assert.equal(Number(await evaluate('document.querySelector("#station-end").max')),spans.curveLength);
  await set("station-start","0");
  await set("station-end","900");
  await click("station-apply");
  assert.match(await evaluate('document.querySelector("#station-end").validationMessage'),/Krümmung/u);
  await set("station-start","325");
  await set("station-end","575");
  await set("language","en");
  await click("station-apply");
  await until('!document.querySelector("#undo")?.disabled');
  const bytes=await captureExactIfc({...c,input:expected});
  await click("undo");
  await until('!document.querySelector("#redo")?.disabled');
  await captureExactIfc({...c,input:source});
  await click("redo");
  await until('!document.querySelector("#undo")?.disabled && document.querySelector("#redo")?.disabled');
  await captureExactIfc({...c,input:expected});
  return {originalSha256:createHash("sha256").update(source).digest("hex"),editedSha256:createHash("sha256").update(bytes).digest("hex"),exactHistory:true};
}

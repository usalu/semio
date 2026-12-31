/** 🦊 Verifies the detached planar-face panel in stock Firefox. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkCapPanel(c){
 const {context,command,evaluate,until,set}=c;
 const file=resolve(root,"🧪️fixtures/official/cube-advanced-brep.ifc"),source=await readFile(file);
 await command("browsingContext.setViewport",{context,viewport:{width:390,height:844},devicePixelRatio:1});
 await set("language","en");
 const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
 await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[file]});
 await until('!document.querySelector("#entity-search")?.disabled');
 await set("entity-search","181");
 await until('!!document.querySelector(\'#entity option[value="181"]\')');
 await set("entity","181");
 await until('!document.querySelector("#advanced-cap-panel").hidden');
 await evaluate('document.querySelector("#advanced-cap-show").click();true');
 await until('!document.querySelector("#advanced-cap-canvas").hidden');
 assert.match(await evaluate('document.querySelector("#advanced-cap-status").textContent'),/Face #115 in local coordinates/u);
 await set("language","de");
 assert.equal(await evaluate('document.querySelector("#advanced-cap-canvas").hidden'),false);
 assert.match(await evaluate('document.querySelector("#advanced-cap-status").textContent'),/Fläche #115 in lokalen Koordinaten/u);
 assert.equal(await evaluate('document.querySelector("#focus-selection").disabled'),true);
 await evaluate('document.querySelector("#diagnostics").open=true;true');
 await until('!!document.querySelector("#diagnostic-rows")?.textContent?.trim()');
 assert.match(await evaluate('document.querySelector("#diagnostic-rows").textContent'),/IFCADVANCEDBREP/u);
 await captureExactIfc({...c,input:source});
 return {face:115,viewport:390,language:"de",sourceBytes:source.length};
}

/** 🦊 Check official beam I-section details and exact export in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";
export async function checkIProfile(c){
 const {context,command,evaluate,until,set,click}=c,path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/beam-varying-profiles.ifc"),source=await readFile(path);
 await set("language","de");const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});assert.equal(nodes.length,1);await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});await until('!document.querySelector("#entity-search")?.disabled');await set("entity-search","210");await until('!!document.querySelector(\'#entity option[value="210"]\')');await set("entity","210");assert.equal(await evaluate('document.querySelector("#focus-selection").disabled'),false);await click("inspect-materials");
 for(const id of [219,205,203,202]){const selector=`#material-rows button[data-material-id="${id}"]`;await until(`!!document.querySelector(${JSON.stringify(selector)})`);await evaluate(`document.querySelector(${JSON.stringify(selector)}).click()`)}
 const details=await evaluate('document.querySelector("#material-attributes").textContent');for(const text of ["Gesamtbreite","100 mm","Gesamthöhe","200 mm","Stegdicke","5.6 mm","Flanschdicke","8.5 mm","Ausrundungsradius","12 mm"])assert.ok(details.includes(text),text);
 assert.equal(await evaluate('document.activeElement?.id'),"material-title");assert.equal(await evaluate('document.querySelector("#undo").disabled'),true);await captureExactIfc({...c,input:source});return{product:210,profile:202,language:"de",sha256:createHash("sha256").update(source).digest("hex")};
}

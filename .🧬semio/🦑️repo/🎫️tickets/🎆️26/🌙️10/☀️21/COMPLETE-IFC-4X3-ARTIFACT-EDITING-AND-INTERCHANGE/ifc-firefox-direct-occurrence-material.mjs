/** 🏢 Verify an original IFC4 office beam's direct material in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";
export async function checkDirectOccurrence(c){
 const {context,command,evaluate,until,set,click}=c,path=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏢️example-office/🏢️example-office.ifc"),source=await readFile(path);
 await set("language","de");const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});assert.equal(nodes.length,1);await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});await until('!document.querySelector("#entity-search")?.disabled');await set("entity-search","2525");await until('!!document.querySelector(\'#entity option[value="2525"]\')');await set("entity","2525");assert.equal(await evaluate('document.querySelector("#focus-selection").disabled'),false);await click("inspect-materials");await until('!!document.querySelector(\'#material-rows button[data-material-id="102"]\')');assert.ok((await evaluate('document.querySelector("#material-rows").textContent')).includes("Reinforced Concrete"));assert.ok((await evaluate('document.querySelector("#material-status").textContent')).includes("257 zugeordnete Objekte · Schreibgeschützt"));assert.equal(await evaluate('document.querySelector("#material-open-type").hidden'),true);assert.equal(await evaluate('document.querySelector("#create-material-assignment").hidden'),true);await captureExactIfc({...c,input:source});return{product:2525,relation:7014,material:102,associated:257,language:"de",readOnly:true,sha256:createHash("sha256").update(source).digest("hex")};
}

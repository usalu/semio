/** 🪟 Verify actual IFC4 type label history and scope in stock Firefox. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { captureExactIfc } from "./ifc-firefox-native-download.mjs";
export async function checkTypeLabel(c){
 const {context,command,evaluate,until,set,click}=c,file=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc"),source=await readFile(file),expected=Buffer.from(source.toString().replace("IFCLABEL('W-120')","IFCLABEL('W-121')"));
 await set("language","de");const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[file]});
 await until('!document.querySelector("#entity-search")?.disabled');await set("entity-search","169");await until('!!document.querySelector(\'#entity option[value="169"]\')');await set("entity","169");await click("inspect-properties");await until('!!document.querySelector(\'#property-selector option[value="t:169::168:166"]\')');await set("property-selector","t:169::168:166");
 await click("earlier-property-check");await until('!document.querySelector("#property-apply")?.disabled');assert.ok((await evaluate('document.querySelector("#earlier-type-scope").textContent')).includes("3 Vorkommen"));await set("language","en");assert.ok((await evaluate('document.querySelector("#earlier-type-scope").textContent')).includes("3 occurrences"));
 await set("property-value","W-121");await click("property-apply");await until('!document.querySelector("#undo")?.disabled&&!document.querySelector("#export")?.disabled');const edited=await captureExactIfc({...c,input:expected});
 await click("undo");await until('!document.querySelector("#redo")?.disabled&&!document.querySelector("#export")?.disabled');await captureExactIfc({...c,input:source});await click("redo");await until('document.querySelector("#redo")?.disabled&&!document.querySelector("#undo")?.disabled&&!document.querySelector("#export")?.disabled');await captureExactIfc({...c,input:edited});
 return {type:169,property:166,occurrences:3,exactHistory:true,sha256:createHash("sha256").update(edited).digest("hex")};
}

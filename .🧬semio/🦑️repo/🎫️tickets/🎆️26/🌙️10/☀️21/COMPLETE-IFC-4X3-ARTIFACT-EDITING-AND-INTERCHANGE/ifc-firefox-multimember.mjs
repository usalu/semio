/** 🧬 Verify occurrence-local editing in the official four-member set in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc"),sha=bytes=>createHash("sha256").update(bytes).digest("hex");
export async function checkMultiMember(c){
 const {context,command,evaluate,until,set,click}=c,source=await readFile(path);assert.equal(sha(source),"727fd6bdef74a7d0a059bc21c24f3c4666b125e80bda64753f19a26b7c6df51e");
 const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});assert.equal(nodes.length,1);await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
 const settled=()=>until('!document.querySelector("#export")?.disabled');await settled();await set("language","de");await set("entity-search","#246");await until('!!document.querySelector(\'#entity option[value="246"]\')');await set("entity","246");
 const inspect=async id=>{await click("inspect-properties");await until(`!!document.querySelector('#property-selector option[value="o:357:332:${id}"]')`);await set("property-selector",`o:357:332:${id}`)};
 await inspect("323");assert.equal(await evaluate('document.querySelector("#property-value").value'),"Generic 150mm - Filled");assert.match(await evaluate('document.querySelector("#earlier-property-fork-note").textContent'),/bis zu 4096/);
 await click("earlier-property-fork");await set("property-value","local multi-member");await click("earlier-property-fork");await settled();await inspect("715300");
 for(const id of [329,330,331])assert.equal(await evaluate(`!!document.querySelector('#property-selector option[value="o:357:332:${id}"]')`),true);
 await click("earlier-property-check");await until('!document.querySelector("#property-apply")?.disabled');await set("property-value","edited copy");await click("property-apply");await settled();const result=await captureExactIfc(c);assert.equal(sha(result),"475ef0d6c80e49b5accadf7e2bf8a780d58c8ddc3fcff86f4111bf8e6cb6c494");
 for(let i=0;i<2;i++){await click("undo");await settled()}await captureExactIfc({...c,input:source});
 for(let i=0;i<2;i++){await click("redo");await settled()}await captureExactIfc({...c,input:result});
 await writeFile(new URL("./🗑️generated/ifc2x3-multimember-firefox.ifc",import.meta.url),result);return {source:sha(source),output:sha(result),set:332,clone:715300,exactHistory:true};
}

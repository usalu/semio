/** 🦊 Verifies a retained IFC2X3 label through stock Firefox and its native download. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
export async function checkHeldLabel(controls){
 const {context,command,evaluate,until,set,click}=controls,input=await readFile(fixture),source=input.toString();
 assert.equal(hash(input),"c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885");
 const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});assert.equal(nodes.length,1);
 await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[fixture]});
 const enabled=id=>until('!!document.getElementById('+JSON.stringify(id)+')?.matches(":enabled")');
 await enabled("entity-search");await set("entity-search","44");await until('!!document.querySelector(\'#entity option[value="44"]\')');await set("entity","44");
 await click("inspect-properties");await until('!!document.querySelector(\'#property-selector option[value="o:50:49:47"]\')');await set("property-selector","o:50:49:47");
 await click("earlier-property-check");await enabled("property-apply");await set("property-value","Pending fire rating");
 await click("inspect-materials");await until('!!document.querySelector(\'#material-rows button[data-material-id="52"]\')');await click("material-create-title");await set("material-create-name","Changed concrete");await click("material-create-apply");
 await until('!document.querySelector("#earlier-property-revalidate").hidden');
 assert.equal(await evaluate('document.querySelector("#property-value").value'),"Pending fire rating");
 assert.equal(await evaluate('document.querySelector("#property-value").readOnly'),true);
 assert.equal(await evaluate('document.querySelector("#property-apply").disabled'),true);
 await click("earlier-property-revalidate");await enabled("property-apply");
 assert.equal(await evaluate('document.querySelector("#property-value").value'),"Pending fire rating");
 await click("property-apply");await until('document.querySelector("#property-status")?.textContent?.includes("Property updated")');
 const expected=Buffer.from(source.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Changed concrete');").replace("IFCLABEL('REI30')","IFCLABEL('Pending fire rating')"));
 assert.notEqual(expected.toString(),source);const bytes=await captureExactIfc({...controls,input:expected});
 return {fixtureSha256:hash(input),outputSha256:hash(bytes),bytes:bytes.length,staleReadOnly:true,rechecked:true};
}

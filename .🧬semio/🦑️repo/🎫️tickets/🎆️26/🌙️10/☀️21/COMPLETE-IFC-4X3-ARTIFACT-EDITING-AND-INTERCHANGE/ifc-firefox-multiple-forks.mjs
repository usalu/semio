import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc");
const sha=bytes=>createHash("sha256").update(bytes).digest("hex");
export async function checkMultipleForks(c){
 const {context,command,until,set,click}=c,source=await readFile(path);
 assert.equal(sha(source),"727fd6bdef74a7d0a059bc21c24f3c4666b125e80bda64753f19a26b7c6df51e");
 const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
 assert.equal(nodes.length,1);
 await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
 const settled=()=>until('!document.querySelector("#export")?.disabled');
 await settled();await set("language","de");
 const copy=async (occurrence,option,value)=>{
  await set("entity-search","#"+occurrence);
  await until(`!!document.querySelector('#entity option[value="${occurrence}"]')`);
  await set("entity",String(occurrence));await click("inspect-properties");
  await until(`!!document.querySelector('#property-selector option[value="${option}"]')`);
  await set("property-selector",option);
  await click("earlier-property-fork");await set("property-value",value);await click("earlier-property-fork");await settled();
 };
 await copy(246,"o:351:324:323","first copy");
 await copy(663,"o:704:689:688","second copy");
 await click("undo");await settled();
 await copy(663,"o:704:689:688","second branch");
 const branch=await captureExactIfc(c);
 assert.equal(sha(branch),"4b386e48caf4ad0177be365a1c92c9d3e0e4238e711e68f3492a4f979ae5eacd");
 for(let i=0;i<2;i++){await click("undo");await settled();}
 await captureExactIfc({...c,input:source});
 for(let i=0;i<2;i++){await click("redo");await settled();}
 await captureExactIfc({...c,input:branch});
 await writeFile(new URL("./🗑️generated/ifc2x3-multiple-forks-firefox.ifc",import.meta.url),branch);
 return {source:sha(source),output:sha(branch),allocated:[715300,715302],retired:715301,exactHistory:true};
}

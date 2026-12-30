/** 🌐 Checks German grid tag editing and exact native history in stock Firefox. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";
import cases from "./ifc-grid-axis-authoring-cases.json" with {type:"json"};

export async function checkGridTag(c) {
 const {context,command,evaluate,until,set,click}=c;
 const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc"),input=await readFile(path);
 const expected=Buffer.from(input.toString().replace(cases.recordBefore,cases.recordAfter));
 assert.ok(!input.equals(expected));
 await set("language","de");
 const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
 assert.equal(nodes.length,1);
 await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
 await until('!document.querySelector("#reference-axes")?.disabled');
 await set("entity",String(cases.grid));
 await until('!document.querySelector("#grid-axis-inspect")?.hidden');
 await click("grid-axis-inspect");
 await until('!document.querySelector("#grid-axis-select")?.disabled');
 await set("grid-axis-select",String(cases.axis));
 assert.equal(await evaluate('document.querySelector("#grid-axis-tag-label")?.textContent'),"Achsenbezeichnung");
 assert.equal(await evaluate('document.querySelector("#grid-axis-tag")?.value'),cases.previous);
 await set("grid-axis-tag",cases.proposed);
 await click("grid-axis-apply");
 await until('!document.querySelector("#undo")?.disabled&&!document.querySelector("#export")?.disabled');
 assert.equal(await evaluate('document.querySelector("#grid-axis-tag")?.value'),cases.proposed);
 await captureExactIfc({...c,input:expected});
 await click("undo");
 await until('!document.querySelector("#redo")?.disabled&&!document.querySelector("#export")?.disabled');
 await captureExactIfc({...c,input});
 return {axis:cases.axis,exactEdited:true,exactUndo:true,language:"de"};
}

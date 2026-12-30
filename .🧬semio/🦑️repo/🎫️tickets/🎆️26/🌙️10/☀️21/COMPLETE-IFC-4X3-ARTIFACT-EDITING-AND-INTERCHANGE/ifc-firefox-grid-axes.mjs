/** 🌐 Verifies the authored grid overlay and byte-exact native IFC export in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";
import cases from "./ifc-grid-axes-cases.json" with {type:"json"};

export async function checkGridAxes(c) {
 const {context,command,evaluate,until,set,click}=c;
 const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc"),input=await readFile(path);
 assert.equal(createHash("sha256").update(input).digest("hex"),cases.sourceSha256);
 await evaluate(`(()=>{const p=CanvasRenderingContext2D.prototype,stroke=p.stroke,clear=p.clearRect;p.stroke=function(...args){if(this.canvas.id==="view"&&this.strokeStyle==="#df2e97")window.gridAxisStrokes=(window.gridAxisStrokes??0)+1;return stroke.apply(this,args);};p.clearRect=function(...args){if(this.canvas.id==="view")window.gridAxisStrokes=0;return clear.apply(this,args);};})()`);
 const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
 assert.equal(nodes.length,1);
 await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
 await until('!document.querySelector("#reference-axes")?.disabled');
 await set("view-direction","top");
 await click("fit");
 assert.equal(await evaluate('document.querySelector("#reference-axes")?.getAttribute("aria-pressed")'),"false");
 await click("reference-axes");
 await until('document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="true"&&window.gridAxisStrokes===10');
 await click("section-enabled");
 await until('document.querySelector("#reference-axes")?.disabled&&window.gridAxisStrokes===0');
 await click("section-enabled");
 await until('!document.querySelector("#reference-axes")?.disabled&&window.gridAxisStrokes===10');
 await captureExactIfc({...c,input});
 return {axes:cases.segments.length,sourceSha256:cases.sourceSha256,exactDownload:true};
}

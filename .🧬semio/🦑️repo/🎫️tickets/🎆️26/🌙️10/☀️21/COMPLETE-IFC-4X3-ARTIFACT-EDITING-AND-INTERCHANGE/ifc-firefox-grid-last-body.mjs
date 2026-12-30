/** 🌐 Checks mixed grid visibility after the last body is hidden in Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";
export async function checkGridLastBody(c) {
 const {context,command,evaluate,until,set,click,run}=c;
 const original=await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc"),"utf8");
 const bodies=/(^#(\d+)= IFC(?:COLUMN|BEAM)\(.*?,#\d+,)(#\d+)(,\$,\$\);\r?$)/gmu;
 assert.equal([...original.matchAll(bodies)].length,35);
 const text=original.replace(bodies,(line,a,id,_shape,d)=>id==="293"?line:a+"$"+d);
 const input=Buffer.from(text),path=join(run,"one-body-grid.ifc");await writeFile(path,input,{flag:"wx"});
 await evaluate('(()=>{const p=CanvasRenderingContext2D.prototype,{stroke,clearRect}=p;p.stroke=function(...a){if(this.canvas.id==="view"&&this.strokeStyle==="#df2e97")window.gridLines=(window.gridLines??0)+1;return stroke.apply(this,a)};p.clearRect=function(...a){if(this.canvas.id==="view")window.gridLines=0;return clearRect.apply(this,a)};return true})()');
 const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
 assert.equal(nodes.length,1);await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
 await until('!document.querySelector("#reference-axes")?.disabled');await set("entity","293");await click("reference-axes");await set("view-direction","top");await click("fit");
 await until('window.gridLines===10&&!document.querySelector("#download-preview")?.disabled');await click("hide-selection");
 await until('document.querySelector("#hide-selection")?.getAttribute("aria-pressed")==="true"&&window.gridLines===10&&!document.querySelector("#download-preview")?.disabled');
 assert.equal(await evaluate('document.querySelector("#measure").disabled'),false);
 await click("reference-axes");await until('document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="false"&&window.gridLines===0');
 assert.equal(await evaluate('document.querySelector("#download-preview").disabled'),true);
 assert.equal(await evaluate('document.querySelector("#measure").disabled'),true);
 assert.equal(await evaluate('document.querySelector("#reference-axes").disabled'),false);
 await click("reference-axes");await until('window.gridLines===10&&!document.querySelector("#download-preview")?.disabled');
 await set("entity","283");await until('!document.querySelector("#focus-selection")?.disabled');await click("focus-selection");
 await until('window.gridLines===10&&!document.querySelector("#download-preview")?.disabled');
 await captureExactIfc({...c,input});
 await click("hide-selection");await until('document.querySelector("#hide-selection")?.getAttribute("aria-pressed")==="true"&&window.gridLines===0');
 assert.equal(await evaluate('document.querySelector("#show-hidden").disabled'),false);
 await click("show-hidden");await until('window.gridLines===10&&!document.querySelector("#download-preview")?.disabled');
 await set("entity","293");assert.equal(await evaluate('document.querySelector("#hide-selection")?.getAttribute("aria-pressed")'),"false");
 return {axes:10,body:"293",grid:"283",hideRestore:true,exactDownload:true,sourceSha256:createHash("sha256").update(input).digest("hex")};
}

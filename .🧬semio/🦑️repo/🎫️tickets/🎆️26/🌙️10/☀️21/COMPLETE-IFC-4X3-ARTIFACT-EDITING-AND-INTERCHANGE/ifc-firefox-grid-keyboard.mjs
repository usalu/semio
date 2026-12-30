/** 🎹 Checks grid keyboard measurement and exact native bytes in stock Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkGridKeyboard(c) {
 const {context,command,evaluate,until,set,click,run}=c;
 const original=await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc"),"utf8");
 const before="#111= IFCPOLYLINE((#103,#107));";
 assert.equal(original.split(before).length,2);
 const bodies=/(^#\d+= IFC(?:COLUMN|BEAM)\(.*?,#\d+,)(#\d+)(,\$,\$\);\r?$)/gmu;
 assert.equal([...original.matchAll(bodies)].length,35);
 const text=original.replace(before,"#3000= IFCCARTESIANPOINT((11500.,0.));\n#111= IFCPOLYLINE((#103,#3000,#107));").replace(bodies,(_,a,_b,d)=>a+"$"+d);
 const input=Buffer.from(text),path=join(run,"collinear-grid-only.ifc");await writeFile(path,input,{flag:"wx"});
 await command("browsingContext.setViewport",{context,viewport:{width:390,height:844}});
 await evaluate('(()=>{const p=CanvasRenderingContext2D.prototype,{stroke,clearRect}=p;p.stroke=function(...a){if(this.canvas.id==="view"&&this.strokeStyle==="#df2e97")window.gridLines=(window.gridLines??0)+1;return stroke.apply(this,a)};p.clearRect=function(...a){if(this.canvas.id==="view")window.gridLines=0;return clearRect.apply(this,a)};window.gridKeyTrace=[];document.querySelector("#view").addEventListener("keydown",e=>window.gridKeyTrace.push([e.key,e.shiftKey,e.isTrusted]));return true})()');
 const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
 assert.equal(nodes.length,1);await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[path]});
 await until('!document.querySelector("#reference-axes")?.disabled');await click("reference-axes");await set("view-direction","top");await click("fit");
 await until('window.gridLines===10&&!document.querySelector("#download-preview")?.disabled');
 await click("measure");await until('document.querySelector("#measure")?.getAttribute("aria-pressed")==="true"&&!document.querySelector("#download-preview")?.disabled');
 assert.match(await evaluate('document.querySelector("#measure-keyboard").textContent'),/Shift.*arrow/u);
 await command("browsingContext.activate",{context});await evaluate('document.querySelector("#view").focus()');
 const key=async(value,shift=false)=>{const a=shift?[{type:"keyDown",value:"\uE008"},{type:"keyDown",value},{type:"keyUp",value},{type:"keyUp",value:"\uE008"}]:[{type:"keyDown",value},{type:"keyUp",value}];await command("input.performActions",{context,actions:[{type:"key",id:"grid-keyboard",actions:a}]});};
 for(let i=0;i<3;i++){await key("\uE012",true);await until('!document.querySelector("#download-preview")?.disabled')}
 await key("\uE007");await until('document.querySelector("#measure-status")?.textContent.includes("second point")');
 for(let i=0;i<2;i++){await key("\uE013",true);await until('!document.querySelector("#download-preview")?.disabled')}
 await key("\uE007");await until('/\\d.*m/u.test(document.querySelector("#measure-status")?.textContent??"")');
 const status=await evaluate('document.querySelector("#measure-status")?.textContent');
 const trace=JSON.parse(await evaluate('JSON.stringify(window.gridKeyTrace)'));
 assert.ok(trace.some(([key,shift,trusted])=>key==="ArrowLeft"&&shift&&trusted));
 assert.ok(trace.some(([key,,trusted])=>key==="Enter"&&trusted));
 await captureExactIfc({...c,input});
 return {axes:10,measurement:status,trustedKeys:trace.length,exactDownload:true,sourceSha256:createHash("sha256").update(input).digest("hex")};
}

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { firefoxFirstVisitV1 } from "./firefox-first-visit.ts";
import { installedFirefoxExecutableV1, withNativeFirefoxV1 } from "./firefox-native.ts";

const html = `<!doctype html><meta charset="utf-8"><section tabindex="0" data-surface-id="stand-in" data-host-snapshot-json='{"widgets":[]}'><canvas></canvas></section>
<script>
const graph=document.querySelector("section");
const canvas=graph.querySelector("canvas");
canvas.dagLayoutProbe={frame:'{"camera":{"zoom":2}}'};
graph.addEventListener("keydown",event=>{
if(event.target!==graph||event.key!=="f")return;
const query=graph.appendChild(document.createElement("input"));
const option=graph.appendChild(document.createElement("button"));
option.role="option"; option.textContent="primitive.number";option.hidden=true;
query.addEventListener("input",()=>option.hidden=query.value!=="primitive.number");
option.addEventListener("click",()=>{
 query.remove();option.remove();graph.dataset.hostSnapshotJson='{"widgets":[{"id":"number"}]}';
 const row=graph.appendChild(document.createElement("div"));row.dataset.graphOutlineNode="number";
 const name=row.appendChild(document.createElement("button"));name.textContent="Number";
 name.onclick=()=>graph.dataset.diagramFocusedNode="number";
 const edit=graph.appendChild(document.createElement("button"));edit.textContent="Wert bearbeiten";
 edit.onclick=()=>{
  const value=graph.appendChild(document.createElement("input"));value.setAttribute("aria-label","Wert bearbeiten");
  value.value="0";
  value.onkeydown=event=>{if(event.key==="Enter")name.textContent="Number, Ergebnis Zahl "+value.value;};
 };
});
});
</script>`;

const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch:()=>new Response(html,{headers:{"content-type":"text/html; charset=utf-8"}})});
try {
 await withNativeFirefoxV1(resolve(import.meta.dir,"../🗑️generated"),installedFirefoxExecutableV1(),async({command})=>{
  const {context}=await command<{context:string}>("browsingContext.create",{type:"tab"});
  await command("emulation.setLocaleOverride",{contexts:[context],locale:"de-DE"});
  assert.deepEqual(await firefoxFirstVisitV1(command,context,server.url,{
   surface:"stand-in",locale:"de-DE",operator:"primitive.number",inputName:"Wert bearbeiten",resultLabel:"Ergebnis",outputLabel:"Zahl",value:42,
  }),{node:"number",operator:"primitive.number",value:42});
 });
} finally { await server.stop(true); }
console.log("Firefox native first-visit stand-in passed");
